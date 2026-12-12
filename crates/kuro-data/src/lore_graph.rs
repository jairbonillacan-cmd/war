//! Deterministic loader for `data/lore/graph/edges_mexico.ron` and
//! `data/lore/graph/ai_strategic_context.ron` (`T-19` & `T-21`, ADR-007/008).

use crate::KuroDataError;
use serde::{Deserialize, Serialize};

/// Geopolitical edge category from `data/lore/graph/edges_*.ron`.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum LoreEdgeKind {
    Rivalry,
    InfrastructureLink,
    TradeDependency,
    EnergyDependency,
    MigrationCorridor,
    DiplomaticAlignment,
    ArmsSupply,
    SupplyChainDependency,
    FinancialExposure,
    ChokepointControl,
    ChokepointExposure,
    Membership,
    ProxySupport,
    #[serde(other)]
    Other,
}

impl LoreEdgeKind {
    /// Converts a geopolitical graph edge into an initial bilateral relation delta (`-40..=+40`).
    pub fn initial_relation_delta(self, weight_bp: u16) -> i16 {
        let w = i32::from(weight_bp.min(10_000));
        let delta = match self {
            Self::Rivalry | Self::ProxySupport => -(w / 200),
            Self::DiplomaticAlignment | Self::ArmsSupply => w / 250,
            Self::InfrastructureLink
            | Self::TradeDependency
            | Self::EnergyDependency
            | Self::SupplyChainDependency
            | Self::MigrationCorridor
            | Self::Membership => w / 350,
            Self::FinancialExposure
            | Self::ChokepointControl
            | Self::ChokepointExposure
            | Self::Other => 0,
        };
        delta.clamp(-40, 40) as i16
    }
}

/// Canonical geopolitical edge parsed from `data/lore/graph/edges_mexico.ron`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct GraphEdge {
    pub id: String,
    pub source: String,
    pub target: String,
    pub kind: LoreEdgeKind,
    pub weight_bp: u16,
}

#[derive(Deserialize)]
struct EdgeShardFile {
    edges: Vec<GraphEdge>,
}

/// Off-Map External Market parameters parsed from `data/lore/graph/ai_strategic_context.ron` (`ADR-007`).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ExternalMarketConfig {
    pub market_id: String,
    pub base_liquidity_bp: u16,
    pub arms_price_spread_bp: u16,
    pub material_price_spread_bp: u16,
}

impl Default for ExternalMarketConfig {
    fn default() -> Self {
        Self {
            market_id: "v01_external_market".to_string(),
            base_liquidity_bp: 8_500,
            arms_price_spread_bp: 1_200,
            material_price_spread_bp: 900,
        }
    }
}

#[derive(Deserialize)]
struct StrategicContextSubset {
    v01_external_market: ExternalMarketConfig,
}

/// Parses `data/lore/graph/edges_mexico.ron` into deterministic `GraphEdge` entries.
pub fn parse_mexico_graph_edges_str(
    path: &str,
    src: &str,
) -> Result<Vec<GraphEdge>, KuroDataError> {
    let parsed: EdgeShardFile = ron::from_str(src).map_err(|e| KuroDataError::RonParse {
        path: path.to_string(),
        line: e.span.start.line,
        col: e.span.start.col,
        message: e.code.to_string(),
    })?;
    Ok(parsed.edges)
}

/// Parses `v01_external_market` pricing spreads from `data/lore/graph/ai_strategic_context.ron`.
pub fn parse_external_market_str(
    path: &str,
    src: &str,
) -> Result<ExternalMarketConfig, KuroDataError> {
    let parsed: StrategicContextSubset =
        ron::from_str(src).map_err(|e| KuroDataError::RonParse {
            path: path.to_string(),
            line: e.span.start.line,
            col: e.span.start.col,
            message: e.code.to_string(),
        })?;
    Ok(parsed.v01_external_market)
}
