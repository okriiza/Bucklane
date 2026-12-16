use std::collections::HashMap;
use std::sync::Mutex;

use chrono::{DateTime, Utc};
use tokio_util::sync::CancellationToken;

use crate::domain::compare::{
    CompareInput, CompareResult, Difference, DifferenceKind, DifferenceTotal,
};
use crate::domain::object::StorageObject;
use crate::errors::{AppError, ErrorCode};
use crate::providers::s3_provider::S3StorageProvider;
use crate::providers::storage_provider::{ListQuery, StorageProvider};
use crate::services::connection_service::ConnectionService;

/// Differences returned at once, which is also the most that can be queued at
/// once. The most useful ones come first, so copying them and comparing again
/// works through any backlog.
pub const MAX_DIFFERENCES: usize = 10_000;
/// Source objects in the date range held in memory while the destination is
/// listed. Objects outside the range cost nothing.
const MAX_CANDIDATES: usize = 500_000;

/// Cancel tokens of running comparisons.
#[derive(Default)]
pub struct ComparisonRegistry {
    running: Mutex<HashMap<String, CancellationToken>>,
}

impl ComparisonRegistry {
    fn start(&self, id: &str) -> CancellationToken {
        let token = CancellationToken::new();
        self.running
            .lock()
            .expect("comparison registry poisoned")
            .insert(id.to_owned(), token.clone());
        token
    }

    fn finish(&self, id: &str) {
        self.running
            .lock()
            .expect("comparison registry poisoned")
            .remove(id);
    }

    pub fn cancel(&self, id: &str) {
        if let Some(token) = self
            .running
            .lock()
            .expect("comparison registry poisoned")
            .get(id)
        {
            token.cancel();
        }
    }
}

/// Finds what a source has that a destination doesn't, for catching up after
/// a migration (TSD §6.3.4). Only lists; nothing is changed.
pub struct CompareService<'a> {
    connections: ConnectionService<'a>,
    registry: &'a ComparisonRegistry,
}

impl<'a> CompareService<'a> {
    pub fn new(connections: ConnectionService<'a>, registry: &'a ComparisonRegistry) -> Self {
        Self {
            connections,
            registry,
        }
    }

    /// `on_progress(source, destination)` gets the objects listed so far.
    pub async fn compare(
        &self,
        input: CompareInput,
        on_progress: impl Fn(u32, u32),
    ) -> Result<CompareResult, AppError> {
        let id = input.comparison_id.clone();
        let token = self.registry.start(&id);
        let result = tokio::select! {
            result = self.run(input, on_progress) => result,
            () = token.cancelled() => Err(AppError::new(
                ErrorCode::TransferCanceled,
                "The comparison was stopped.",
            )),
        };
        self.registry.finish(&id);
        result
    }

    async fn run(
        &self,
        input: CompareInput,
        on_progress: impl Fn(u32, u32),
    ) -> Result<CompareResult, AppError> {
        let range = DateRange::parse(
            input.modified_from.as_deref(),
            input.modified_before.as_deref(),
        )?;
        let source = input.source.validated()?;
        let destination = input.destination.validated()?;
        if source.overlaps(&destination) {
            return Err(invalid(
                "The source and destination are the same place, or one is inside the other. Choose another bucket or folder.",
            ));
        }
        let source_provider = S3StorageProvider::new(
            self.connections
                .client_for_bucket(&source.connection_id, &source.bucket)
                .await?,
        );
        let destination_provider = S3StorageProvider::new(
            self.connections
                .client_for_bucket(&destination.connection_id, &destination.bucket)
                .await?,
        );

        // Listings can't be filtered by date, so the whole source is listed
        // but only objects in the range are kept.
        let mut comparison = Comparison::default();
        let mut listed = 0u32;
        let mut token = None;
        loop {
            let page = list_page(
                &source_provider,
                &source.bucket,
                &source.prefix,
                token.as_deref(),
            )
            .await
            .map_err(|err| at("source", err))?;
            listed = listed.saturating_add(u32::try_from(page.objects.len()).unwrap_or(u32::MAX));
            for object in page.objects {
                if range.contains(object.last_modified.as_deref()) {
                    comparison.add_source(&source.prefix, object);
                }
            }
            if comparison.candidates.len() > MAX_CANDIDATES {
                return Err(AppError::new(
                    ErrorCode::OperationUnsupported,
                    format!(
                        "More than {MAX_CANDIDATES} objects match. Choose a shorter date range or a folder."
                    ),
                ));
            }
            on_progress(listed, 0);
            if !page.is_truncated {
                break;
            }
            token = page.next_continuation_token;
        }

        let mut seen = 0u32;
        let mut token = None;
        while !comparison.candidates.is_empty() {
            let page = list_page(
                &destination_provider,
                &destination.bucket,
                &destination.prefix,
                token.as_deref(),
            )
            .await
            .map_err(|err| at("destination", err))?;
            seen = seen.saturating_add(u32::try_from(page.objects.len()).unwrap_or(u32::MAX));
            for object in page.objects {
                comparison.match_destination(&destination.prefix, object);
            }
            on_progress(listed, seen);
            if !page.is_truncated {
                break;
            }
            token = page.next_continuation_token;
        }

        let result = comparison.finish(listed);
        tracing::info!(
            source_objects = result.source_objects,
            missing = result.missing.count,
            source_newer = result.source_newer.count,
            destination_newer = result.destination_newer.count,
            identical = result.identical,
            "locations compared"
        );
        Ok(result)
    }
}

