use super::*;

fn is_leap_year(year: i64) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

#[test]
fn sim_date_gregorian_accuracy_1900_to_2500() {
    assert_eq!(SimDate::START_1900.to_ymd(), (1900, 1, 1));
    assert_eq!(SimDate::START_1900.to_string(), "1900-01-01");
    assert!(SimDate::START_1900.is_first_of_year());
    assert!(SimDate::START_1900.is_first_of_month());

    let mut expected_y: i64 = 1900;
    let mut expected_m: u8 = 1;
    let mut expected_d: u8 = 1;
    let mut cur = SimDate::START_1900;

    while expected_y <= 2500 {
        assert_eq!(cur.to_ymd(), (expected_y, expected_m, expected_d));
        assert_eq!(cur.is_first_of_month(), expected_d == 1);
        assert_eq!(cur.is_first_of_year(), expected_m == 1 && expected_d == 1);

        let days_in_month = match expected_m {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 => {
                if is_leap_year(expected_y) {
                    29
                } else {
                    28
                }
            }
            _ => 30,
        };
        expected_d += 1;
        if expected_d > days_in_month {
            expected_d = 1;
            expected_m += 1;
            if expected_m > 12 {
                expected_m = 1;
                expected_y += 1;
            }
        }
        cur = cur.next_day();
    }
    assert_eq!(cur.to_ymd(), (2501, 1, 1));
}

#[test]
fn runtime_message_deserializes_sim_and_control_from_flat_json() {
    let sim_json = r#"{"type":"give_resources","money":250,"material":100}"#;
    let sim_parsed = serde_json::from_str::<RuntimeMessage>(sim_json);
    assert_eq!(
        sim_parsed.ok(),
        Some(RuntimeMessage::Sim(SimCommand::GiveResources {
            money: 250,
            material: 100,
        }))
    );

    let fl_json = r#"{"type":"set_frontline_order","corps_id":2,"order":"Attack"}"#;
    let fl_parsed = serde_json::from_str::<RuntimeMessage>(fl_json);
    assert_eq!(
        fl_parsed.ok(),
        Some(RuntimeMessage::Sim(SimCommand::SetFrontlineOrder {
            corps_id: CorpsId(2),
            order: FrontlineOrder::Attack,
        }))
    );

    let ctrl_json = r#"{"type":"set_speed","speed":4}"#;
    let ctrl_parsed = serde_json::from_str::<RuntimeMessage>(ctrl_json);
    assert_eq!(
        ctrl_parsed.ok(),
        Some(RuntimeMessage::Control(RuntimeControl::SetSpeed {
            speed: 4,
        }))
    );
}
