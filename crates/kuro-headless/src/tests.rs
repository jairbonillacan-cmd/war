use super::*;

fn s(items: &[&str]) -> Vec<String> {
    items.iter().map(|v| (*v).to_string()).collect()
}

#[test]
fn cli_rejects_invalid_days_unknown_world_size_and_unknown_flags() {
    assert!(parse_cli(&s(&["bin", "--days", "abc"])).is_err());
    assert!(parse_cli(&s(&["bin", "--days"])).is_err());
    assert!(parse_cli(&s(&["bin", "--world-size", "typo"])).is_err());
    assert!(parse_cli(&s(&["bin", "--world-size"])).is_err());
    assert!(parse_cli(&s(&["bin", "--bench-module", "bogus"])).is_err());
    assert!(parse_cli(&s(&["bin", "--bogus-flag"])).is_err());
}

#[test]
fn cli_parses_valid_world_sizes_and_bench_targets() {
    let c1 = parse_cli(&s(&[
        "bin",
        "--world-size",
        "mexico",
        "--days",
        "30",
        "--active",
    ]));
    assert_eq!(
        c1,
        Ok(CliConfig {
            days: 30,
            world_size: WorldSize::Mexico,
            active_front: true,
            bench_module: None,
        })
    );
    for target in VALID_BENCHES {
        let parsed = parse_cli(&s(&["bin", "--bench-module", target]));
        assert!(parsed.is_ok(), "valid bench target '{target}' rejected");
    }
}

#[test]
fn reseed_active_window_keeps_world_awake_and_valid() {
    let map = MapStaticData::synthetic_mexico_placeholder();
    let mut world = WorldState::new_phase0_demo(&map);
    reseed_active_window(&mut world);
    let m = world.step_day();
    assert!(m.active_states_processed > 0);
    assert!(m.active_locations_processed > 0);
    assert_eq!(world.verify_invariants(), Ok(()));
}
