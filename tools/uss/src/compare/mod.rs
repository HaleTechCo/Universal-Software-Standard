//! Comparing two audits.
//!
//! The comparison works from two [`AuditData`] values: the snapshots that an
//! audit writes next to its report.

mod data;
mod diff;
mod graph;
mod render;

pub use data::{
    AuditData, CatalogData, DATA_FORMAT, PlannedData, RecordData, RuleData, ScoreData, StatusData,
    SuppressionData, data_schema, parse_data, snapshot, to_json,
};
pub use diff::{Added, COMPARISON_FORMAT, Cause, Comparison, Dropped, Moved, Side, compare};
pub use render::{Previous, section};
pub(crate) use render::{names_withheld, suppressions_left_out};
