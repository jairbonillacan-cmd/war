//! Pure-Rust Jomini-style F1 debug console parser (float-free, zero presentation dependencies).

use kuro_types::{LocationId, NationId, RuntimeControl, RuntimeMessage, SimCommand};

pub const HELP_TEXT: &str = "F1 Commands: help | observe | reload_data | dump_checksum | toggle_debug_ids | speed <0..5> | pause | ping [n] | give_resources <money> <mat> | fire_event <id> | war <a> <b> | fort <loc> <0..3> | pick <u> <v>";

/// Parsed result of a single debug console command line.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DebugCommandAction {
    Reply(String),
    Enqueue {
        message: RuntimeMessage,
        reply: String,
    },
    PickUvBp {
        u_bp: u32,
        v_bp: u32,
        raw_u: String,
        raw_v: String,
    },
    ToggleDebugIds,
}

/// Parses a strict unsigned decimal integer (non-empty ASCII digits only; rejects leading `+`).
fn parse_strict_u8(s: &str) -> Option<u8> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse::<u8>().ok()
}

/// Parses a strict unsigned 64-bit decimal integer (non-empty ASCII digits only; rejects leading `+`).
fn parse_strict_u64(s: &str) -> Option<u64> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse::<u64>().ok()
}

/// Parses a strict signed 64-bit integer (optional single leading `-` followed by ASCII digits).
fn parse_strict_i64(s: &str) -> Option<i64> {
    let digits = s.strip_prefix('-').unwrap_or(s);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse::<i64>().ok()
}

