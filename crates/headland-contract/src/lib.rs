//! Headland contract v1 types (ARCH-D1, migration M1b).
//!
//! The modules under [`generated`] are produced from `contracts/v1/*.schema.json` by
//! `scripts/gen-contracts.sh` (cargo-typify 0.8.0) and must not be edited; CI regenerates them and fails on
//! any difference. Deserialising enforces the schema's patterns and enums, so a value that parses is valid
//! by the contract's structural rules.
//!
//! Consumers depend on this crate by git tag (`contract-v<VERSION>`), never a branch.

/// The contract package version (`contracts/VERSION`); equals this crate's version and the Python package's.
pub const CONTRACT_VERSION: &str = env!("CARGO_PKG_VERSION");

/// The Parquet key-value metadata key that carries `<dataset>@<semver>` in every part (ARCH-D2, M1c).
pub const PARQUET_CONTRACT_KEY: &str = "headland.contract";

#[allow(clippy::all, clippy::pedantic, missing_docs, dead_code, unused_imports)]
pub mod generated {
    pub mod dataset_schema;
    pub mod lake_manifest;
    pub mod manifest;
}

pub use generated::dataset_schema::DatasetSchema;
pub use generated::lake_manifest::HeadlandLakeManifestV1ContractV1 as LakeManifest;
pub use generated::manifest::{LicenceRecord, ManifestV2, Status};

/// The schemas these types were generated from (for consumers that validate documents themselves).
pub mod schemas {
    pub const MANIFEST: &str = include_str!("../../../contracts/v1/manifest.schema.json");
    pub const STATUS: &str = include_str!("../../../contracts/v1/status.schema.json");
    pub const LAKE_MANIFEST: &str = include_str!("../../../contracts/v1/lake-manifest.schema.json");
    pub const DATASET_SCHEMA: &str =
        include_str!("../../../contracts/v1/dataset-schema.schema.json");
}

/// Headland's platform registers (`catalogue/`, migration M2b): the authority for what may be published in a
/// Headland edition. A publisher writes these to files and passes them to `headland publish`
/// (`--licence-register`, `--gdpr-register`) instead of its own registers. Same bytes as the repo's files at
/// the pinned `contract-v*` tag.
pub mod registers {
    /// `catalogue/licences.yaml`: licence records, each accepted for the platform.
    pub const LICENCES: &str = include_str!("../../../catalogue/licences.yaml");
    /// `catalogue/gdpr.yaml`: the GDPR entry for every source in [`LICENCES`].
    pub const GDPR: &str = include_str!("../../../catalogue/gdpr.yaml");
}

