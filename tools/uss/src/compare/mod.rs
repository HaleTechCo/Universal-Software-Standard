//! Comparing two audits.
//!
//! The comparison works from two [`AuditData`] values: the snapshots that an
//! audit writes next to its report.

mod data;

pub use data::{
    AuditData, CatalogData, DATA_FORMAT, PlannedData, RecordData, RuleData, ScoreData, StatusData,
    SuppressionData, data_schema, parse_data, snapshot, to_json,
};