async fn list_page(
    provider: &S3StorageProvider,
    bucket: &str,
    prefix: &str,
    continuation_token: Option<&str>,
) -> Result<crate::domain::object::ListObjectsResponse, AppError> {
    provider
        .list_objects(ListQuery {
            bucket,
            prefix,
            delimiter: None,
            continuation_token,
            page_size: Some(1000),
        })
        .await
}

/// Source objects still waiting for their counterpart, by relative key.
#[derive(Default)]
struct Comparison {
    candidates: HashMap<String, StorageObject>,
    differences: Vec<Difference>,
    identical: u32,
}

impl Comparison {
    fn add_source(&mut self, prefix: &str, object: StorageObject) {
        let name = object.key.strip_prefix(prefix).unwrap_or(&object.key);
        self.candidates.insert(name.to_owned(), object);
    }

    fn match_destination(&mut self, prefix: &str, existing: StorageObject) {
        let name = existing.key.strip_prefix(prefix).unwrap_or(&existing.key);
        let Some((name, source)) = self.candidates.remove_entry(name) else {
            return;
        };
        match classify(&source, &existing) {
            None => self.identical += 1,
            Some(kind) => self
                .differences
                .push(difference(kind, name, source, Some(existing))),
        }
    }

    /// Whatever is left was not found at the destination.
    fn finish(mut self, source_objects: u32) -> CompareResult {
        let missing = self
            .candidates
            .into_iter()
            .map(|(name, source)| difference(DifferenceKind::Missing, name, source, None));
        self.differences.extend(missing);
        self.differences
            .sort_unstable_by(|a, b| a.kind.cmp(&b.kind).then_with(|| a.key.cmp(&b.key)));

        let mut result = CompareResult {
            identical: self.identical,
            source_objects,
            ..CompareResult::default()
        };
        for d in &self.differences {
            let total: &mut DifferenceTotal = match d.kind {
                DifferenceKind::Missing => &mut result.missing,
                DifferenceKind::SourceNewer => &mut result.source_newer,
                DifferenceKind::DestinationNewer => &mut result.destination_newer,
            };
            total.count += 1;
            total.bytes += d.size;
        }
        result.truncated = self.differences.len() > MAX_DIFFERENCES;
        self.differences.truncate(MAX_DIFFERENCES);
        result.differences = self.differences;
        result
    }
}

fn difference(
    kind: DifferenceKind,
    name: String,
    source: StorageObject,
    existing: Option<StorageObject>,
) -> Difference {
    let existing = existing.as_ref();
    Difference {
        kind,
        name,
        key: source.key,
        size: source.size.unwrap_or(0),
        last_modified: source.last_modified,
        destination_size: existing.and_then(|e| e.size),
        destination_last_modified: existing.and_then(|e| e.last_modified.clone()),
        destination_etag: existing.and_then(|e| e.etag.clone()),
    }
}

