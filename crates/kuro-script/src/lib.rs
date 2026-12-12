#![deny(clippy::unwrap_used, clippy::expect_used, clippy::float_arithmetic)]

//! Deterministic integer bytecode trigger compiler and event VM for Kuro Engine (`T-20`, ADR-006).
//!
//! Compiles `.ron` event & news shards from `data/lore/` at boot into compact `Copy` integer
//! bytecode ops so runtime evaluation executes in nanoseconds with zero heap allocations.

mod ast;
pub mod compiler;
pub mod vm;

pub use compiler::{compile_events_and_news_str, era_key_to_id, parse_ymd_day_index};
pub use vm::{bitset_clear, bitset_has, bitset_set, eval_trigger_bytecode, TriggerEvalCtx};

use kuro_types::EventCategory;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use thiserror::Error;

pub const SCRIPT_SUBSYSTEM_VERSION: &str = "0.1.0-t20-bytecode";

#[derive(Debug, Error)]
pub enum ScriptError {
    #[error("RON syntax error in '{path}' at line {line}, col {col}: {message}")]
    RonParse {
        path: String,
        line: usize,
        col: usize,
        message: String,
    },
    #[error("Bytecode compile error in '{path}': {message}")]
    Compile { path: String, message: String },
}

/// Flat stack-machine integer bytecode instruction (`SCHEMA_SPEC.md §3`).
#[derive(Copy, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum TriggerOp {
    PushTrue,
    PushFalse,
    Not,
    And(u16),
    Or(u16),
    HasFlag(u16),
    HasGlobalFlag(u16),
    HasCapability(u16),
    EraIs(u8),
    EraAtLeast(u8),
    DateAtLeast(i64),
    ControlsState(u16),
    TreasuryAtLeast(i64),
    StabilityBelow(u16),
    StabilityAtLeast(u16),
    AtWar,
    WorldTensionAtLeast(i32),
}

/// Compiled pure-integer event effect (`SCHEMA_SPEC.md §4`).
#[derive(Copy, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum CompiledEffect {
    AddMoney(i64),
    AddMaterial(i64),
    AddManpower(i64),
    AddPoliticalPower(i32),
    AddStabilityBp(i32),
    SetFlag(u16),
    ClearFlag(u16),
    SetGlobalFlag(u16),
    ClearGlobalFlag(u16),
    AddStateInfra { state_sym: u16, delta: i8 },
    ScheduleEvent { event_idx: u16, delay_days: u32 },
    AddTensionBp(i32),
    UnlockCapability(u16),
    Noop,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CompiledOption {
    pub id: String,
    pub label_key: String,
    pub ai_weight_bp: u16,
    pub effects: Vec<CompiledEffect>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CompiledEvent {
    pub id: String,
    pub title_key: String,
    pub desc_key: String,
    pub era_id: u8,
    pub category: EventCategory,
    pub reference_year: i32,
    pub cooldown_days: u32,
    pub weight: u32,
    pub is_chain_followup: bool,
    pub chain_step: u8,
    pub chain_total: u8,
    pub focus_state_key: String,
    pub news_dispatch_idx: Option<u16>,
    pub trigger_code: Vec<TriggerOp>,
    pub options: Vec<CompiledOption>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CompiledNewsDispatch {
    pub id: String,
    pub severity: u8,
    pub era_id: u8,
    pub reference_year: i32,
    pub headline_key: String,
    pub body_key: String,
    pub flavor_response_key: String,
    pub origin_actor: String,
}

/// Immutable compiled bytecode event & news catalog loaded into `Arc<DataCatalog>`.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct CompiledEventCatalog {
    pub events: Vec<CompiledEvent>,
    pub news: Vec<CompiledNewsDispatch>,
    pub flag_names: Vec<String>,
    pub global_flag_names: Vec<String>,
    pub capability_names: Vec<String>,
    pub state_names: Vec<String>,
    pub event_index_by_id: BTreeMap<String, u16>,
    pub news_index_by_id: BTreeMap<String, u16>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    #[test]
    fn compiles_real_mexico_flagship_events_and_chains_to_bytecode() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..");
        let ev_path = root.join("data/lore/events/mexico_flagship.ron");
        let nw_path = root.join("data/lore/news/mexico_news.ron");
        let Ok(ev_src) = fs::read_to_string(&ev_path) else {
            panic!("missing mexico_flagship.ron");
        };
        let Ok(nw_src) = fs::read_to_string(&nw_path) else {
            panic!("missing mexico_news.ron");
        };
        let compiled = compile_events_and_news_str(
            &ev_path.display().to_string(),
            &ev_src,
            &nw_path.display().to_string(),
            &nw_src,
        );
        let Ok(cat) = compiled else {
            panic!("failed to compile mexico_flagship.ron: {compiled:?}");
        };
        assert!(cat.events.len() >= 18, "expected >= 18 Mexico events");
        assert!(
            cat.news.len() >= 18,
            "expected >= 18 Mexico news dispatches"
        );

        // Verify ScheduleEvent chain links resolved into dense integer indices + chain_step metadata.
        let Some(&san_luis_idx) = cat.event_index_by_id.get("evt_mx_plan_san_luis") else {
            panic!("missing evt_mx_plan_san_luis");
        };
        let san_luis = &cat.events[san_luis_idx as usize];
        assert_eq!(san_luis.chain_step, 1);
        assert!(san_luis.chain_total >= 2);
        assert!(san_luis.options[0]
            .effects
            .iter()
            .any(|e| matches!(e, CompiledEffect::ScheduleEvent { .. })));

        // Evaluate Fundidora Monterrey bytecode trigger on Day 0 (Era 0 + Controls state_nuevo_leon).
        let Some(&fund_idx) = cat.event_index_by_id.get("evt_mx_fundidora_monterrey") else {
            panic!("missing evt_mx_fundidora_monterrey");
        };
        let fund = &cat.events[fund_idx as usize];
        let nl_sym = cat
            .state_names
            .iter()
            .position(|s| s == "state_nuevo_leon")
            .unwrap_or(usize::MAX);
        assert_ne!(nl_sym, usize::MAX);
        let mut owned = Vec::new();
        bitset_set(&mut owned, nl_sym as u16);
        let ctx_ok = TriggerEvalCtx {
            day_index: 0,
            era_id: 0,
            treasury: 1_000,
            stability_bp: 7_500,
            at_war: false,
            world_tension_bp: 0,
            nation_flags: &[],
            global_flags: &[],
            capabilities: &[],
            owned_state_syms: &owned,
        };
        assert!(eval_trigger_bytecode(&fund.trigger_code, &ctx_ok));

        // Setting mx_fundidora_built flag flips trigger to false immediately!
        let mut nflags = Vec::new();
        let built_sym = cat
            .flag_names
            .iter()
            .position(|f| f == "mx_fundidora_built")
            .unwrap_or(0);
        bitset_set(&mut nflags, built_sym as u16);
        let ctx_done = TriggerEvalCtx {
            nation_flags: &nflags,
            ..ctx_ok
        };
        assert!(!eval_trigger_bytecode(&fund.trigger_code, &ctx_done));
    }
}
