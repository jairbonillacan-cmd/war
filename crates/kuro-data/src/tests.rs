use super::*;
use std::path::PathBuf;

#[test]
fn loads_starter_mexico_data_and_l10n_parity() {
    let data_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("data");
    let res = DataCatalog::load_from_dir(&data_dir);
    assert!(res.is_ok(), "Failed to load starter data/: {res:?}");
    if let Ok(catalog) = res {
        assert_eq!(catalog.terrains.len(), 7);
        assert_eq!(catalog.eras.len(), 6);
        assert!(
            catalog.eras.iter().any(|e| e.end_year.is_none()),
            "Expected unbounded 2100+ frontier era"
        );
        assert_eq!(catalog.scenarios.len(), 1);
        assert_eq!(catalog.scenarios[0].factions.len(), 8);

        let total_states: usize = catalog.scenarios[0]
            .factions
            .iter()
            .map(|f| f.state_keys.len())
            .sum();
        assert_eq!(
            total_states, 32,
            "Expected all 32 Mexican states mapped across 8 blocs"
        );

        // 100% EN / ES key parity check.
        assert!(!catalog.l10n_en.is_empty());
        assert_eq!(catalog.l10n_en.len(), catalog.l10n_es.len());
        for key in catalog.l10n_en.keys() {
            assert!(
                catalog.l10n_es.contains_key(key),
                "Missing ES translation for key '{key}'"
            );
        }
        for f in &catalog.scenarios[0].factions {
            assert!(catalog.l10n_en.contains_key(&f.key));
            assert!(catalog.l10n_en.contains_key(&f.trait_key));
        }
    }
}

#[test]
fn malformed_ron_reports_file_path_and_line_number() {
    let bad_ron = "(\n    terrains: [\n        (\n            id: TerrainId(0),\n            move_cost: NOT_A_NUMBER,\n        ),\n    ],\n)\n";
    let err = parse_terrains_str("data/terrain/bad.ron", bad_ron);
    assert!(err.is_err());
    if let Err(e) = err {
        let msg = e.to_string();
        assert!(
            msg.contains("data/terrain/bad.ron"),
            "Missing file path: {msg}"
        );
        assert!(
            msg.contains("line 5"),
            "Missing accurate line number: {msg}"
        );
    }
}

#[test]
fn semantic_validation_rejects_invalid_terrains_eras_and_scenarios() {
    let zero_move = r#"(terrains: [(id: TerrainId(0), key: "plains", move_cost: 0, defense_bonus_bp: 0, supply_penalty_bp: 0, impassable: false)])"#;
    assert!(matches!(
        parse_terrains_str("zero.ron", zero_move),
        Err(KuroDataError::Validation { .. })
    ));

    let bad_era = r#"(eras: [(id: 0, key: "broken", start_year: 2050, end_year: Some(1990), research_cost_scale_bp: 10000)])"#;
    assert!(matches!(
        parse_eras_str("bad_era.ron", bad_era),
        Err(KuroDataError::Validation { .. })
    ));

    let valid_eras = vec![EraDef {
        id: 0,
        key: "era0".to_string(),
        start_year: 1900,
        end_year: Some(1918),
        research_cost_scale_bp: 10_000,
    }];
    let bad_scenario = r#"(id: "s1", start_day_index: 0, era_id: 99, factions: [(nation_id: NationId(0), key: "f0", capital_state: StateId(0), color_rgb: (1,2,3), starting_money: 10, starting_material: 10, starting_manpower: 10, stability_bp: 5000, trait_key: "t")])"#;
    assert!(matches!(
        parse_scenario_str("bad_scen.ron", bad_scenario, &valid_eras),
        Err(KuroDataError::Validation { .. })
    ));

    let high_stab = r#"(id: "s1", start_day_index: 0, era_id: 0, factions: [(nation_id: NationId(0), key: "f0", capital_state: StateId(0), color_rgb: (1,2,3), starting_money: 10, starting_material: 10, starting_manpower: 10, stability_bp: 15000, trait_key: "t")])"#;
    assert!(matches!(
        parse_scenario_str("high_stab.ron", high_stab, &valid_eras),
        Err(KuroDataError::Validation { .. })
    ));
}

