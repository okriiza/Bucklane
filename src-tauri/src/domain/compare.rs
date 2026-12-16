use serde::{Deserialize, Serialize};
use specta::Type;

use crate::domain::bucket::validate_bucket_name;
use crate::errors::{AppError, ErrorCode};

/// A bucket, or a folder in one, on a saved connection.
#[derive(Debug, Clone, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct StorageLocation {
    pub connection_id: String,
    pub bucket: String,
    /// Ends in `/`; empty for the whole bucket.
    pub prefix: String,
}

impl StorageLocation {
    pub fn validated(mut self) -> Result<Self, AppError> {
        self.bucket = validate_bucket_name(&self.bucket)?.to_owned();
        if (!self.prefix.is_empty() && !self.prefix.ends_with('/')) || self.prefix.starts_with('/')
        {
            return Err(AppError::new(
                ErrorCode::InvalidInput,
                "The folder is not valid.",
            ));
        }
        Ok(self)
    }

    /// One location contains the other, so a copy would feed on itself.
    pub fn overlaps(&self, other: &Self) -> bool {
        self.connection_id == other.connection_id
            && self.bucket == other.bucket
            && (self.prefix.starts_with(&other.prefix) || other.prefix.starts_with(&self.prefix))
    }
}

#[derive(Debug, Clone, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CompareInput {
    /// Chosen by the caller; names this run in progress events and cancel.
    pub comparison_id: String,
    pub source: StorageLocation,
    pub destination: StorageLocation,
    /// RFC 3339. Only source objects last modified at or after this moment.
    pub modified_from: Option<String>,
    /// RFC 3339. Only source objects last modified before this moment.
    pub modified_before: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Type)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DifferenceKind {
    /// Only the source has it.
    Missing,
    /// The contents differ and the source was modified last.
    SourceNewer,
    /// The contents differ and the destination was modified last (or the
    /// order is unknown), so copying may undo a newer change.
    DestinationNewer,
}

/// A source object the destination doesn't have in the same version.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Difference {
    pub kind: DifferenceKind,
    /// Full key at the source.
    pub key: String,
    /// Key relative to both compared folders.
    pub name: String,
    #[specta(type = f64)]
    pub size: i64,
    pub last_modified: Option<String>,
    #[specta(type = Option<f64>)]
    pub destination_size: Option<i64>,
    pub destination_last_modified: Option<String>,
    pub destination_etag: Option<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct DifferenceTotal {
    pub count: u32,
    #[specta(type = f64)]
    pub bytes: i64,
}

#[derive(Debug, Clone, Default, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CompareResult {
    /// Grouped by kind, then in key order. Cut off at
    /// [`MAX_DIFFERENCES`](crate::services::compare_service::MAX_DIFFERENCES);
    /// the totals below always cover everything.
    pub differences: Vec<Difference>,
    pub truncated: bool,
    pub missing: DifferenceTotal,
    pub source_newer: DifferenceTotal,
    pub destination_newer: DifferenceTotal,
    /// Source objects in the date range that the destination already has.
    pub identical: u32,
    /// Every object listed at the source, whatever its date.
    pub source_objects: u32,
}

/// A difference to copy, as reported by the comparison.
#[derive(Debug, Clone, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CompareCopyItem {
    pub key: String,
    #[specta(type = Option<f64>)]
    pub size: Option<i64>,
    /// The destination had another version, which the user agreed to replace.
    pub replace: bool,
    /// Version to replace; a different one by now is left alone.
    pub destination_etag: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct EnqueueCompareCopyInput {
    pub source: StorageLocation,
    pub destination: StorageLocation,
    pub items: Vec<CompareCopyItem>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn location(connection: &str, bucket: &str, prefix: &str) -> StorageLocation {
        StorageLocation {
            connection_id: connection.into(),
            bucket: bucket.into(),
            prefix: prefix.into(),
        }
    }

    #[test]
    fn validates_folders() {
        assert!(location("a", "photos", "").validated().is_ok());
        assert!(location("a", "photos", "2026/").validated().is_ok());
        assert!(location("a", "photos", "2026").validated().is_err());
        assert!(location("a", "photos", "/2026/").validated().is_err());
    }

    #[test]
    fn detects_locations_inside_each_other() {
        let root = location("a", "photos", "");
        assert!(root.overlaps(&root));
        assert!(root.overlaps(&location("a", "photos", "2026/")));
        assert!(location("a", "photos", "2026/").overlaps(&root));
        assert!(!location("a", "photos", "2025/").overlaps(&location("a", "photos", "2026/")));
        assert!(!root.overlaps(&location("a", "photos-new", "")));
        assert!(!root.overlaps(&location("b", "photos", "")));
    }
}