/// The content_hash rule (contracts/v1/vectors/content-hash.json): SHA-256 of the UTF-8 bytes of the
/// compact JSON of the `[name, sha256]` pairs sorted by name then hash, non-ASCII written raw.
pub fn content_hash<I, A, B>(pairs: I) -> String
where
    I: IntoIterator<Item = (A, B)>,
    A: Into<String>,
    B: Into<String>,
{
    use sha2::{Digest, Sha256};
    let mut v: Vec<(String, String)> = pairs
        .into_iter()
        .map(|(a, b)| (a.into(), b.into()))
        .collect();
    v.sort();
    let json = serde_json::to_string(&v).expect("string pairs always serialise");
    Sha256::digest(json.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Why a document is not a valid contract document.
#[derive(Debug)]
pub struct ContractError(pub String);

impl std::fmt::Display for ContractError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ContractError {}

fn de<T: serde::de::DeserializeOwned>(what: &str, bytes: &[u8]) -> Result<T, ContractError> {
    serde_json::from_slice(bytes).map_err(|e| ContractError(format!("{what}: {e}")))
}

fn not_dot(what: &str, id: &str) -> Result<(), ContractError> {
    if id == "." || id == ".." {
        return Err(ContractError(format!("{what} {id:?} is not a valid id")));
    }
    Ok(())
}

// The parse_* functions are the consumer entry points. They deserialise with the generated types and then
// apply the contract rules the generator does not enforce (`const`, `minItems`, `not`), so a document that
// parses here is valid by contracts/v1, plus one semantic rule: a manifest's content_hash matches its files.

/// Parse a manifest v2 (`manifest.json`). Refuses unknown `manifest_version`, `.`/`..` ids, no files, and a
/// `content_hash` that does not match the listed files.
pub fn parse_manifest(bytes: &[u8]) -> Result<ManifestV2, ContractError> {
    let m: ManifestV2 = de("manifest v2", bytes)?;
    if m.manifest_version != serde_json::json!(2) {
        return Err(ContractError(format!(
            "manifest_version {} is not 2: refuse unknown versions",
            m.manifest_version
        )));
    }
    not_dot("dataset", &m.dataset)?;
    not_dot("edition", &m.edition)?;
    if m.files.is_empty() {
        return Err(ContractError("manifest lists no files".into()));
    }
    let want = content_hash(m.files.iter().map(|f| {
        (
            format!("{}/{}", *f.table, *f.partition),
            f.sha256.to_string(),
        )
    }));
    if *m.content_hash != want {
        return Err(ContractError(format!(
            "content_hash {} does not match the files ({want})",
            *m.content_hash
        )));
    }
    Ok(m)
}

/// Parse a `status.json`.
pub fn parse_status(bytes: &[u8]) -> Result<Status, ContractError> {
    let s: Status = de("status", bytes)?;
    not_dot("dataset", &s.dataset)?;
    not_dot("edition", &s.edition)?;
    Ok(s)
}

/// Parse a lake manifest v1. Refuses a document carrying `manifest_version` (that is a v2 manifest).
pub fn parse_lake_manifest(bytes: &[u8]) -> Result<LakeManifest, ContractError> {
    let raw: serde_json::Value = de("lake manifest", bytes)?;
    if raw.get("manifest_version").is_some() {
        return Err(ContractError(
            "has manifest_version: not a lake manifest (v1)".into(),
        ));
    }
    serde_json::from_value(raw).map_err(|e| ContractError(format!("lake manifest: {e}")))
}

/// Parse a dataset `schema.json`. Refuses no tables, and tables with no key or no columns.
pub fn parse_dataset_schema(bytes: &[u8]) -> Result<DatasetSchema, ContractError> {
    let s: DatasetSchema = de("dataset schema", bytes)?;
    if s.tables.is_empty() {
        return Err(ContractError("schema has no tables".into()));
    }
    for t in &s.tables {
        if t.key.is_empty() || t.columns.is_empty() {
            return Err(ContractError(format!(
                "table {}: needs a non-empty key and columns",
                *t.name
            )));
        }
        for c in &t.columns {
            // `if items then type = group` (JSON Schema if/then; cargo-typify cannot express it)
            if c.items.is_some() && c.type_ != generated::dataset_schema::Dtype::Group {
                return Err(ContractError(format!(
                    "table {}: column {} declares items, so its type must be group",
                    *t.name, *c.name
                )));
            }
        }
    }
    Ok(s)
}

/// Field Lens field ids (contracts/v1/vectors/field-id.json): `FL-` + 12 Crockford base-32 characters + 1 check
/// character = the body as a base-32 number mod 37, in `0-9 A-Z` minus `I L O U`, then `I L O U _` for 32..36.
pub fn is_valid_field_id(id: &str) -> bool {
    const ALPHABET: &[u8] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
    const CHECK: &[u8] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZILOU_";
    let Some(rest) = id.strip_prefix("FL-") else {
        return false;
    };
    let b = rest.as_bytes();
    if b.len() != 13 {
        return false;
    }
    let mut n: u128 = 0;
    for &c in &b[..12] {
        let Some(v) = ALPHABET.iter().position(|&a| a == c) else {
            return false;
        };
        n = n * 32 + v as u128;
    }
    CHECK[(n % 37) as usize] == b[12]
}
