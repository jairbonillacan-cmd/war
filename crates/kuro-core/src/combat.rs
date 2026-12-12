//! Deterministic combat types, war registry, occupation, and battle initiation (`T-14`).

use crate::corps::CorpsTable;
use crate::tables::{ACTIVE_COMBAT, ACTIVE_OCCUPATION};
use kuro_map::MapStaticData;
use kuro_types::{AlertKind, AlertPriority, CorpsId, LocationId, NationId, StateId};
use serde::{Deserialize, Serialize};

pub use crate::combat_step::step_combat_and_capture;

/// State Capital Auto-Capture countdown duration in days (`EU5` rule, `FR-01`).
pub const CAPITAL_CAPTURE_DAYS: u8 = 10;
/// Equipment capture ratio upon encirclement surrender (`35%`, `ADR-005`).
pub const ENCIRCLEMENT_CAPTURE_PCT: i32 = 35;

/// Active land battle stored in existence-based `ActiveCombatTable`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ActiveBattle {
    pub battle_id: u32,
    pub location: LocationId,
    pub attacker: NationId,
    pub defender: NationId,
    pub attacker_corps: Vec<CorpsId>,
    pub defender_corps: Vec<CorpsId>,
    pub progress_bp: u16,
    pub days_elapsed: u16,
}

/// Active 10-day State Capital Auto-Capture countdown (unfortified enemy state capital).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CapitalCaptureTimer {
    pub state_id: StateId,
    pub capital_loc: LocationId,
    pub occupier: NationId,
    pub original_owner: NationId,
    pub days_remaining: u8,
}

/// Persistent tactical alert stored in `ActiveCombatTable` (expires automatically after `ttl_days`).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct StoredAlert {
    pub id: u32,
    pub kind: AlertKind,
    pub priority: AlertPriority,
    pub title_key: String,
    pub arg_key: String,
    pub location: LocationId,
    pub days_remaining: u8,
    pub ttl_days: u8,
    pub count: u16,
}

/// Existence-based active warfare table (`swap_remove`; zero work when empty).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ActiveCombatTable {
    pub next_battle_id: u32,
    pub next_alert_id: u32,
    pub battles: Vec<ActiveBattle>,
    pub capital_timers: Vec<CapitalCaptureTimer>,
    pub alerts: Vec<StoredAlert>,
}

impl ActiveCombatTable {
    #[allow(clippy::too_many_arguments)]
    pub fn push_alert(
        &mut self,
        kind: AlertKind,
        priority: AlertPriority,
        title_key: &str,
        arg_key: String,
        location: LocationId,
        days_remaining: u8,
        ttl_days: u8,
    ) {
        if let Some(existing) = self
            .alerts
            .iter_mut()
            .find(|a| a.kind == kind && a.location == location)
        {
            existing.priority = priority;
            existing.days_remaining = days_remaining;
            existing.ttl_days = ttl_days;
            existing.count = existing.count.saturating_add(1);
            return;
        }
        let id = self.next_alert_id;
        self.next_alert_id = self.next_alert_id.saturating_add(1);
        self.alerts.push(StoredAlert {
            id,
            kind,
            priority,
            title_key: title_key.to_string(),
            arg_key,
            location,
            days_remaining,
            ttl_days,
            count: 1,
        });
    }
}

/// Disjoint Split Borrow View for `T-14` combat, occupation, encirclement, and EU5 auto-capture (`ADR-013`).
pub struct CombatView<'a> {
    pub wars: &'a [(NationId, NationId)],
    pub loc_owner: &'a [NationId],
    pub loc_controller: &'a mut [NationId],
    pub loc_state: &'a [StateId],
    pub loc_supply_bp: &'a [u16],
    pub loc_fort_level: &'a [u8],
    pub loc_impassable: &'a [bool],
    pub loc_active_flags: &'a mut [u8],
    pub active_locations: &'a mut Vec<LocationId>,
    pub state_owner: &'a [NationId],
    pub state_capital: &'a [LocationId],
    pub corps: &'a mut CorpsTable,
    pub combat: &'a mut ActiveCombatTable,
    pub weapon_stockpile: &'a mut [[[i32; 3]; 3]],
    pub supply_dirty_nations: &'a mut [bool],
}

/// Canonical sorted war check (`O(log W)` over active wars, zero `HashMap`).
#[inline]
pub fn is_at_war(wars: &[(NationId, NationId)], a: NationId, b: NationId) -> bool {
    if a == b {
        return false;
    }
    let pair = if a < b { (a, b) } else { (b, a) };
    wars.binary_search(&pair).is_ok()
}

/// Registers a canonical war pair deterministically; returns `true` if newly declared.
pub fn register_war(wars: &mut Vec<(NationId, NationId)>, a: NationId, b: NationId) -> bool {
    if a == b {
        return false;
    }
    let pair = if a < b { (a, b) } else { (b, a) };
    match wars.binary_search(&pair) {
        Ok(_) => false,
        Err(pos) => {
            wars.insert(pos, pair);
            true
        }
    }
}

