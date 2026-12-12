#![deny(clippy::unwrap_used, clippy::expect_used, clippy::float_arithmetic)]

//! Atomic versioned binary `.kurosave` persistence (`postcard + zstd`, ADR-010 — Phase 4: `T-22`).

pub const SAVE_FORMAT_MAGIC: &[u8; 4] = b"KURO";
pub const SAVE_FORMAT_VERSION: u32 = 1;