/// `None` when both are the same version, as far as a listing can tell.
///
/// A multipart ETag depends on the part size, so it differs between faithful
/// copies. Then equal sizes count as the same unless the source was modified
/// after the destination was written.
fn classify(source: &StorageObject, existing: &StorageObject) -> Option<DifferenceKind> {
    let source_is_newer = matches!(
        (
            parse_date(source.last_modified.as_deref()),
            parse_date(existing.last_modified.as_deref()),
        ),
        (Some(a), Some(b)) if a > b
    );
    let differs = if source.size != existing.size {
        true
    } else {
        let (a, b) = (
            source.etag.as_deref().map(bare_etag),
            existing.etag.as_deref().map(bare_etag),
        );
        match (a, b) {
            (Some(a), Some(b)) if a == b => false,
            (Some(a), Some(b)) if is_md5(a) && is_md5(b) => true,
            _ => source_is_newer,
        }
    };
    differs.then_some(if source_is_newer {
        DifferenceKind::SourceNewer
    } else {
        DifferenceKind::DestinationNewer
    })
}

fn bare_etag(etag: &str) -> &str {
    etag.trim_start_matches("W/").trim_matches('"')
}

fn is_md5(etag: &str) -> bool {
    etag.len() == 32 && etag.bytes().all(|b| b.is_ascii_hexdigit())
}

fn parse_date(value: Option<&str>) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value?)
        .ok()
        .map(|d| d.with_timezone(&Utc))
}

#[derive(Debug, Default)]
struct DateRange {
    from: Option<DateTime<Utc>>,
    before: Option<DateTime<Utc>>,
}

impl DateRange {
    fn parse(from: Option<&str>, before: Option<&str>) -> Result<Self, AppError> {
        let bound = |value: Option<&str>| match value {
            None => Ok(None),
            Some(_) => parse_date(value)
                .map(Some)
                .ok_or_else(|| invalid("The date range is not valid.")),
        };
        let range = Self {
            from: bound(from)?,
            before: bound(before)?,
        };
        if let (Some(from), Some(before)) = (range.from, range.before)
            && from >= before
        {
            return Err(invalid("The end date is before the start date."));
        }
        Ok(range)
    }

    /// An object without a usable date is included: better to compare it than
    /// to leave it out silently.
    fn contains(&self, last_modified: Option<&str>) -> bool {
        let Some(date) = parse_date(last_modified) else {
            return true;
        };
        self.from.is_none_or(|from| date >= from) && self.before.is_none_or(|before| date < before)
    }
}

/// Says which side failed; the two often have different credentials.
fn at(side: &str, mut err: AppError) -> AppError {
    err.message = format!("Listing the {side} failed: {}", err.message);
    err
}