/// Occupies `loc` for `occupier`, waking `ACTIVE_OCCUPATION` and starting EU5 10-day State Capital Auto-Capture.
pub fn occupy_location(
    view: &mut CombatView<'_>,
    loc: LocationId,
    occupier: NationId,
    map: &MapStaticData,
) -> bool {
    let idx = loc.0 as usize;
    if idx >= view.loc_controller.len()
        || view.loc_impassable[idx]
        || view.loc_controller[idx] == occupier
    {
        return false;
    }
    let prev_ctrl = view.loc_controller[idx];
    view.loc_controller[idx] = occupier;
    if let Some(d) = view.supply_dirty_nations.get_mut(prev_ctrl.0 as usize) {
        *d = true;
    }
    if let Some(d) = view.supply_dirty_nations.get_mut(occupier.0 as usize) {
        *d = true;
    }
    if view.loc_active_flags[idx] == 0 {
        view.active_locations.push(loc);
    }
    view.loc_active_flags[idx] |= ACTIVE_OCCUPATION;

    let sid = view.loc_state[idx];
    let s_idx = sid.0 as usize;
    if s_idx < view.state_capital.len() && view.state_capital[s_idx] == loc {
        let orig_owner = view.state_owner[s_idx];
        if occupier != orig_owner && is_at_war(view.wars, occupier, orig_owner) {
            let enemy_fort = (0..view.loc_state.len()).any(|li| {
                view.loc_state[li] == sid
                    && view.loc_controller[li] == orig_owner
                    && view.loc_fort_level[li] >= 1
            });
            let state_key = map
                .state_keys
                .get(s_idx)
                .cloned()
                .unwrap_or_else(|| format!("state_{s_idx}"));
            if enemy_fort {
                view.combat.push_alert(
                    AlertKind::CaptureBlocked,
                    AlertPriority::P1High,
                    "alert_capture_blocked",
                    state_key,
                    loc,
                    0,
                    5,
                );
            } else if !view
                .combat
                .capital_timers
                .iter()
                .any(|t| t.state_id == sid && t.occupier == occupier)
            {
                view.combat.capital_timers.push(CapitalCaptureTimer {
                    state_id: sid,
                    capital_loc: loc,
                    occupier,
                    original_owner: orig_owner,
                    days_remaining: CAPITAL_CAPTURE_DAYS,
                });
                let is_player_loss = orig_owner == NationId(0);
                view.combat.push_alert(
                    if is_player_loss {
                        AlertKind::CapitalFalling
                    } else {
                        AlertKind::CapitalCapture
                    },
                    AlertPriority::P1High,
                    if is_player_loss {
                        "alert_capital_falling"
                    } else {
                        "alert_capital_capture"
                    },
                    state_key,
                    loc,
                    CAPITAL_CAPTURE_DAYS,
                    12,
                );
            }
        } else if occupier == orig_owner {
            view.combat.capital_timers.retain(|t| t.state_id != sid);
        }
    }
    true
}

/// Initiates battles for marching Corps confronting hostile defenders BEFORE `step_corps_movement`.
pub fn initiate_hostile_engagements(view: &mut CombatView<'_>) -> bool {
    if view.wars.is_empty() || view.corps.is_empty() {
        return false;
    }
    let mut dirty = false;
    for slot in 0..view.corps.len() {
        if view.corps.in_combat[slot] {
            continue;
        }
        let Some(&(next_loc, _)) = view.corps.path[slot].last() else {
            continue;
        };
        let owner = view.corps.owner[slot];
        let next_ctrl = view.loc_controller[next_loc.0 as usize];
        if !is_at_war(view.wars, owner, next_ctrl) {
            continue;
        }
        let defenders: Vec<CorpsId> = (0..view.corps.len())
            .filter(|&d| {
                view.corps.location[d] == next_loc
                    && is_at_war(view.wars, owner, view.corps.owner[d])
            })
            .map(|d| view.corps.id[d])
            .collect();
        if defenders.is_empty() {
            continue;
        }

        let cid = view.corps.id[slot];
        view.corps.in_combat[slot] = true;
        view.corps.wake_slot(slot);
        dirty = true;

        if let Some(b) = view
            .combat
            .battles
            .iter_mut()
            .find(|b| b.location == next_loc && b.attacker == owner)
        {
            if !b.attacker_corps.contains(&cid) {
                b.attacker_corps.push(cid);
            }
            for dcid in defenders {
                if !b.defender_corps.contains(&dcid) {
                    b.defender_corps.push(dcid);
                }
            }
        } else {
            let bid = view.combat.next_battle_id;
            view.combat.next_battle_id = view.combat.next_battle_id.saturating_add(1);
            let def_nation = view
                .corps
                .index_of(defenders[0])
                .map_or(next_ctrl, |ds| view.corps.owner[ds]);
            for &dcid in &defenders {
                if let Some(ds) = view.corps.index_of(dcid) {
                    view.corps.in_combat[ds] = true;
                    view.corps.wake_slot(ds);
                }
            }
            let loc_idx = next_loc.0 as usize;
            if view.loc_active_flags[loc_idx] == 0 {
                view.active_locations.push(next_loc);
            }
            view.loc_active_flags[loc_idx] |= ACTIVE_COMBAT;
            view.combat.battles.push(ActiveBattle {
                battle_id: bid,
                location: next_loc,
                attacker: owner,
                defender: def_nation,
                attacker_corps: vec![cid],
                defender_corps: defenders,
                progress_bp: 5_000,
                days_elapsed: 0,
            });
        }
    }
    dirty
}
