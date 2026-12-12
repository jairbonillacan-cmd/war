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