fn invalid(message: impl Into<String>) -> AppError {
    AppError::new(ErrorCode::InvalidInput, message)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MD5_A: &str = "\"0cc175b9c0f1b6a831c399e269772661\"";
    const MD5_B: &str = "\"92eb5ffee6ae2fec3ad71c777531578f\"";

    fn object(key: &str, size: i64, date: &str, etag: &str) -> StorageObject {
        StorageObject {
            key: key.into(),
            name: key.into(),
            size: Some(size),
            last_modified: Some(date.into()),
            etag: Some(etag.into()),
            storage_class: None,
            is_prefix: false,
        }
    }

    fn kind(source: (i64, &str, &str), existing: (i64, &str, &str)) -> Option<DifferenceKind> {
        classify(
            &object("a", source.0, source.1, source.2),
            &object("a", existing.0, existing.1, existing.2),
        )
    }

    const DAY_12: &str = "2026-12-12T08:00:00Z";
    const DAY_14: &str = "2026-12-14T08:00:00Z";

    #[test]
    fn equal_contents_are_identical_whatever_the_dates() {
        assert_eq!(kind((5, DAY_12, MD5_A), (5, DAY_14, MD5_A)), None);
        assert_eq!(kind((5, DAY_14, MD5_A), (5, DAY_12, MD5_A)), None);
        let unquoted = MD5_A.trim_matches('"');
        assert_eq!(kind((5, DAY_14, MD5_A), (5, DAY_12, unquoted)), None);
    }

    #[test]
    fn changed_contents_are_split_by_who_changed_last() {
        use DifferenceKind::*;
        let newer = kind((6, DAY_14, MD5_A), (5, DAY_12, MD5_B));
        assert_eq!(newer, Some(SourceNewer));
        let same_size = kind((5, DAY_14, MD5_A), (5, DAY_12, MD5_B));
        assert_eq!(same_size, Some(SourceNewer));
        // Written at the destination after the switch: must not look safe.
        let older = kind((6, DAY_12, MD5_A), (5, DAY_14, MD5_B));
        assert_eq!(older, Some(DestinationNewer));
        let tie = kind((6, DAY_14, MD5_A), (5, DAY_14, MD5_B));
        assert_eq!(tie, Some(DestinationNewer));
    }

    #[test]
    fn multipart_etags_fall_back_to_size_and_date() {
        let (parts_a, parts_b) = ("\"0cc175b9c0f1b6a831c399e269772661-3\"", "\"aa-9\"");
        assert_eq!(kind((5, DAY_12, parts_a), (5, DAY_14, parts_b)), None);
        assert_eq!(kind((5, DAY_12, parts_a), (5, DAY_14, MD5_B)), None);
        assert_eq!(
            kind((5, DAY_14, parts_a), (5, DAY_12, parts_b)),
            Some(DifferenceKind::SourceNewer)
        );
    }

    #[test]
    fn date_range_includes_its_start_and_excludes_its_end() {
        let range = DateRange::parse(
            // Midnight in Jakarta.
            Some("2026-12-13T00:00:00+07:00"),
            Some("2026-12-15T00:00:00+07:00"),
        )
        .unwrap();
        assert!(!range.contains(Some("2026-12-12T16:59:59Z")));
        assert!(range.contains(Some("2026-12-12T17:00:00Z")));
        assert!(range.contains(Some("2026-12-14T16:59:59.999Z")));
        assert!(!range.contains(Some("2026-12-14T17:00:00Z")));
        assert!(range.contains(None), "never left out silently");
        assert!(DateRange::default().contains(Some(DAY_12)));
    }

    #[test]
    fn rejects_bad_date_ranges() {
        assert!(DateRange::parse(Some("13-12-2026"), None).is_err());
        assert!(DateRange::parse(Some(DAY_14), Some(DAY_12)).is_err());
    }

    #[test]
    fn matches_by_relative_key_and_puts_missing_first() {
        let mut c = Comparison::default();
        for (key, date) in [
            ("app/new.txt", DAY_14),
            ("app/changed.txt", DAY_14),
            ("app/rewritten.txt", DAY_12),
            ("app/same.txt", DAY_12),
        ] {
            c.add_source("app/", object(key, 10, date, MD5_A));
        }
        c.match_destination("v2/app/", object("v2/app/changed.txt", 3, DAY_12, MD5_B));
        c.match_destination("v2/app/", object("v2/app/rewritten.txt", 4, DAY_14, MD5_B));
        c.match_destination("v2/app/", object("v2/app/same.txt", 10, DAY_14, MD5_A));
        c.match_destination("v2/app/", object("v2/app/only-here.txt", 1, DAY_14, MD5_A));

        let result = c.finish(9);
        let found: Vec<_> = result
            .differences
            .iter()
            .map(|d| (d.kind, d.key.as_str(), d.name.as_str(), d.destination_size))
            .collect();
        assert_eq!(
            found,
            [
                (DifferenceKind::Missing, "app/new.txt", "new.txt", None),
                (
                    DifferenceKind::SourceNewer,
                    "app/changed.txt",
                    "changed.txt",
                    Some(3)
                ),
                (
                    DifferenceKind::DestinationNewer,
                    "app/rewritten.txt",
                    "rewritten.txt",
                    Some(4)
                ),
            ]
        );
        assert_eq!(
            result.missing,
            DifferenceTotal {
                count: 1,
                bytes: 10
            }
        );
        assert_eq!((result.identical, result.source_objects), (1, 9));
        assert!(!result.truncated);
    }

    #[test]
    fn long_results_are_cut_but_fully_counted() {
        let mut c = Comparison::default();
        for n in 0..MAX_DIFFERENCES + 5 {
            c.add_source("", object(&format!("{n:06}"), 2, DAY_14, MD5_A));
        }
        let result = c.finish(0);
        assert!(result.truncated);
        assert_eq!(result.differences.len(), MAX_DIFFERENCES);
        assert_eq!(result.missing.count as usize, MAX_DIFFERENCES + 5);
    }
}

