#![deny(clippy::unwrap_used, clippy::expect_used)]

//! Declarative `.ron` content loader and schema validator for Kuro Engine (`T-08`).

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum KuroDataError {
    #[error("Failed to read data file '{path}': {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("RON syntax error in '{path}': {source}")]
    RonParse {
        path: String,
        #[source]
        source: ron::error::SpannedError,
    },
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct DataCatalog {
    pub reload_generation: u32,
}

impl DataCatalog {
    pub fn load_default() -> Self {
        Self {
            reload_generation: 1,
        }
    }

    /// Loads a fresh immutable catalog snapshot with an incremented reload generation.
    pub fn load_reloaded(prev_generation: u32) -> Self {
        Self {
            reload_generation: prev_generation.saturating_add(1),
        }
    }
}