#[test]
fn validation_enforces_dense_ids_trait_keys_capital_uniqueness_and_l10n_parity() {
    // Non-dense TerrainId (skips 0)
    let gap_terrain = r#"(terrains: [(id: TerrainId(1), key: "plains", move_cost: 100, defense_bonus_bp: 0, supply_penalty_bp: 0, impassable: false)])"#;
    assert!(
        matches!(
            parse_terrains_str("gap.ron", gap_terrain),
            Err(KuroDataError::Validation { .. })
        ),
        "non-dense TerrainId must be rejected"
    );

    let valid_eras = vec![EraDef {
        id: 0,
        key: "era0".to_string(),
        start_year: 1900,
        end_year: Some(1918),
        research_cost_scale_bp: 10_000,
    }];

    // Non-dense NationId (skips 0)
    let gap_nation = r#"(id: "s1", start_day_index: 0, era_id: 0, factions: [(nation_id: NationId(2), key: "f0", capital_state: StateId(0), color_rgb: (1,2,3), starting_money: 10, starting_material: 10, starting_manpower: 10, stability_bp: 5000, trait_key: "t")])"#;
    assert!(
        matches!(
            parse_scenario_str("gap_nat.ron", gap_nation, &valid_eras),
            Err(KuroDataError::Validation { .. })
        ),
        "non-dense NationId must be rejected"
    );

    // Empty trait_key
    let empty_trait = r#"(id: "s1", start_day_index: 0, era_id: 0, factions: [(nation_id: NationId(0), key: "f0", capital_state: StateId(0), color_rgb: (1,2,3), starting_money: 10, starting_material: 10, starting_manpower: 10, stability_bp: 5000, trait_key: "   ")])"#;
    assert!(
        matches!(
            parse_scenario_str("empty_trait.ron", empty_trait, &valid_eras),
            Err(KuroDataError::Validation { .. })
        ),
        "empty trait_key must be rejected"
    );

    // Duplicate capital_state across factions
    let dup_cap = r#"(id: "s1", start_day_index: 0, era_id: 0, factions: [
        (nation_id: NationId(0), key: "f0", capital_state: StateId(0), color_rgb: (1,2,3), starting_money: 10, starting_material: 10, starting_manpower: 10, stability_bp: 5000, trait_key: "t0"),
        (nation_id: NationId(1), key: "f1", capital_state: StateId(0), color_rgb: (4,5,6), starting_money: 10, starting_material: 10, starting_manpower: 10, stability_bp: 5000, trait_key: "t1")
    ])"#;
    assert!(
        matches!(
            parse_scenario_str("dup_cap.ron", dup_cap, &valid_eras),
            Err(KuroDataError::Validation { .. })
        ),
        "duplicate capital_state must be rejected"
    );
}

#[test]
fn load_from_dir_rejects_missing_or_mismatched_localization_files() {
    let base = std::env::temp_dir().join(format!("kuro_data_r17_{}_{}", std::process::id(), 901));
    let _ = fs::remove_dir_all(&base);
    let _ = fs::create_dir_all(base.join("terrain"));
    let _ = fs::create_dir_all(base.join("eras"));
    let _ = fs::create_dir_all(base.join("scenarios"));
    let _ = fs::create_dir_all(base.join("localization"));

    let write = |rel: &str, body: &str| {
        let p = base.join(rel);
        assert!(fs::write(&p, body).is_ok(), "write {p:?}");
    };
    write(
        "terrain/terrains.ron",
        r#"(terrains: [(id: TerrainId(0), key: "plains", move_cost: 100, defense_bonus_bp: 0, supply_penalty_bp: 0, impassable: false)])"#,
    );
    write(
        "eras/eras.ron",
        r#"(eras: [(id: 0, key: "era0", start_year: 1900, end_year: None, research_cost_scale_bp: 10000)])"#,
    );
    write(
        "scenarios/mexico_blocks.ron",
        r#"(id: "s0", start_day_index: 0, era_id: 0, factions: [(nation_id: NationId(0), key: "f0", capital_state: StateId(0), color_rgb: (1,2,3), starting_money: 10, starting_material: 10, starting_manpower: 10, stability_bp: 5000, trait_key: "t0")])"#,
    );

    // Missing en.ron & es.ron MUST fail (never silently return empty maps).
    assert!(
        matches!(
            DataCatalog::load_from_dir(&base),
            Err(KuroDataError::Io { .. })
        ),
        "missing localization files must error"
    );

    // Mismatched EN/ES keys MUST fail validation.
    write(
        "localization/en.ron",
        r#"(language: "en", entries: {"a": "A", "b": "B"})"#,
    );
    write(
        "localization/es.ron",
        r#"(language: "es", entries: {"a": "A"})"#,
    );
    assert!(
        matches!(
            DataCatalog::load_from_dir(&base),
            Err(KuroDataError::Validation { .. })
        ),
        "EN/ES key mismatch must fail validation"
    );

    // Matching EN/ES keys succeeds.
    write(
        "localization/es.ron",
        r#"(language: "es", entries: {"a": "A", "b": "B"})"#,
    );
    assert!(DataCatalog::load_from_dir(&base).is_ok());

    let _ = fs::remove_dir_all(&base);
}
