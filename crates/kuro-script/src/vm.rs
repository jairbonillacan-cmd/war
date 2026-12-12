//! Zero-allocation integer bytecode trigger VM (`T-20`, ADR-006).

use crate::TriggerOp;

/// Read-only simulation probe passed to `eval_trigger_bytecode` with zero heap allocations.
pub struct TriggerEvalCtx<'a> {
    pub day_index: i64,
    pub era_id: u8,
    pub treasury: i64,
    pub stability_bp: u16,
    pub at_war: bool,
    pub world_tension_bp: i32,
    pub nation_flags: &'a [u64],
    pub global_flags: &'a [u64],
    pub capabilities: &'a [u64],
    /// Pre-mapped bitmask of owned state symbol indices for the evaluated nation.
    pub owned_state_syms: &'a [u64],
}

#[inline]
pub fn bitset_has(words: &[u64], bit: u16) -> bool {
    let idx = (bit as usize) / 64;
    let shift = (bit as usize) % 64;
    words.get(idx).is_some_and(|w| (w & (1u64 << shift)) != 0)
}

#[inline]
pub fn bitset_set(words: &mut Vec<u64>, bit: u16) {
    let idx = (bit as usize) / 64;
    let shift = (bit as usize) % 64;
    if words.len() <= idx {
        words.resize(idx + 1, 0);
    }
    words[idx] |= 1u64 << shift;
}

#[inline]
pub fn bitset_clear(words: &mut [u64], bit: u16) {
    let idx = (bit as usize) / 64;
    let shift = (bit as usize) % 64;
    if let Some(w) = words.get_mut(idx) {
        *w &= !(1u64 << shift);
    }
}

/// Evaluates compiled trigger bytecode on a fixed 32-slot stack (0 heap allocations).
pub fn eval_trigger_bytecode(ops: &[TriggerOp], ctx: &TriggerEvalCtx<'_>) -> bool {
    let mut stack = [false; 32];
    let mut sp: usize = 0;

    for &op in ops {
        match op {
            TriggerOp::PushTrue => {
                if sp < stack.len() {
                    stack[sp] = true;
                    sp += 1;
                }
            }
            TriggerOp::PushFalse => {
                if sp < stack.len() {
                    stack[sp] = false;
                    sp += 1;
                }
            }
            TriggerOp::Not => {
                if sp > 0 {
                    stack[sp - 1] = !stack[sp - 1];
                }
            }
            TriggerOp::And(n) => {
                let count = (n as usize).min(sp);
                let base = sp - count;
                let mut acc = true;
                for &v in &stack[base..sp] {
                    acc &= v;
                }
                sp = base;
                if sp < stack.len() {
                    stack[sp] = acc;
                    sp += 1;
                }
            }
            TriggerOp::Or(n) => {
                let count = (n as usize).min(sp);
                let base = sp - count;
                let mut acc = false;
                for &v in &stack[base..sp] {
                    acc |= v;
                }
                sp = base;
                if sp < stack.len() {
                    stack[sp] = acc;
                    sp += 1;
                }
            }
            TriggerOp::HasFlag(sym) => {
                if sp < stack.len() {
                    stack[sp] = bitset_has(ctx.nation_flags, sym);
                    sp += 1;
                }
            }
            TriggerOp::HasGlobalFlag(sym) => {
                if sp < stack.len() {
                    stack[sp] = bitset_has(ctx.global_flags, sym);
                    sp += 1;
                }
            }
            TriggerOp::HasCapability(sym) => {
                if sp < stack.len() {
                    stack[sp] = bitset_has(ctx.capabilities, sym);
                    sp += 1;
                }
            }
            TriggerOp::EraIs(e) => {
                if sp < stack.len() {
                    stack[sp] = ctx.era_id == e;
                    sp += 1;
                }
            }
            TriggerOp::EraAtLeast(e) => {
                if sp < stack.len() {
                    stack[sp] = ctx.era_id >= e;
                    sp += 1;
                }
            }
            TriggerOp::DateAtLeast(day) => {
                if sp < stack.len() {
                    stack[sp] = ctx.day_index >= day;
                    sp += 1;
                }
            }
            TriggerOp::ControlsState(sym) => {
                if sp < stack.len() {
                    stack[sp] = bitset_has(ctx.owned_state_syms, sym);
                    sp += 1;
                }
            }
            TriggerOp::TreasuryAtLeast(v) => {
                if sp < stack.len() {
                    stack[sp] = ctx.treasury >= v;
                    sp += 1;
                }
            }
            TriggerOp::StabilityBelow(bp) => {
                if sp < stack.len() {
                    stack[sp] = ctx.stability_bp < bp;
                    sp += 1;
                }
            }
            TriggerOp::StabilityAtLeast(bp) => {
                if sp < stack.len() {
                    stack[sp] = ctx.stability_bp >= bp;
                    sp += 1;
                }
            }
            TriggerOp::AtWar => {
                if sp < stack.len() {
                    stack[sp] = ctx.at_war;
                    sp += 1;
                }
            }
            TriggerOp::WorldTensionAtLeast(bp) => {
                if sp < stack.len() {
                    stack[sp] = ctx.world_tension_bp >= bp;
                    sp += 1;
                }
            }
        }
    }
    sp > 0 && stack[sp - 1]
}
