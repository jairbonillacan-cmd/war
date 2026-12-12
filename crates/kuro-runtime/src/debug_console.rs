//! Pure-Rust Jomini-style F1 debug console parser (float-free, zero presentation dependencies).

use kuro_types::{RuntimeControl, RuntimeMessage, SimCommand};

pub const HELP_TEXT: &str = "F1 Commands: help | observe | reload_data | dump_checksum | speed <0..5> | pause | ping [n] | give_resources <money> <mat> | fire_event <id> | pick <u> <v>";

/// Parsed result of a single debug console command line.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DebugCommandAction {
    Reply(String),
    Enqueue {
        message: RuntimeMessage,
        reply: String,
    },
    PickUvBp {
        u_bp: Option<u32>,
        v_bp: Option<u32>,
        raw_u: String,
        raw_v: String,
    },
}

/// Parses a unit decimal string in `[0.0, 1.0]` directly into basis points (`0..=10_000`)
/// using pure integer arithmetic so `kuro-runtime` stays strictly float-free.
pub fn parse_unit_decimal_to_bp(input: &str) -> Option<u32> {
    let trimmed = input.trim();
    if trimmed.is_empty() || trimmed.starts_with('-') {
        return None;
    }
    let unsigned = trimmed.strip_prefix('+').unwrap_or(trimmed);
    let mut split = unsigned.split('.');
    let int_str = split.next().unwrap_or("");
    let frac_str = split.next();
    if split.next().is_some() {
        return None;
    }

    let int_part: u32 = if int_str.is_empty() {
        0
    } else {
        int_str.parse::<u32>().ok()?
    };
    if int_part > 1 {
        return None;
    }

    let mut frac_bp: u32 = 0;
    if let Some(frac) = frac_str {
        if int_str.is_empty() && frac.is_empty() {
            return None;
        }
        let mut scale: u32 = 1_000;
        let mut round_up = false;
        for (idx, b) in frac.bytes().enumerate() {
            if !b.is_ascii_digit() {
                return None;
            }
            let digit = u32::from(b - b'0');
            if idx < 4 {
                frac_bp = frac_bp.saturating_add(digit.saturating_mul(scale));
                scale /= 10;
            } else if idx == 4 && digit >= 5 {
                round_up = true;
            }
        }
        if round_up {
            frac_bp = frac_bp.saturating_add(1);
        }
    }

    let total = int_part.saturating_mul(10_000).saturating_add(frac_bp);
    if total > 10_000 {
        None
    } else {
        Some(total)
    }
}

/// Parses a single F1 debug console line into a typed `DebugCommandAction`.
pub fn parse_debug_command(line: &str) -> DebugCommandAction {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return DebugCommandAction::Reply(String::new());
    }

    let parts: Vec<&str> = trimmed.split_whitespace().collect();
    let Some(first) = parts.first() else {
        return DebugCommandAction::Reply(String::new());
    };

    match first.to_ascii_lowercase().as_str() {
        "help" => DebugCommandAction::Reply(HELP_TEXT.to_string()),
        "observe" => DebugCommandAction::Enqueue {
            message: RuntimeMessage::Control(RuntimeControl::ToggleObserve),
            reply: "-> ToggleObserve queued".to_string(),
        },
        "reload_data" => DebugCommandAction::Enqueue {
            message: RuntimeMessage::Control(RuntimeControl::ReloadData),
            reply: "-> ReloadData queued".to_string(),
        },
        "dump_checksum" => DebugCommandAction::Enqueue {
            message: RuntimeMessage::Control(RuntimeControl::DumpChecksum),
            reply: "-> DumpChecksum queued".to_string(),
        },
        "pause" => DebugCommandAction::Enqueue {
            message: RuntimeMessage::Control(RuntimeControl::TogglePause),
            reply: "-> TogglePause queued".to_string(),
        },
        "speed" => {
            let spd = parts
                .get(1)
                .and_then(|s| s.parse::<u8>().ok())
                .unwrap_or(1)
                .min(5);
            DebugCommandAction::Enqueue {
                message: RuntimeMessage::Control(RuntimeControl::SetSpeed { speed: spd }),
                reply: format!("-> SetSpeed({spd}) queued"),
            }
        }
        "ping" => {
            let nonce = parts
                .get(1)
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(1);
            DebugCommandAction::Enqueue {
                message: RuntimeMessage::Control(RuntimeControl::Ping { nonce }),
                reply: format!("-> Ping({nonce}) queued"),
            }
        }
        "give_resources" => {
            let money = parts
                .get(1)
                .and_then(|s| s.parse::<i64>().ok())
                .unwrap_or(500);
            let material = parts
                .get(2)
                .and_then(|s| s.parse::<i64>().ok())
                .unwrap_or(200);
            DebugCommandAction::Enqueue {
                message: RuntimeMessage::Sim(SimCommand::GiveResources { money, material }),
                reply: format!("-> GiveResources(money={money}, material={material})"),
            }
        }
        "fire_event" => {
            let event_id = parts.get(1).copied().unwrap_or("mx_demo_event").to_string();
            let reply = format!("-> FireEvent('{event_id}') queued");
            DebugCommandAction::Enqueue {
                message: RuntimeMessage::Sim(SimCommand::FireEvent { event_id }),
                reply,
            }
        }
        "pick" => {
            let raw_u = parts.get(1).copied().unwrap_or("0.5");
            let raw_v = parts.get(2).copied().unwrap_or("0.5");
            DebugCommandAction::PickUvBp {
                u_bp: parse_unit_decimal_to_bp(raw_u),
                v_bp: parse_unit_decimal_to_bp(raw_v),
                raw_u: raw_u.to_string(),
                raw_v: raw_v.to_string(),
            }
        }
        other => DebugCommandAction::Reply(format!("Unknown command: '{other}'. Type 'help'.")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_decimal_parser_handles_valid_and_out_of_range_inputs() {
        assert_eq!(parse_unit_decimal_to_bp("0"), Some(0));
        assert_eq!(parse_unit_decimal_to_bp("0.0"), Some(0));
        assert_eq!(parse_unit_decimal_to_bp("0.5"), Some(5_000));
        assert_eq!(parse_unit_decimal_to_bp("0.99"), Some(9_900));
        assert_eq!(parse_unit_decimal_to_bp("1"), Some(10_000));
        assert_eq!(parse_unit_decimal_to_bp("1.0000"), Some(10_000));
        assert_eq!(parse_unit_decimal_to_bp("-0.2"), None);
        assert_eq!(parse_unit_decimal_to_bp("1.01"), None);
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
            parse_debug_command("speed 99"),
            DebugCommandAction::Enqueue {
                message: RuntimeMessage::Control(RuntimeControl::SetSpeed { speed: 5 }),
                reply: "-> SetSpeed(5) queued".to_string(),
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
            parse_debug_command("give_resources 1000 350"),
            DebugCommandAction::Enqueue {
                message: RuntimeMessage::Sim(SimCommand::GiveResources {
                    money: 1000,
                    material: 350,
                }),
                reply: "-> GiveResources(money=1000, material=350)".to_string(),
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
            parse_debug_command("pick 0.5 0.99"),
            DebugCommandAction::PickUvBp {
                u_bp: Some(5_000),
                v_bp: Some(9_900),
                raw_u: "0.5".to_string(),
                raw_v: "0.99".to_string(),
            }
        );
        assert_eq!(
            parse_debug_command("bogus"),
            DebugCommandAction::Reply("Unknown command: 'bogus'. Type 'help'.".to_string())
        );
    }
}