/// Runs against a real S3-compatible server when `BUCKLANE_S3_TEST_ENDPOINT`
/// is set; skipped otherwise.
#[cfg(test)]
mod s3_integration_tests {
    use aws_sdk_s3::primitives::ByteStream;

    use super::*;
    use crate::database::test_pool;
    use crate::domain::compare::StorageLocation;
    use crate::domain::connection::{ConnectionConfigInput, ProviderType};
    use crate::providers::s3_client_factory::ClientCache;
    use crate::security::SecretString;
    use crate::security::credential_store::memory::MemoryCredentialStore;

    #[tokio::test]
    async fn finds_what_the_destination_is_missing_since_a_date() {
        let Ok(endpoint) = std::env::var("BUCKLANE_S3_TEST_ENDPOINT") else {
            eprintln!("skipped: BUCKLANE_S3_TEST_ENDPOINT not set");
            return;
        };
        let pool = test_pool().await;
        let store = MemoryCredentialStore::default();
        let clients = ClientCache::default();
        let connections = || ConnectionService::new(&pool, &store, &clients);
        let mut ids = Vec::new();
        for name in ["Old storage", "New storage"] {
            let created = connections()
                .create(ConnectionConfigInput {
                    name: name.into(),
                    provider: ProviderType::Minio,
                    endpoint: Some(endpoint.clone()),
                    region: "us-east-1".into(),
                    access_key_id: "bucklane-test".into(),
                    secret_access_key: Some(SecretString::new("bucklane-test-secret")),
                    force_path_style: true,
                    allow_insecure_http: true,
                })
                .await
                .unwrap();
            ids.push(created.id);
        }
        let client = connections().client(&ids[0]).await.unwrap();
        let old = format!("bucklane-old-{}", uuid::Uuid::now_v7().simple());
        let new = format!("bucklane-new-{}", uuid::Uuid::now_v7().simple());
        for bucket in [&old, &new] {
            client.create_bucket().bucket(bucket).send().await.unwrap();
        }
        let put = async |bucket: &str, key: &str, body: &'static [u8]| {
            client
                .put_object()
                .bucket(bucket)
                .key(key)
                .body(ByteStream::from_static(body))
                .send()
                .await
                .unwrap();
        };
        put(&old, "before.txt", b"migrated long ago").await;
        tokio::time::sleep(std::time::Duration::from_millis(1100)).await;
        // The server's own clock, as LastModified is compared against it.
        put(&old, "switch", b"").await;
        let switch = S3StorageProvider::new(client.clone())
            .head_object(&old, "switch")
            .await
            .unwrap()
            .last_modified;
        // More than one page, so pagination is exercised on both sides.
        for n in 0..1005 {
            put(&old, &format!("bulk/{n:04}.txt"), b"x").await;
            put(&new, &format!("bulk/{n:04}.txt"), b"x").await;
        }
        put(&old, "uploads/new file.txt", b"only in the old bucket").await;

        let registry = ComparisonRegistry::default();
        let service = CompareService::new(connections(), &registry);
        let location = |id: &str, bucket: &str| StorageLocation {
            connection_id: id.into(),
            bucket: bucket.into(),
            prefix: String::new(),
        };
        let input = CompareInput {
            comparison_id: "c1".into(),
            source: location(&ids[0], &old),
            destination: location(&ids[1], &new),
            modified_from: switch,
            modified_before: None,
        };
        let progress = Mutex::new((0, 0));
        let result = service
            .compare(input.clone(), |source, destination| {
                *progress.lock().unwrap() = (source, destination);
            })
            .await
            .unwrap();

        let keys: Vec<_> = result.differences.iter().map(|d| d.key.as_str()).collect();
        assert_eq!(
            keys,
            ["switch", "uploads/new file.txt"],
            "before.txt is also missing, but older than the switch"
        );
        assert_eq!(result.identical, 1005);
        assert_eq!(result.source_objects, 1008);
        assert_eq!(*progress.lock().unwrap(), (1008, 1005));

        let everything = CompareInput {
            modified_from: None,
            ..input.clone()
        };
        let result = service.compare(everything, |_, _| {}).await.unwrap();
        assert_eq!(result.missing.count, 3);

        let stopped = service
            .compare(input, |_, _| registry.cancel("c1"))
            .await
            .unwrap_err();
        assert_eq!(stopped.code, ErrorCode::TransferCanceled);
    }
}
