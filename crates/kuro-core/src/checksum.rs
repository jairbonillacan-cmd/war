//! Deterministic BLAKE3 checksum covering every persistent column of `WorldState` (R-07).

use crate::WorldState;

impl WorldState {
    /// Computes the deterministic BLAKE3 checksum strictly over all persistent simulation state.
    /// UI/session fields (`map_mode`, `observe_mode`, etc.) are excluded by construction.
    pub fn compute_checksum(&self) -> [u8; 32] {
        let mut h = blake3::Hasher::new();
        h.update(&self.date.day_index.to_le_bytes());
        h.update(&self.tick_count.to_le_bytes());
        h.update(&self.world_seed.to_le_bytes());

        h.update(&(self.nations.len() as u64).to_le_bytes());
        for &v in &self.nations.money {
            h.update(&v.to_le_bytes());
        }
        for &v in &self.nations.material {
            h.update(&v.to_le_bytes());
        }
        for &v in &self.nations.manpower {
            h.update(&v.to_le_bytes());
        }
        for &v in &self.nations.stability_bp {
            h.update(&v.to_le_bytes());
        }
        for &v in &self.nations.political_power {
            h.update(&v.to_le_bytes());
        }
        for &v in &self.nations.tax_rate_bp {
            h.update(&v.to_le_bytes());
        }
        for &v in &self.nations.conscription_bp {
            h.update(&v.to_le_bytes());
        }
        for &v in &self.nations.capital_location {
            h.update(&v.0.to_le_bytes());
        }
        for &v in &self.nations.supply_range_bp {
            h.update(&v.to_le_bytes());
        }
        for &v in &self.nations.mil_output_bp {
            h.update(&v.to_le_bytes());
        }
        for &v in &self.nations.base_prod_eff_bp {
            h.update(&v.to_le_bytes());
        }

        h.update(&(self.states.len() as u64).to_le_bytes());
        for &v in &self.states.owner {
            h.update(&v.0.to_le_bytes());
        }
        for &v in &self.states.capital {
            h.update(&v.0.to_le_bytes());
        }
        for &v in &self.states.population {
            h.update(&v.to_le_bytes());
        }
        for &v in &self.states.control_bp {
            h.update(&v.to_le_bytes());
        }
        for &v in &self.states.civ_factories {
            h.update(&v.to_le_bytes());
        }
        for &v in &self.states.mil_factories {
            h.update(&v.to_le_bytes());
        }
        h.update(&self.states.infra_level);
        for &b in &self.states.is_active_control {
            h.update(&[u8::from(b)]);
        }
        h.update(&(self.states.active_control_states.len() as u64).to_le_bytes());
        for &st in &self.states.active_control_states {
            h.update(&st.0.to_le_bytes());
        }

        h.update(&(self.locations.len() as u64).to_le_bytes());
        for &v in &self.locations.owner {
            h.update(&v.0.to_le_bytes());
        }
        for &v in &self.locations.controller {
            h.update(&v.0.to_le_bytes());
        }
        for &v in &self.locations.state_id {
            h.update(&v.0.to_le_bytes());
        }
        for &v in &self.locations.supply_bp {
            h.update(&v.to_le_bytes());
        }
        for &v in &self.locations.supply_target_bp {
            h.update(&v.to_le_bytes());
        }
        h.update(&self.locations.fort_level);
        h.update(&self.locations.infra_level);
        for &b in &self.locations.impassable {
            h.update(&[u8::from(b)]);
        }
        h.update(&self.locations.active_flags);
        h.update(&(self.locations.active_locations.len() as u64).to_le_bytes());
        for &loc in &self.locations.active_locations {
            h.update(&loc.0.to_le_bytes());
        }

        h.update(&self.corps.next_id.to_le_bytes());
        h.update(&(self.corps.len() as u64).to_le_bytes());
        for &cid in &self.corps.id {
            h.update(&cid.0.to_le_bytes());
        }
        for &o in &self.corps.owner {
            h.update(&o.0.to_le_bytes());
        }
        for &ord in &self.corps.ordinal {
            h.update(&ord.to_le_bytes());
        }
        for &loc in &self.corps.location {
            h.update(&loc.0.to_le_bytes());
        }
        for b in &self.corps.brigades {
            h.update(b);
        }
        for &v in &self.corps.org_bp {
            h.update(&v.to_le_bytes());
        }
        for &v in &self.corps.strength_bp {
            h.update(&v.to_le_bytes());
        }
        for &v in &self.corps.entrench_bp {
            h.update(&v.to_le_bytes());
        }
        for &ord in &self.corps.frontline_order {
            h.update(&[ord as u8]);
        }
        for route in &self.corps.path {
            h.update(&(route.len() as u64).to_le_bytes());
            for &(hop_loc, hop_cost) in route {
                h.update(&hop_loc.0.to_le_bytes());
                h.update(&hop_cost.to_le_bytes());
            }
        }
        for &v in &self.corps.move_progress_bp {
            h.update(&v.to_le_bytes());
        }
        for &b in &self.corps.in_combat {
            h.update(&[u8::from(b)]);
        }
        for &b in &self.corps.is_active {
            h.update(&[u8::from(b)]);
        }
        h.update(&(self.corps.active_slots.len() as u64).to_le_bytes());
        for &slot in &self.corps.active_slots {
            h.update(&(slot as u64).to_le_bytes());
        }

        h.update(&(self.wars.len() as u64).to_le_bytes());
        for &(a, b) in &self.wars {
            h.update(&a.0.to_le_bytes());
            h.update(&b.0.to_le_bytes());
        }
        h.update(&self.combat.next_battle_id.to_le_bytes());
        h.update(&(self.combat.battles.len() as u64).to_le_bytes());
        for b in &self.combat.battles {
            h.update(&b.battle_id.to_le_bytes());
            h.update(&b.location.0.to_le_bytes());
            h.update(&b.attacker.0.to_le_bytes());
            h.update(&b.defender.0.to_le_bytes());
            h.update(&b.progress_bp.to_le_bytes());
            h.update(&b.days_elapsed.to_le_bytes());
        }
        h.update(&(self.combat.capital_timers.len() as u64).to_le_bytes());
        for t in &self.combat.capital_timers {
            h.update(&t.state_id.0.to_le_bytes());
            h.update(&t.capital_loc.0.to_le_bytes());
            h.update(&t.occupier.0.to_le_bytes());
            h.update(&[t.days_remaining]);
        }
        for nation_models in &self.weapons.models {
            for m in nation_models {
                h.update(&(m.name.len() as u32).to_le_bytes());
                h.update(m.name.as_bytes());
                h.update(&[m.generation, m.attack_pts, m.defense_pts, m.mass_prod_pts]);
            }
        }
        for nation_lines in &self.weapons.lines {
            for l in nation_lines {
                h.update(&l.assigned_factories.to_le_bytes());
                h.update(&l.efficiency_bp.to_le_bytes());
                h.update(&l.progress_bp.to_le_bytes());
            }
        }
        for nation_stock in &self.weapon_stockpile {
            for fam in nation_stock {
                for &qty in fam {
                    h.update(&qty.to_le_bytes());
                }
            }
        }
        for &dirty in &self.supply_dirty_nations {
            h.update(&[u8::from(dirty)]);
        }
        for &m in &self.tech.completed_mask {
            h.update(&m.to_le_bytes());
        }
        for &fl in &self.tech.frontier_level {
            h.update(&fl.to_le_bytes());
        }
        for &a in &self.tech.active_tech {
            h.update(&[a.unwrap_or(u8::MAX)]);
        }
        for &p in &self.tech.progress_bp {
            h.update(&p.to_le_bytes());
        }
        for &s in &self.tech.research_speed_bp {
            h.update(&s.to_le_bytes());
        }
        h.update(&self.country.tax_law);
        h.update(&self.country.conscription_law);
        h.update(&self.country.economy_law);
        for &cs in &self.country.construction_speed_bp {
            h.update(&cs.to_le_bytes());
        }
        for q in &self.country.queues {
            h.update(&(q.len() as u32).to_le_bytes());
            for item in q {
                h.update(&item.state_id.0.to_le_bytes());
                h.update(&[item.building as u8]);
                h.update(&item.progress_bp.to_le_bytes());
                h.update(&item.cost_days.to_le_bytes());
            }
        }
        h.update(&(self.diplomacy.relations.len() as u32).to_le_bytes());
        for row in &self.diplomacy.relations {
            for &rel in row {
                h.update(&rel.to_le_bytes());
            }
        }
        h.update(&(self.diplomacy.alliances.len() as u32).to_le_bytes());
        for &(a, b) in &self.diplomacy.alliances {
            h.update(&a.0.to_le_bytes());
            h.update(&b.0.to_le_bytes());
        }
        for &disc in &self.diplomacy.market_discount_bp {
            h.update(&disc.to_le_bytes());
        }
        h.update(&self.events.world_tension_bp.to_le_bytes());
        h.update(&self.events.fired_total.to_le_bytes());
        h.update(&self.events.next_ticker_seq.to_le_bytes());
        for nf in &self.events.nation_flags {
            h.update(&(nf.len() as u32).to_le_bytes());
            for &w in nf {
                h.update(&w.to_le_bytes());
            }
        }
        for &w in &self.events.global_flags {
            h.update(&w.to_le_bytes());
        }
        for &w in &self.events.capabilities {
            h.update(&w.to_le_bytes());
        }
        for &lp in &self.events.last_pulse_day {
            h.update(&lp.to_le_bytes());
        }
        for &(n, e, until) in &self.events.cooldowns {
            h.update(&n.0.to_le_bytes());
            h.update(&e.to_le_bytes());
            h.update(&until.to_le_bytes());
        }
        for s in &self.events.scheduled {
            h.update(&s.fire_day.to_le_bytes());
            h.update(&s.nation.0.to_le_bytes());
            h.update(&s.event_idx.to_le_bytes());
        }
        for p in &self.events.pending_events {
            h.update(&p.nation.0.to_le_bytes());
            h.update(&p.event_idx.to_le_bytes());
        }
        for n in &self.events.pending_news {
            h.update(&n.dispatch_idx.to_le_bytes());
            h.update(&n.fired_day.to_le_bytes());
        }

        *h.finalize().as_bytes()
    }

    pub fn compute_checksum_short_hex(&self) -> String {
        let bytes = self.compute_checksum();
        let mut out = String::with_capacity(16);
        for b in bytes.iter().take(8) {
            use std::fmt::Write;
            let _ = write!(&mut out, "{b:02x}");
        }
        out
    }
}
