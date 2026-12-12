#![deny(clippy::unwrap_used, clippy::expect_used)]

//! Cargador de datos declarativos `.ron` de Kuro Engine (Fase 1: `T-08`).

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum KuroDataError {
    #[error("No se pudo leer el archivo de datos '{path}': {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("Error de sintaxis RON en '{path}': {source}")]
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

    pub fn reload(&mut self) -> u32 {
        self.reload_generation = self.reload_generation.saturating_add(1);
        self.reload_generation
    }
}
