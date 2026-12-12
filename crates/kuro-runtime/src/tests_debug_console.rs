use crate::debug_console::{
    parse_debug_command, parse_unit_decimal_to_bp, DebugCommandAction, HELP_TEXT,
};
use kuro_types::{CorpsId, FrontlineOrder, RuntimeControl, RuntimeMessage, SimCommand};

#[test]
fn unit_decimal_parser_handles_valid_rounding_and_invalid_inputs() {
    assert_eq!(parse_unit_decimal_to_bp("0"), Some(0));
    assert_eq!(parse_unit_decimal_to_bp("0.0"), Some(0));
    assert_eq!(parse_unit_decimal_to_bp("0."), Some(0));
    assert_eq!(parse_unit_decimal_to_bp(".5"), Some(5_000));
    assert_eq!(parse_unit_decimal_to_bp("+0.5"), Some(5_000));
    assert_eq!(parse_unit_decimal_to_bp("0.5"), Some(5_000));
    assert_eq!(parse_unit_decimal_to_bp("0.99"), Some(9_900));
    assert_eq!(parse_unit_decimal_to_bp("0.12344"), Some(1_234));
    assert_eq!(parse_unit_decimal_to_bp("0.12345"), Some(1_235));
    assert_eq!(parse_unit_decimal_to_bp("0.99999"), Some(10_000));
    assert_eq!(parse_unit_decimal_to_bp("1"), Some(10_000));
    assert_eq!(parse_unit_decimal_to_bp("1."), Some(10_000));
    assert_eq!(parse_unit_decimal_to_bp("1.0000"), Some(10_000));
    assert_eq!(parse_unit_decimal_to_bp(""), None);
    assert_eq!(parse_unit_decimal_to_bp(" "), None);
    assert_eq!(parse_unit_decimal_to_bp("+"), None);
    assert_eq!(parse_unit_decimal_to_bp("++0.5"), None);
    assert_eq!(parse_unit_decimal_to_bp("+."), None);
    assert_eq!(parse_unit_decimal_to_bp("."), None);
    assert_eq!(parse_unit_decimal_to_bp("-0.2"), None);
    assert_eq!(parse_unit_decimal_to_bp("-0"), None);
    assert_eq!(parse_unit_decimal_to_bp("0.5.0"), None);
    assert_eq!(parse_unit_decimal_to_bp("0.+5"), None);
    assert_eq!(parse_unit_decimal_to_bp("1.00001"), None);
    assert_eq!(parse_unit_decimal_to_bp("1.01"), None);
    assert_eq!(parse_unit_decimal_to_bp("2"), None);
    assert_eq!(parse_unit_decimal_to_bp("abc"), None);
}

#[test]
fn parse_debug_command_routes_sim_and_control_commands_cleanly() {
    assert_eq!(
        parse_debug_command("   "),
        DebugCommandAction::Reply(String::new())
    );
    assert_eq!(
        parse_debug_command("help"),
        DebugCommandAction::Reply(HELP_TEXT.to_string())
    );
    assert_eq!(
        parse_debug_command("OBSERVE"),
        DebugCommandAction::Enqueue {
            message: RuntimeMessage::Control(RuntimeControl::ToggleObserve),
            reply: "-> ToggleObserve queued".to_string(),
        }
    );
    assert_eq!(
        parse_debug_command("reload_data"),
        DebugCommandAction::Enqueue {
            message: RuntimeMessage::Control(RuntimeControl::ReloadData),
            reply: "-> ReloadData queued".to_string(),
        }
    );
    assert_eq!(
        parse_debug_command("dump_checksum"),
        DebugCommandAction::Enqueue {
            message: RuntimeMessage::Control(RuntimeControl::DumpChecksum),
            reply: "-> DumpChecksum queued".to_string(),
        }
    );
    assert_eq!(
        parse_debug_command("pause"),
        DebugCommandAction::Enqueue {
            message: RuntimeMessage::Control(RuntimeControl::TogglePause),
            reply: "-> TogglePause queued".to_string(),
        }
    );
    assert_eq!(
        parse_debug_command("toggle_debug_ids"),
        DebugCommandAction::ToggleDebugIds
    );
    assert_eq!(
        parse_debug_command("speed 99"),
        DebugCommandAction::Enqueue {
            message: RuntimeMessage::Control(RuntimeControl::SetSpeed { speed: 5 }),
            reply: "-> SetSpeed(5) queued".to_string(),
        }
    );
    assert_eq!(
        parse_debug_command("ping"),
        DebugCommandAction::Enqueue {
            message: RuntimeMessage::Control(RuntimeControl::Ping { nonce: 1 }),
            reply: "-> Ping(1) queued".to_string(),
        }
    );
    assert_eq!(
        parse_debug_command("ping 77"),
        DebugCommandAction::Enqueue {
            message: RuntimeMessage::Control(RuntimeControl::Ping { nonce: 77 }),
            reply: "-> Ping(77) queued".to_string(),
        }
    );
    assert_eq!(
        parse_debug_command("give_resources -100 350"),
        DebugCommandAction::Enqueue {
            message: RuntimeMessage::Sim(SimCommand::GiveResources {
                money: -100,
                material: 350,
            }),
            reply: "-> GiveResources(money=-100, material=350)".to_string(),
        }
    );
    assert_eq!(
        parse_debug_command("fire_event mx_quake"),
        DebugCommandAction::Enqueue {
            message: RuntimeMessage::Sim(SimCommand::FireEvent {
                event_id: "mx_quake".to_string(),
            }),
            reply: "-> FireEvent('mx_quake') queued".to_string(),
        }
    );
    assert_eq!(
        parse_debug_command("frontline 0 attack"),
        DebugCommandAction::Enqueue {
            message: RuntimeMessage::Sim(SimCommand::SetFrontlineOrder {
                corps_id: CorpsId(0),
                order: FrontlineOrder::Attack,
            }),
            reply: "-> SetFrontlineOrder(corps=0, order=Attack) queued".to_string(),
        }
    );
    assert_eq!(
        parse_debug_command("pick 0.5 0.99"),
        DebugCommandAction::PickUvBp {
            u_bp: 5_000,
            v_bp: 9_900,
            raw_u: "0.5".to_string(),
            raw_v: "0.99".to_string(),
        }
    );
    assert_eq!(
        parse_debug_command("bogus"),
        DebugCommandAction::Reply("Unknown command: 'bogus'. Type 'help'.".to_string())
    );
}