/// Parses a unit decimal string in `[0.0, 1.0]` directly into basis points (`0..=10_000`)
/// using pure integer arithmetic so `kuro-runtime` stays strictly float-free.
pub fn parse_unit_decimal_to_bp(input: &str) -> Option<u32> {
    let trimmed = input.trim();
    let unsigned = trimmed.strip_prefix('+').unwrap_or(trimmed);
    if unsigned.is_empty() {
        return None;
    }

    let mut split = unsigned.split('.');
    let int_str = split.next().unwrap_or("");
    let frac_str = split.next();
    if split.next().is_some() {
        return None;
    }

    let frac_digits = frac_str.unwrap_or("");
    if int_str.is_empty() && frac_digits.is_empty() {
        return None;
    }
    if !int_str.bytes().all(|b| b.is_ascii_digit())
        || !frac_digits.bytes().all(|b| b.is_ascii_digit())
    {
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
    if int_part == 1 && frac_digits.bytes().any(|b| b != b'0') {
        return None;
    }

    let mut frac_bp: u32 = 0;
    if let Some(frac) = frac_str {
        let mut scale: u32 = 1_000;
        let mut round_up = false;
        for (idx, b) in frac.bytes().enumerate() {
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

fn require_no_args(parts: &[&str], cmd: &str) -> Option<DebugCommandAction> {
    if parts.len() > 1 {
        Some(DebugCommandAction::Reply(format!(
            "Usage: {cmd} (takes no arguments)"
        )))
    } else {
        None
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
        "help" => {
            if let Some(err) = require_no_args(&parts, "help") {
                return err;
            }
            DebugCommandAction::Reply(HELP_TEXT.to_string())
        }
        "observe" => {
            if let Some(err) = require_no_args(&parts, "observe") {
                return err;
            }
            DebugCommandAction::Enqueue {
                message: RuntimeMessage::Control(RuntimeControl::ToggleObserve),
                reply: "-> ToggleObserve queued".to_string(),
            }
        }
        "reload_data" => {
            if let Some(err) = require_no_args(&parts, "reload_data") {
                return err;
            }
            DebugCommandAction::Enqueue {
                message: RuntimeMessage::Control(RuntimeControl::ReloadData),
                reply: "-> ReloadData queued".to_string(),
            }
        }
        "dump_checksum" => {
            if let Some(err) = require_no_args(&parts, "dump_checksum") {
                return err;
            }
            DebugCommandAction::Enqueue {
                message: RuntimeMessage::Control(RuntimeControl::DumpChecksum),
                reply: "-> DumpChecksum queued".to_string(),
            }
        }
        "toggle_debug_ids" => {
            if let Some(err) = require_no_args(&parts, "toggle_debug_ids") {
                return err;
            }
            DebugCommandAction::ToggleDebugIds
        }
        "pause" => {
            if let Some(err) = require_no_args(&parts, "pause") {
                return err;
            }
            DebugCommandAction::Enqueue {
                message: RuntimeMessage::Control(RuntimeControl::TogglePause),
                reply: "-> TogglePause queued".to_string(),
            }
        }
        "speed" => {
            if parts.len() != 2 {
                return DebugCommandAction::Reply("Usage: speed <0..5>".to_string());
            }
            let Some(raw_spd) = parse_strict_u8(parts[1]) else {
                return DebugCommandAction::Reply("Usage: speed <0..5>".to_string());
            };
            let spd = raw_spd.min(5);
            DebugCommandAction::Enqueue {
                message: RuntimeMessage::Control(RuntimeControl::SetSpeed { speed: spd }),
                reply: format!("-> SetSpeed({spd}) queued"),
            }
        }
        "ping" => {
            let nonce = match parts.as_slice() {
                [_] => 1,
                [_, arg] => {
                    let Some(parsed) = parse_strict_u64(arg) else {
                        return DebugCommandAction::Reply("Usage: ping [nonce]".to_string());
                    };
                    parsed
                }
                _ => return DebugCommandAction::Reply("Usage: ping [nonce]".to_string()),
            };
            DebugCommandAction::Enqueue {
                message: RuntimeMessage::Control(RuntimeControl::Ping { nonce }),
                reply: format!("-> Ping({nonce}) queued"),
            }
        }
        "give_resources" => {
            if parts.len() != 3 {
                return DebugCommandAction::Reply(
                    "Usage: give_resources <money> <material>".to_string(),
                );
            }
            let (Some(money), Some(material)) =
                (parse_strict_i64(parts[1]), parse_strict_i64(parts[2]))
            else {
                return DebugCommandAction::Reply(
                    "Usage: give_resources <money> <material>".to_string(),
                );
            };
            DebugCommandAction::Enqueue {
                message: RuntimeMessage::Sim(SimCommand::GiveResources { money, material }),
                reply: format!("-> GiveResources(money={money}, material={material})"),
            }
        }
        "fire_event" => {
            if parts.len() != 2 {
                return DebugCommandAction::Reply("Usage: fire_event <event_id>".to_string());
            }
            let event_id = parts[1].to_string();
            let reply = format!("-> FireEvent('{event_id}') queued");
            DebugCommandAction::Enqueue {
                message: RuntimeMessage::Sim(SimCommand::FireEvent { event_id }),
                reply,
            }
        }
        "war" => {
            if parts.len() != 3 {
                return DebugCommandAction::Reply("Usage: war <nation_a> <nation_b>".to_string());
            }
            let (Some(a), Some(b)) = (parse_strict_u8(parts[1]), parse_strict_u8(parts[2])) else {
                return DebugCommandAction::Reply("Usage: war <nation_a> <nation_b>".to_string());
            };
            DebugCommandAction::Enqueue {
                message: RuntimeMessage::Sim(SimCommand::DeclareWar {
                    attacker: NationId(u16::from(a)),
                    defender: NationId(u16::from(b)),
                }),
                reply: format!("-> DeclareWar({a} vs {b}) queued"),
            }
        }
        "fort" => {
            if parts.len() != 3 {
                return DebugCommandAction::Reply("Usage: fort <loc_id> <0..3>".to_string());
            }
            let (Some(loc), Some(lvl)) = (parse_strict_u64(parts[1]), parse_strict_u8(parts[2]))
            else {
                return DebugCommandAction::Reply("Usage: fort <loc_id> <0..3>".to_string());
            };
            DebugCommandAction::Enqueue {
                message: RuntimeMessage::Sim(SimCommand::SetFortLevel {
                    location: LocationId(loc as u32),
                    level: lvl.min(3),
                }),
                reply: format!("-> SetFortLevel(loc={loc}, lv={})", lvl.min(3)),
            }
        }
        "pick" => {
            if parts.len() != 3 {
                return DebugCommandAction::Reply("Usage: pick <u:0..1> <v:0..1>".to_string());
            }
            let raw_u = parts[1];
            let raw_v = parts[2];
            let (Some(u_bp), Some(v_bp)) = (
                parse_unit_decimal_to_bp(raw_u),
                parse_unit_decimal_to_bp(raw_v),
            ) else {
                return DebugCommandAction::Reply("Usage: pick <u:0..1> <v:0..1>".to_string());
            };
            DebugCommandAction::PickUvBp {
                u_bp,
                v_bp,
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
}
