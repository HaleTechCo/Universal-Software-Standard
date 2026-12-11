//! Comparing two audits.
//!
//! The comparison works from two [`AuditData`] values: the snapshots that an
//! audit writes next to its report.

mod data;

pub use data::{
    AuditData, CatalogData, DATA_FORMAT, DATA_SCHEMA, PlannedData, RecordData, RuleData, ScoreData,
    StatusData, SuppressionData, parse_data, snapshot, to_json,
};
