#![allow(clippy::redundant_closure_call)]
#![allow(clippy::needless_lifetimes)]
#![allow(clippy::match_single_binding)]
#![allow(clippy::clone_on_copy)]

#[doc = "`Conditions`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Conditions {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub accepted_by: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub accepted_on: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reference: ::std::option::Option<::std::string::String>,
    pub summary: ::std::string::String,
}
impl Conditions {
    pub fn builder() -> builder::Conditions {
        Default::default()
    }
}
#[doc = "`Coverage`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Coverage {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub bbox: ::std::option::Option<[f64; 4usize]>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub lad_codes: ::std::vec::Vec<::std::string::String>,
    #[serde(default = "defaults::coverage_region")]
    pub region: CoverageRegion,
}
impl ::std::default::Default for Coverage {
    fn default() -> Self {
        Self {
            bbox: Default::default(),
            lad_codes: Default::default(),
            region: defaults::coverage_region(),
        }
    }
}
impl Coverage {
    pub fn builder() -> builder::Coverage {
        Default::default()
    }
}
#[doc = "`CoverageRegion`"]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct CoverageRegion(::std::string::String);
impl ::std::ops::Deref for CoverageRegion {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<CoverageRegion> for ::std::string::String {
    fn from(value: CoverageRegion) -> Self {
        value.0
    }
}
impl ::std::default::Default for CoverageRegion {
    fn default() -> Self {
        CoverageRegion("".to_string())
    }
}
impl ::std::str::FromStr for CoverageRegion {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
            ::std::sync::LazyLock::new(|| ::regress::Regex::new("^[A-Za-z0-9._-]*$").unwrap());
        if PATTERN.find(value).is_none() {
            return Err("doesn't match pattern \"^[A-Za-z0-9._-]*$\"".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for CoverageRegion {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for CoverageRegion {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for CoverageRegion {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "One part. The part's own name is its SHA-256; the logical name used in content_hash is <table>/<partition>."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct FileEntry {
    pub bytes: u64,
    pub partition: FileEntryPartition,
    pub rows: u64,
    pub sha256: Sha256,
    pub table: FileEntryTable,
}
impl FileEntry {
    pub fn builder() -> builder::FileEntry {
        Default::default()
    }
}
#[doc = "`FileEntryPartition`"]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct FileEntryPartition(::std::string::String);
impl ::std::ops::Deref for FileEntryPartition {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<FileEntryPartition> for ::std::string::String {
    fn from(value: FileEntryPartition) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for FileEntryPartition {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for FileEntryPartition {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for FileEntryPartition {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for FileEntryPartition {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "`FileEntryTable`"]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct FileEntryTable(::std::string::String);
impl ::std::ops::Deref for FileEntryTable {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<FileEntryTable> for ::std::string::String {
    fn from(value: FileEntryTable) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for FileEntryTable {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for FileEntryTable {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for FileEntryTable {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for FileEntryTable {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "manifest.json (immutable, written last), status.json (the only mutable state) and the licence record. Source of truth for Headland's Rust types and the generated Rust and Python types (ARCH-D1). Unknown top-level keys are allowed on the manifest (readers keep them); nested objects are closed."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct HeadlandEditionManifestV2AndStatusContractV1(pub ManifestV2);
impl ::std::ops::Deref for HeadlandEditionManifestV2AndStatusContractV1 {
    type Target = ManifestV2;
    fn deref(&self) -> &ManifestV2 {
        &self.0
    }
}
impl ::std::convert::From<HeadlandEditionManifestV2AndStatusContractV1> for ManifestV2 {
    fn from(value: HeadlandEditionManifestV2AndStatusContractV1) -> Self {
        value.0
    }
}
impl ::std::convert::From<ManifestV2> for HeadlandEditionManifestV2AndStatusContractV1 {
    fn from(value: ManifestV2) -> Self {
        Self(value)
    }
}
#[doc = "Dataset and edition ids become path segments."]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct Id(::std::string::String);
impl ::std::ops::Deref for Id {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Id> for ::std::string::String {
    fn from(value: Id) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for Id {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
            ::std::sync::LazyLock::new(|| ::regress::Regex::new("^[A-Za-z0-9._-]+$").unwrap());
        if PATTERN.find(value).is_none() {
            return Err("doesn't match pattern \"^[A-Za-z0-9._-]+$\"".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for Id {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for Id {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for Id {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "Lineage. Raw sources use dataset = raw:<source_id>."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct InputRef {
    pub content_hash: InputRefContentHash,
    pub dataset: InputRefDataset,
    pub edition: InputRefEdition,
}
impl InputRef {
    pub fn builder() -> builder::InputRef {
        Default::default()
    }
}
#[doc = "`InputRefContentHash`"]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct InputRefContentHash(::std::string::String);
impl ::std::ops::Deref for InputRefContentHash {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<InputRefContentHash> for ::std::string::String {
    fn from(value: InputRefContentHash) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for InputRefContentHash {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for InputRefContentHash {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for InputRefContentHash {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for InputRefContentHash {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "`InputRefDataset`"]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct InputRefDataset(::std::string::String);
impl ::std::ops::Deref for InputRefDataset {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<InputRefDataset> for ::std::string::String {
    fn from(value: InputRefDataset) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for InputRefDataset {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
            ::std::sync::LazyLock::new(|| {
                ::regress::Regex::new("^(raw:)?[A-Za-z0-9._-]+$").unwrap()
            });
        if PATTERN.find(value).is_none() {
            return Err("doesn't match pattern \"^(raw:)?[A-Za-z0-9._-]+$\"".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for InputRefDataset {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for InputRefDataset {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for InputRefDataset {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "`InputRefEdition`"]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct InputRefEdition(::std::string::String);
impl ::std::ops::Deref for InputRefEdition {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<InputRefEdition> for ::std::string::String {
    fn from(value: InputRefEdition) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for InputRefEdition {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for InputRefEdition {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for InputRefEdition {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for InputRefEdition {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "`Kind`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum Kind {
    #[serde(rename = "table")]
    Table,
    #[serde(rename = "raster-cog")]
    RasterCog,
    #[serde(rename = "zarr")]
    Zarr,
}
impl ::std::fmt::Display for Kind {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Table => f.write_str("table"),
            Self::RasterCog => f.write_str("raster-cog"),
            Self::Zarr => f.write_str("zarr"),
        }
    }
}
impl ::std::str::FromStr for Kind {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "table" => Ok(Self::Table),
            "raster-cog" => Ok(Self::RasterCog),
            "zarr" => Ok(Self::Zarr),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for Kind {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for Kind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`LicenceRecord`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct LicenceRecord {
    #[serde(default)]
    pub accepted_for_platform: bool,
    pub attribution: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub conditions: ::std::option::Option<Conditions>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub held_years: ::std::vec::Vec<u64>,
    pub licence: ::std::string::String,
    pub republish: Republish,
    pub share_max: ShareLevel,
    pub source_id: LicenceRecordSourceId,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub years: ::std::vec::Vec<u64>,
}
impl LicenceRecord {
    pub fn builder() -> builder::LicenceRecord {
        Default::default()
    }
}
#[doc = "`LicenceRecordSourceId`"]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct LicenceRecordSourceId(::std::string::String);
impl ::std::ops::Deref for LicenceRecordSourceId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<LicenceRecordSourceId> for ::std::string::String {
    fn from(value: LicenceRecordSourceId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for LicenceRecordSourceId {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for LicenceRecordSourceId {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for LicenceRecordSourceId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for LicenceRecordSourceId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "`ManifestV2`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct ManifestV2 {
    #[doc = "content_hash rule (vectors/content-hash.json) over (<table>/<partition>, sha256)."]
    pub content_hash: Sha256,
    pub coverage: Coverage,
    pub created_at: Timestamp,
    pub dataset: Id,
    pub edition: Id,
    pub files: ::std::vec::Vec<FileEntry>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub inputs: ::std::vec::Vec<InputRef>,
    pub kind: Kind,
    pub licence: ::std::vec::Vec<LicenceRecord>,
    pub manifest_version: ::serde_json::Value,
    pub producer: Producer,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub removed: ::std::vec::Vec<Sha256>,
    pub schema: SchemaRef,
    #[doc = "The ceiling the edition was published at (<= the lowest licence[].share_max)."]
    pub share_max: ShareLevel,
}
impl ManifestV2 {
    pub fn builder() -> builder::ManifestV2 {
        Default::default()
    }
}
#[doc = "`Producer`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Producer {
    #[doc = "Repo-relative; host paths stripped by the producer."]
    pub command: ::std::string::String,
    pub commit: ProducerCommit,
    pub repo: ProducerRepo,
}
impl Producer {
    pub fn builder() -> builder::Producer {
        Default::default()
    }
}
#[doc = "`ProducerCommit`"]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct ProducerCommit(::std::string::String);
impl ::std::ops::Deref for ProducerCommit {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ProducerCommit> for ::std::string::String {
    fn from(value: ProducerCommit) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for ProducerCommit {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for ProducerCommit {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ProducerCommit {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for ProducerCommit {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "`ProducerRepo`"]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct ProducerRepo(::std::string::String);
impl ::std::ops::Deref for ProducerRepo {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ProducerRepo> for ::std::string::String {
    fn from(value: ProducerRepo) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for ProducerRepo {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for ProducerRepo {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ProducerRepo {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for ProducerRepo {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "`Republish`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum Republish {
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "no")]
    No,
    #[serde(rename = "pending")]
    Pending,
}
impl ::std::fmt::Display for Republish {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Yes => f.write_str("yes"),
            Self::No => f.write_str("no"),
            Self::Pending => f.write_str("pending"),
        }
    }
}
impl ::std::str::FromStr for Republish {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "yes" => Ok(Self::Yes),
            "no" => Ok(Self::No),
            "pending" => Ok(Self::Pending),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for Republish {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for Republish {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`SchemaRef`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct SchemaRef {
    #[doc = "SHA-256 of the stored schema.json bytes."]
    pub hash: Sha256,
    pub name: SchemaRefName,
    pub version: SchemaRefVersion,
}
impl SchemaRef {
    pub fn builder() -> builder::SchemaRef {
        Default::default()
    }
}
#[doc = "`SchemaRefName`"]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct SchemaRefName(::std::string::String);
impl ::std::ops::Deref for SchemaRefName {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<SchemaRefName> for ::std::string::String {
    fn from(value: SchemaRefName) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for SchemaRefName {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for SchemaRefName {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for SchemaRefName {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for SchemaRefName {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "`SchemaRefVersion`"]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct SchemaRefVersion(::std::string::String);
impl ::std::ops::Deref for SchemaRefVersion {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<SchemaRefVersion> for ::std::string::String {
    fn from(value: SchemaRefVersion) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for SchemaRefVersion {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
            ::std::sync::LazyLock::new(|| {
                ::regress::Regex::new("^[0-9]+\\.[0-9]+\\.[0-9]+$").unwrap()
            });
        if PATTERN.find(value).is_none() {
            return Err("doesn't match pattern \"^[0-9]+\\.[0-9]+\\.[0-9]+$\"".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for SchemaRefVersion {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for SchemaRefVersion {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for SchemaRefVersion {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "`Sha256`"]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct Sha256(::std::string::String);
impl ::std::ops::Deref for Sha256 {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Sha256> for ::std::string::String {
    fn from(value: Sha256) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for Sha256 {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
            ::std::sync::LazyLock::new(|| ::regress::Regex::new("^[0-9a-f]{64}$").unwrap());
        if PATTERN.find(value).is_none() {
            return Err("doesn't match pattern \"^[0-9a-f]{64}$\"".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for Sha256 {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for Sha256 {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for Sha256 {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "Audience ceiling, ordered private < team < public."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum ShareLevel {
    #[serde(rename = "private")]
    Private,
    #[serde(rename = "team")]
    Team,
    #[serde(rename = "public")]
    Public,
}
impl ::std::fmt::Display for ShareLevel {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Private => f.write_str("private"),
            Self::Team => f.write_str("team"),
            Self::Public => f.write_str("public"),
        }
    }
}
impl ::std::str::FromStr for ShareLevel {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "private" => Ok(Self::Private),
            "team" => Ok(Self::Team),
            "public" => Ok(Self::Public),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ShareLevel {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ShareLevel {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`Status`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Status {
    pub dataset: Id,
    pub edition: Id,
    #[doc = "SHA-256 of the stored manifest.json bytes."]
    pub manifest_sha256: Sha256,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reason: ::std::option::Option<::std::string::String>,
    pub status: StatusKind,
    pub updated_at: Timestamp,
}
impl Status {
    pub fn builder() -> builder::Status {
        Default::default()
    }
}
#[doc = "`StatusKind`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum StatusKind {
    #[serde(rename = "active")]
    Active,
    #[serde(rename = "superseded")]
    Superseded,
    #[serde(rename = "withdrawn")]
    Withdrawn,
    #[serde(rename = "revoked")]
    Revoked,
}
impl ::std::fmt::Display for StatusKind {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Active => f.write_str("active"),
            Self::Superseded => f.write_str("superseded"),
            Self::Withdrawn => f.write_str("withdrawn"),
            Self::Revoked => f.write_str("revoked"),
        }
    }
}
impl ::std::str::FromStr for StatusKind {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "active" => Ok(Self::Active),
            "superseded" => Ok(Self::Superseded),
            "withdrawn" => Ok(Self::Withdrawn),
            "revoked" => Ok(Self::Revoked),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for StatusKind {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for StatusKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`Timestamp`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Timestamp(pub ::chrono::DateTime<::chrono::offset::Utc>);
impl ::std::ops::Deref for Timestamp {
    type Target = ::chrono::DateTime<::chrono::offset::Utc>;
    fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
        &self.0
    }
}
impl ::std::convert::From<Timestamp> for ::chrono::DateTime<::chrono::offset::Utc> {
    fn from(value: Timestamp) -> Self {
        value.0
    }
}
impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for Timestamp {
    fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
        Self(value)
    }
}
impl ::std::fmt::Display for Timestamp {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for Timestamp {
    type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.parse()?))
    }
}
impl ::std::convert::TryFrom<&str> for Timestamp {
    type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
    fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<String> for Timestamp {
    type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
    fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
        value.parse()
    }
}
#[doc = " Types for composing complex structures."]
pub mod builder {
    #[derive(Clone, Debug)]
    pub struct Conditions {
        accepted_by: ::std::result::Result<
            ::std::option::Option<::std::string::String>,
            ::std::string::String,
        >,
        accepted_on: ::std::result::Result<
            ::std::option::Option<::std::string::String>,
            ::std::string::String,
        >,
        reference: ::std::result::Result<
            ::std::option::Option<::std::string::String>,
            ::std::string::String,
        >,
        summary: ::std::result::Result<::std::string::String, ::std::string::String>,
    }
    impl ::std::default::Default for Conditions {
        fn default() -> Self {
            Self {
                accepted_by: Ok(Default::default()),
                accepted_on: Ok(Default::default()),
                reference: Ok(Default::default()),
                summary: Err("no value supplied for summary".to_string()),
            }
        }
    }
    impl Conditions {
        pub fn accepted_by<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
            T::Error: ::std::fmt::Display,
        {
            self.accepted_by = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for accepted_by: {e}"));
            self
        }
        pub fn accepted_on<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
            T::Error: ::std::fmt::Display,
        {
            self.accepted_on = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for accepted_on: {e}"));
            self
        }
        pub fn reference<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
            T::Error: ::std::fmt::Display,
        {
            self.reference = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for reference: {e}"));
            self
        }
        pub fn summary<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::string::String>,
            T::Error: ::std::fmt::Display,
        {
            self.summary = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for summary: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<Conditions> for super::Conditions {
        type Error = super::error::ConversionError;
        fn try_from(
            value: Conditions,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                accepted_by: value.accepted_by?,
                accepted_on: value.accepted_on?,
                reference: value.reference?,
                summary: value.summary?,
            })
        }
    }
    impl ::std::convert::From<super::Conditions> for Conditions {
        fn from(value: super::Conditions) -> Self {
            Self {
                accepted_by: Ok(value.accepted_by),
                accepted_on: Ok(value.accepted_on),
                reference: Ok(value.reference),
                summary: Ok(value.summary),
            }
        }
    }
    #[derive(Clone, Debug)]
    pub struct Coverage {
        bbox: ::std::result::Result<::std::option::Option<[f64; 4usize]>, ::std::string::String>,
        lad_codes:
            ::std::result::Result<::std::vec::Vec<::std::string::String>, ::std::string::String>,
        region: ::std::result::Result<super::CoverageRegion, ::std::string::String>,
    }
    impl ::std::default::Default for Coverage {
        fn default() -> Self {
            Self {
                bbox: Ok(Default::default()),
                lad_codes: Ok(Default::default()),
                region: Ok(super::defaults::coverage_region()),
            }
        }
    }
    impl Coverage {
        pub fn bbox<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<[f64; 4usize]>>,
            T::Error: ::std::fmt::Display,
        {
            self.bbox = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for bbox: {e}"));
            self
        }
        pub fn lad_codes<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
            T::Error: ::std::fmt::Display,
        {
            self.lad_codes = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for lad_codes: {e}"));
            self
        }
        pub fn region<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::CoverageRegion>,
            T::Error: ::std::fmt::Display,
        {
            self.region = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for region: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<Coverage> for super::Coverage {
        type Error = super::error::ConversionError;
        fn try_from(value: Coverage) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                bbox: value.bbox?,
                lad_codes: value.lad_codes?,
                region: value.region?,
            })
        }
    }
    impl ::std::convert::From<super::Coverage> for Coverage {
        fn from(value: super::Coverage) -> Self {
            Self {
                bbox: Ok(value.bbox),
                lad_codes: Ok(value.lad_codes),
                region: Ok(value.region),
            }
        }
    }
    #[derive(Clone, Debug)]
    pub struct FileEntry {
        bytes: ::std::result::Result<u64, ::std::string::String>,
        partition: ::std::result::Result<super::FileEntryPartition, ::std::string::String>,
        rows: ::std::result::Result<u64, ::std::string::String>,
        sha256: ::std::result::Result<super::Sha256, ::std::string::String>,
        table: ::std::result::Result<super::FileEntryTable, ::std::string::String>,
    }
    impl ::std::default::Default for FileEntry {
        fn default() -> Self {
            Self {
                bytes: Err("no value supplied for bytes".to_string()),
                partition: Err("no value supplied for partition".to_string()),
                rows: Err("no value supplied for rows".to_string()),
                sha256: Err("no value supplied for sha256".to_string()),
                table: Err("no value supplied for table".to_string()),
            }
        }
    }
    impl FileEntry {
        pub fn bytes<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<u64>,
            T::Error: ::std::fmt::Display,
        {
            self.bytes = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for bytes: {e}"));
            self
        }
        pub fn partition<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::FileEntryPartition>,
            T::Error: ::std::fmt::Display,
        {
            self.partition = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for partition: {e}"));
            self
        }
        pub fn rows<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<u64>,
            T::Error: ::std::fmt::Display,
        {
            self.rows = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for rows: {e}"));
            self
        }
        pub fn sha256<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::Sha256>,
            T::Error: ::std::fmt::Display,
        {
            self.sha256 = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for sha256: {e}"));
            self
        }
        pub fn table<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::FileEntryTable>,
            T::Error: ::std::fmt::Display,
        {
            self.table = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for table: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<FileEntry> for super::FileEntry {
        type Error = super::error::ConversionError;
        fn try_from(
            value: FileEntry,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                bytes: value.bytes?,
                partition: value.partition?,
                rows: value.rows?,
                sha256: value.sha256?,
                table: value.table?,
            })
        }
    }
    impl ::std::convert::From<super::FileEntry> for FileEntry {
        fn from(value: super::FileEntry) -> Self {
            Self {
                bytes: Ok(value.bytes),
                partition: Ok(value.partition),
                rows: Ok(value.rows),
                sha256: Ok(value.sha256),
                table: Ok(value.table),
            }
        }
    }
    #[derive(Clone, Debug)]
    pub struct InputRef {
        content_hash: ::std::result::Result<super::InputRefContentHash, ::std::string::String>,
        dataset: ::std::result::Result<super::InputRefDataset, ::std::string::String>,
        edition: ::std::result::Result<super::InputRefEdition, ::std::string::String>,
    }
    impl ::std::default::Default for InputRef {
        fn default() -> Self {
            Self {
                content_hash: Err("no value supplied for content_hash".to_string()),
                dataset: Err("no value supplied for dataset".to_string()),
                edition: Err("no value supplied for edition".to_string()),
            }
        }
    }
    impl InputRef {
        pub fn content_hash<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::InputRefContentHash>,
            T::Error: ::std::fmt::Display,
        {
            self.content_hash = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for content_hash: {e}"));
            self
        }
        pub fn dataset<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::InputRefDataset>,
            T::Error: ::std::fmt::Display,
        {
            self.dataset = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for dataset: {e}"));
            self
        }
        pub fn edition<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::InputRefEdition>,
            T::Error: ::std::fmt::Display,
        {
            self.edition = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for edition: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<InputRef> for super::InputRef {
        type Error = super::error::ConversionError;
        fn try_from(value: InputRef) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                content_hash: value.content_hash?,
                dataset: value.dataset?,
                edition: value.edition?,
            })
        }
    }
    impl ::std::convert::From<super::InputRef> for InputRef {
        fn from(value: super::InputRef) -> Self {
            Self {
                content_hash: Ok(value.content_hash),
                dataset: Ok(value.dataset),
                edition: Ok(value.edition),
            }
        }
    }
    #[derive(Clone, Debug)]
    pub struct LicenceRecord {
        accepted_for_platform: ::std::result::Result<bool, ::std::string::String>,
        attribution: ::std::result::Result<::std::string::String, ::std::string::String>,
        conditions:
            ::std::result::Result<::std::option::Option<super::Conditions>, ::std::string::String>,
        held_years: ::std::result::Result<::std::vec::Vec<u64>, ::std::string::String>,
        licence: ::std::result::Result<::std::string::String, ::std::string::String>,
        republish: ::std::result::Result<super::Republish, ::std::string::String>,
        share_max: ::std::result::Result<super::ShareLevel, ::std::string::String>,
        source_id: ::std::result::Result<super::LicenceRecordSourceId, ::std::string::String>,
        years: ::std::result::Result<::std::vec::Vec<u64>, ::std::string::String>,
    }
    impl ::std::default::Default for LicenceRecord {
        fn default() -> Self {
            Self {
                accepted_for_platform: Ok(Default::default()),
                attribution: Err("no value supplied for attribution".to_string()),
                conditions: Ok(Default::default()),
                held_years: Ok(Default::default()),
                licence: Err("no value supplied for licence".to_string()),
                republish: Err("no value supplied for republish".to_string()),
                share_max: Err("no value supplied for share_max".to_string()),
                source_id: Err("no value supplied for source_id".to_string()),
                years: Ok(Default::default()),
            }
        }
    }
    impl LicenceRecord {
        pub fn accepted_for_platform<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<bool>,
            T::Error: ::std::fmt::Display,
        {
            self.accepted_for_platform = value.try_into().map_err(|e| {
                format!("error converting supplied value for accepted_for_platform: {e}")
            });
            self
        }
        pub fn attribution<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::string::String>,
            T::Error: ::std::fmt::Display,
        {
            self.attribution = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for attribution: {e}"));
            self
        }
        pub fn conditions<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<super::Conditions>>,
            T::Error: ::std::fmt::Display,
        {
            self.conditions = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for conditions: {e}"));
            self
        }
        pub fn held_years<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::vec::Vec<u64>>,
            T::Error: ::std::fmt::Display,
        {
            self.held_years = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for held_years: {e}"));
            self
        }
        pub fn licence<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::string::String>,
            T::Error: ::std::fmt::Display,
        {
            self.licence = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for licence: {e}"));
            self
        }
        pub fn republish<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::Republish>,
            T::Error: ::std::fmt::Display,
        {
            self.republish = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for republish: {e}"));
            self
        }
        pub fn share_max<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::ShareLevel>,
            T::Error: ::std::fmt::Display,
        {
            self.share_max = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for share_max: {e}"));
            self
        }
        pub fn source_id<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::LicenceRecordSourceId>,
            T::Error: ::std::fmt::Display,
        {
            self.source_id = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for source_id: {e}"));
            self
        }
        pub fn years<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::vec::Vec<u64>>,
            T::Error: ::std::fmt::Display,
        {
            self.years = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for years: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<LicenceRecord> for super::LicenceRecord {
        type Error = super::error::ConversionError;
        fn try_from(
            value: LicenceRecord,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                accepted_for_platform: value.accepted_for_platform?,
                attribution: value.attribution?,
                conditions: value.conditions?,
                held_years: value.held_years?,
                licence: value.licence?,
                republish: value.republish?,
                share_max: value.share_max?,
                source_id: value.source_id?,
                years: value.years?,
            })
        }
    }
    impl ::std::convert::From<super::LicenceRecord> for LicenceRecord {
        fn from(value: super::LicenceRecord) -> Self {
            Self {
                accepted_for_platform: Ok(value.accepted_for_platform),
                attribution: Ok(value.attribution),
                conditions: Ok(value.conditions),
                held_years: Ok(value.held_years),
                licence: Ok(value.licence),
                republish: Ok(value.republish),
                share_max: Ok(value.share_max),
                source_id: Ok(value.source_id),
                years: Ok(value.years),
            }
        }
    }
    #[derive(Clone, Debug)]
    pub struct ManifestV2 {
        content_hash: ::std::result::Result<super::Sha256, ::std::string::String>,
        coverage: ::std::result::Result<super::Coverage, ::std::string::String>,
        created_at: ::std::result::Result<super::Timestamp, ::std::string::String>,
        dataset: ::std::result::Result<super::Id, ::std::string::String>,
        edition: ::std::result::Result<super::Id, ::std::string::String>,
        files: ::std::result::Result<::std::vec::Vec<super::FileEntry>, ::std::string::String>,
        inputs: ::std::result::Result<::std::vec::Vec<super::InputRef>, ::std::string::String>,
        kind: ::std::result::Result<super::Kind, ::std::string::String>,
        licence:
            ::std::result::Result<::std::vec::Vec<super::LicenceRecord>, ::std::string::String>,
        manifest_version: ::std::result::Result<::serde_json::Value, ::std::string::String>,
        producer: ::std::result::Result<super::Producer, ::std::string::String>,
        removed: ::std::result::Result<::std::vec::Vec<super::Sha256>, ::std::string::String>,
        schema: ::std::result::Result<super::SchemaRef, ::std::string::String>,
        share_max: ::std::result::Result<super::ShareLevel, ::std::string::String>,
    }
    impl ::std::default::Default for ManifestV2 {
        fn default() -> Self {
            Self {
                content_hash: Err("no value supplied for content_hash".to_string()),
                coverage: Err("no value supplied for coverage".to_string()),
                created_at: Err("no value supplied for created_at".to_string()),
                dataset: Err("no value supplied for dataset".to_string()),
                edition: Err("no value supplied for edition".to_string()),
                files: Err("no value supplied for files".to_string()),
                inputs: Ok(Default::default()),
                kind: Err("no value supplied for kind".to_string()),
                licence: Err("no value supplied for licence".to_string()),
                manifest_version: Err("no value supplied for manifest_version".to_string()),
                producer: Err("no value supplied for producer".to_string()),
                removed: Ok(Default::default()),
                schema: Err("no value supplied for schema".to_string()),
                share_max: Err("no value supplied for share_max".to_string()),
            }
        }
    }
    impl ManifestV2 {
        pub fn content_hash<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::Sha256>,
            T::Error: ::std::fmt::Display,
        {
            self.content_hash = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for content_hash: {e}"));
            self
        }
        pub fn coverage<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::Coverage>,
            T::Error: ::std::fmt::Display,
        {
            self.coverage = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for coverage: {e}"));
            self
        }
        pub fn created_at<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::Timestamp>,
            T::Error: ::std::fmt::Display,
        {
            self.created_at = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for created_at: {e}"));
            self
        }
        pub fn dataset<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::Id>,
            T::Error: ::std::fmt::Display,
        {
            self.dataset = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for dataset: {e}"));
            self
        }
        pub fn edition<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::Id>,
            T::Error: ::std::fmt::Display,
        {
            self.edition = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for edition: {e}"));
            self
        }
        pub fn files<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::vec::Vec<super::FileEntry>>,
            T::Error: ::std::fmt::Display,
        {
            self.files = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for files: {e}"));
            self
        }
        pub fn inputs<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::vec::Vec<super::InputRef>>,
            T::Error: ::std::fmt::Display,
        {
            self.inputs = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for inputs: {e}"));
            self
        }
        pub fn kind<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::Kind>,
            T::Error: ::std::fmt::Display,
        {
            self.kind = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for kind: {e}"));
            self
        }
        pub fn licence<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::vec::Vec<super::LicenceRecord>>,
            T::Error: ::std::fmt::Display,
        {
            self.licence = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for licence: {e}"));
            self
        }
        pub fn manifest_version<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::serde_json::Value>,
            T::Error: ::std::fmt::Display,
        {
            self.manifest_version = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for manifest_version: {e}"));
            self
        }
        pub fn producer<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::Producer>,
            T::Error: ::std::fmt::Display,
        {
            self.producer = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for producer: {e}"));
            self
        }
        pub fn removed<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::vec::Vec<super::Sha256>>,
            T::Error: ::std::fmt::Display,
        {
            self.removed = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for removed: {e}"));
            self
        }
        pub fn schema<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::SchemaRef>,
            T::Error: ::std::fmt::Display,
        {
            self.schema = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for schema: {e}"));
            self
        }
        pub fn share_max<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::ShareLevel>,
            T::Error: ::std::fmt::Display,
        {
            self.share_max = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for share_max: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<ManifestV2> for super::ManifestV2 {
        type Error = super::error::ConversionError;
        fn try_from(
            value: ManifestV2,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                content_hash: value.content_hash?,
                coverage: value.coverage?,
                created_at: value.created_at?,
                dataset: value.dataset?,
                edition: value.edition?,
                files: value.files?,
                inputs: value.inputs?,
                kind: value.kind?,
                licence: value.licence?,
                manifest_version: value.manifest_version?,
                producer: value.producer?,
                removed: value.removed?,
                schema: value.schema?,
                share_max: value.share_max?,
            })
        }
    }
    impl ::std::convert::From<super::ManifestV2> for ManifestV2 {
        fn from(value: super::ManifestV2) -> Self {
            Self {
                content_hash: Ok(value.content_hash),
                coverage: Ok(value.coverage),
                created_at: Ok(value.created_at),
                dataset: Ok(value.dataset),
                edition: Ok(value.edition),
                files: Ok(value.files),
                inputs: Ok(value.inputs),
                kind: Ok(value.kind),
                licence: Ok(value.licence),
                manifest_version: Ok(value.manifest_version),
                producer: Ok(value.producer),
                removed: Ok(value.removed),
                schema: Ok(value.schema),
                share_max: Ok(value.share_max),
            }
        }
    }
    #[derive(Clone, Debug)]
    pub struct Producer {
        command: ::std::result::Result<::std::string::String, ::std::string::String>,
        commit: ::std::result::Result<super::ProducerCommit, ::std::string::String>,
        repo: ::std::result::Result<super::ProducerRepo, ::std::string::String>,
    }
    impl ::std::default::Default for Producer {
        fn default() -> Self {
            Self {
                command: Err("no value supplied for command".to_string()),
                commit: Err("no value supplied for commit".to_string()),
                repo: Err("no value supplied for repo".to_string()),
            }
        }
    }
    impl Producer {
        pub fn command<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::string::String>,
            T::Error: ::std::fmt::Display,
        {
            self.command = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for command: {e}"));
            self
        }
        pub fn commit<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::ProducerCommit>,
            T::Error: ::std::fmt::Display,
        {
            self.commit = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for commit: {e}"));
            self
        }
        pub fn repo<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::ProducerRepo>,
            T::Error: ::std::fmt::Display,
        {
            self.repo = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for repo: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<Producer> for super::Producer {
        type Error = super::error::ConversionError;
        fn try_from(value: Producer) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                command: value.command?,
                commit: value.commit?,
                repo: value.repo?,
            })
        }
    }
    impl ::std::convert::From<super::Producer> for Producer {
        fn from(value: super::Producer) -> Self {
            Self {
                command: Ok(value.command),
                commit: Ok(value.commit),
                repo: Ok(value.repo),
            }
        }
    }
    #[derive(Clone, Debug)]
    pub struct SchemaRef {
        hash: ::std::result::Result<super::Sha256, ::std::string::String>,
        name: ::std::result::Result<super::SchemaRefName, ::std::string::String>,
        version: ::std::result::Result<super::SchemaRefVersion, ::std::string::String>,
    }
    impl ::std::default::Default for SchemaRef {
        fn default() -> Self {
            Self {
                hash: Err("no value supplied for hash".to_string()),
                name: Err("no value supplied for name".to_string()),
                version: Err("no value supplied for version".to_string()),
            }
        }
    }
    impl SchemaRef {
        pub fn hash<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::Sha256>,
            T::Error: ::std::fmt::Display,
        {
            self.hash = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for hash: {e}"));
            self
        }
        pub fn name<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::SchemaRefName>,
            T::Error: ::std::fmt::Display,
        {
            self.name = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for name: {e}"));
            self
        }
        pub fn version<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::SchemaRefVersion>,
            T::Error: ::std::fmt::Display,
        {
            self.version = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for version: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<SchemaRef> for super::SchemaRef {
        type Error = super::error::ConversionError;
        fn try_from(
            value: SchemaRef,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                hash: value.hash?,
                name: value.name?,
                version: value.version?,
            })
        }
    }
    impl ::std::convert::From<super::SchemaRef> for SchemaRef {
        fn from(value: super::SchemaRef) -> Self {
            Self {
                hash: Ok(value.hash),
                name: Ok(value.name),
                version: Ok(value.version),
            }
        }
    }
    #[derive(Clone, Debug)]
    pub struct Status {
        dataset: ::std::result::Result<super::Id, ::std::string::String>,
        edition: ::std::result::Result<super::Id, ::std::string::String>,
        manifest_sha256: ::std::result::Result<super::Sha256, ::std::string::String>,
        reason: ::std::result::Result<
            ::std::option::Option<::std::string::String>,
            ::std::string::String,
        >,
        status: ::std::result::Result<super::StatusKind, ::std::string::String>,
        updated_at: ::std::result::Result<super::Timestamp, ::std::string::String>,
    }
    impl ::std::default::Default for Status {
        fn default() -> Self {
            Self {
                dataset: Err("no value supplied for dataset".to_string()),
                edition: Err("no value supplied for edition".to_string()),
                manifest_sha256: Err("no value supplied for manifest_sha256".to_string()),
                reason: Ok(Default::default()),
                status: Err("no value supplied for status".to_string()),
                updated_at: Err("no value supplied for updated_at".to_string()),
            }
        }
    }
    impl Status {
        pub fn dataset<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::Id>,
            T::Error: ::std::fmt::Display,
        {
            self.dataset = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for dataset: {e}"));
            self
        }
        pub fn edition<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::Id>,
            T::Error: ::std::fmt::Display,
        {
            self.edition = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for edition: {e}"));
            self
        }
        pub fn manifest_sha256<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::Sha256>,
            T::Error: ::std::fmt::Display,
        {
            self.manifest_sha256 = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for manifest_sha256: {e}"));
            self
        }
        pub fn reason<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
            T::Error: ::std::fmt::Display,
        {
            self.reason = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for reason: {e}"));
            self
        }
        pub fn status<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::StatusKind>,
            T::Error: ::std::fmt::Display,
        {
            self.status = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for status: {e}"));
            self
        }
        pub fn updated_at<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::Timestamp>,
            T::Error: ::std::fmt::Display,
        {
            self.updated_at = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for updated_at: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<Status> for super::Status {
        type Error = super::error::ConversionError;
        fn try_from(value: Status) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                dataset: value.dataset?,
                edition: value.edition?,
                manifest_sha256: value.manifest_sha256?,
                reason: value.reason?,
                status: value.status?,
                updated_at: value.updated_at?,
            })
        }
    }
    impl ::std::convert::From<super::Status> for Status {
        fn from(value: super::Status) -> Self {
            Self {
                dataset: Ok(value.dataset),
                edition: Ok(value.edition),
                manifest_sha256: Ok(value.manifest_sha256),
                reason: Ok(value.reason),
                status: Ok(value.status),
                updated_at: Ok(value.updated_at),
            }
        }
    }
}
#[doc = " Generation of default values for serde."]
pub mod defaults {
    pub(super) fn coverage_region() -> super::CoverageRegion {
        super::CoverageRegion("".to_string())
    }
}
#[doc = " Error types."]
pub mod error {
    #[doc = r" Error from a `TryFrom` or `FromStr` implementation."]
    pub struct ConversionError(::std::borrow::Cow<'static, str>);
    impl ::std::error::Error for ConversionError {}
    impl ::std::fmt::Display for ConversionError {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> Result<(), ::std::fmt::Error> {
            ::std::fmt::Display::fmt(&self.0, f)
        }
    }
    impl ::std::fmt::Debug for ConversionError {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> Result<(), ::std::fmt::Error> {
            ::std::fmt::Debug::fmt(&self.0, f)
        }
    }
    impl From<&'static str> for ConversionError {
        fn from(value: &'static str) -> Self {
            Self(value.into())
        }
    }
    impl From<String> for ConversionError {
        fn from(value: String) -> Self {
            Self(value.into())
        }
    }
}
