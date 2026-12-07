#![allow(clippy::redundant_closure_call)]
#![allow(clippy::needless_lifetimes)]
#![allow(clippy::match_single_binding)]
#![allow(clippy::clone_on_copy)]

#[doc = "raw/<source_id>/<edition>/manifest.json in the publisher lake: one SHA-256 per file. The format Field Lens's lake (fds/core/lake.py Manifest) writes and headland lake import writes; a manifest without manifest_version is a lake manifest. content_hash follows vectors/content-hash.json over (file name, sha256). Unknown keys are allowed (readers keep them)."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct HeadlandLakeManifestV1ContractV1 {
    #[serde(default)]
    pub bytes: u64,
    pub edition: HeadlandLakeManifestV1ContractV1Edition,
    #[serde(default, skip_serializing_if = "::serde_json::Map::is_empty")]
    pub fetch_params: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub licence: ::std::option::Option<::std::string::String>,
    pub retrieved_at: ::chrono::DateTime<::chrono::offset::Utc>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub row_count: ::std::option::Option<u64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub schema_hash: ::std::option::Option<::std::string::String>,
    #[serde(
        default,
        skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
    )]
    pub sha256: ::std::collections::HashMap<
        ::std::string::String,
        HeadlandLakeManifestV1ContractV1Sha256Value,
    >,
    pub source_id: HeadlandLakeManifestV1ContractV1SourceId,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub url: ::std::vec::Vec<::std::string::String>,
}
impl HeadlandLakeManifestV1ContractV1 {
    pub fn builder() -> builder::HeadlandLakeManifestV1ContractV1 {
        Default::default()
    }
}
#[doc = "`HeadlandLakeManifestV1ContractV1Edition`"]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct HeadlandLakeManifestV1ContractV1Edition(::std::string::String);
impl ::std::ops::Deref for HeadlandLakeManifestV1ContractV1Edition {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<HeadlandLakeManifestV1ContractV1Edition> for ::std::string::String {
    fn from(value: HeadlandLakeManifestV1ContractV1Edition) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for HeadlandLakeManifestV1ContractV1Edition {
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
impl ::std::convert::TryFrom<&str> for HeadlandLakeManifestV1ContractV1Edition {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for HeadlandLakeManifestV1ContractV1Edition {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for HeadlandLakeManifestV1ContractV1Edition {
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
#[doc = "`HeadlandLakeManifestV1ContractV1Sha256Value`"]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct HeadlandLakeManifestV1ContractV1Sha256Value(::std::string::String);
impl ::std::ops::Deref for HeadlandLakeManifestV1ContractV1Sha256Value {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<HeadlandLakeManifestV1ContractV1Sha256Value> for ::std::string::String {
    fn from(value: HeadlandLakeManifestV1ContractV1Sha256Value) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for HeadlandLakeManifestV1ContractV1Sha256Value {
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
impl ::std::convert::TryFrom<&str> for HeadlandLakeManifestV1ContractV1Sha256Value {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String>
    for HeadlandLakeManifestV1ContractV1Sha256Value
{
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for HeadlandLakeManifestV1ContractV1Sha256Value {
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
#[doc = "`HeadlandLakeManifestV1ContractV1SourceId`"]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct HeadlandLakeManifestV1ContractV1SourceId(::std::string::String);
impl ::std::ops::Deref for HeadlandLakeManifestV1ContractV1SourceId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<HeadlandLakeManifestV1ContractV1SourceId> for ::std::string::String {
    fn from(value: HeadlandLakeManifestV1ContractV1SourceId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for HeadlandLakeManifestV1ContractV1SourceId {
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
impl ::std::convert::TryFrom<&str> for HeadlandLakeManifestV1ContractV1SourceId {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for HeadlandLakeManifestV1ContractV1SourceId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for HeadlandLakeManifestV1ContractV1SourceId {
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
#[doc = " Types for composing complex structures."]
pub mod builder {
    #[derive(Clone, Debug)]
    pub struct HeadlandLakeManifestV1ContractV1 {
        bytes: ::std::result::Result<u64, ::std::string::String>,
        edition: ::std::result::Result<
            super::HeadlandLakeManifestV1ContractV1Edition,
            ::std::string::String,
        >,
        fetch_params: ::std::result::Result<
            ::serde_json::Map<::std::string::String, ::serde_json::Value>,
            ::std::string::String,
        >,
        licence: ::std::result::Result<
            ::std::option::Option<::std::string::String>,
            ::std::string::String,
        >,
        retrieved_at:
            ::std::result::Result<::chrono::DateTime<::chrono::offset::Utc>, ::std::string::String>,
        row_count: ::std::result::Result<::std::option::Option<u64>, ::std::string::String>,
        schema_hash: ::std::result::Result<
            ::std::option::Option<::std::string::String>,
            ::std::string::String,
        >,
        sha256: ::std::result::Result<
            ::std::collections::HashMap<
                ::std::string::String,
                super::HeadlandLakeManifestV1ContractV1Sha256Value,
            >,
            ::std::string::String,
        >,
        source_id: ::std::result::Result<
            super::HeadlandLakeManifestV1ContractV1SourceId,
            ::std::string::String,
        >,
        url: ::std::result::Result<::std::vec::Vec<::std::string::String>, ::std::string::String>,
    }
    impl ::std::default::Default for HeadlandLakeManifestV1ContractV1 {
        fn default() -> Self {
            Self {
                bytes: Ok(Default::default()),
                edition: Err("no value supplied for edition".to_string()),
                fetch_params: Ok(Default::default()),
                licence: Ok(Default::default()),
                retrieved_at: Err("no value supplied for retrieved_at".to_string()),
                row_count: Ok(Default::default()),
                schema_hash: Ok(Default::default()),
                sha256: Ok(Default::default()),
                source_id: Err("no value supplied for source_id".to_string()),
                url: Ok(Default::default()),
            }
        }
    }
    impl HeadlandLakeManifestV1ContractV1 {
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
        pub fn edition<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::HeadlandLakeManifestV1ContractV1Edition>,
            T::Error: ::std::fmt::Display,
        {
            self.edition = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for edition: {e}"));
            self
        }
        pub fn fetch_params<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<
                    ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                >,
            T::Error: ::std::fmt::Display,
        {
            self.fetch_params = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for fetch_params: {e}"));
            self
        }
        pub fn licence<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
            T::Error: ::std::fmt::Display,
        {
            self.licence = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for licence: {e}"));
            self
        }
        pub fn retrieved_at<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::chrono::DateTime<::chrono::offset::Utc>>,
            T::Error: ::std::fmt::Display,
        {
            self.retrieved_at = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for retrieved_at: {e}"));
            self
        }
        pub fn row_count<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<u64>>,
            T::Error: ::std::fmt::Display,
        {
            self.row_count = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for row_count: {e}"));
            self
        }
        pub fn schema_hash<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
            T::Error: ::std::fmt::Display,
        {
            self.schema_hash = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for schema_hash: {e}"));
            self
        }
        pub fn sha256<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<
                    ::std::collections::HashMap<
                        ::std::string::String,
                        super::HeadlandLakeManifestV1ContractV1Sha256Value,
                    >,
                >,
            T::Error: ::std::fmt::Display,
        {
            self.sha256 = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for sha256: {e}"));
            self
        }
        pub fn source_id<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::HeadlandLakeManifestV1ContractV1SourceId>,
            T::Error: ::std::fmt::Display,
        {
            self.source_id = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for source_id: {e}"));
            self
        }
        pub fn url<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
            T::Error: ::std::fmt::Display,
        {
            self.url = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for url: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<HeadlandLakeManifestV1ContractV1>
        for super::HeadlandLakeManifestV1ContractV1
    {
        type Error = super::error::ConversionError;
        fn try_from(
            value: HeadlandLakeManifestV1ContractV1,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                bytes: value.bytes?,
                edition: value.edition?,
                fetch_params: value.fetch_params?,
                licence: value.licence?,
                retrieved_at: value.retrieved_at?,
                row_count: value.row_count?,
                schema_hash: value.schema_hash?,
                sha256: value.sha256?,
                source_id: value.source_id?,
                url: value.url?,
            })
        }
    }
    impl ::std::convert::From<super::HeadlandLakeManifestV1ContractV1>
        for HeadlandLakeManifestV1ContractV1
    {
        fn from(value: super::HeadlandLakeManifestV1ContractV1) -> Self {
            Self {
                bytes: Ok(value.bytes),
                edition: Ok(value.edition),
                fetch_params: Ok(value.fetch_params),
                licence: Ok(value.licence),
                retrieved_at: Ok(value.retrieved_at),
                row_count: Ok(value.row_count),
                schema_hash: Ok(value.schema_hash),
                sha256: Ok(value.sha256),
                source_id: Ok(value.source_id),
                url: Ok(value.url),
            }
        }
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
