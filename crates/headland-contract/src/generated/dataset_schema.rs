#![allow(clippy::redundant_closure_call)]
#![allow(clippy::needless_lifetimes)]
#![allow(clippy::match_single_binding)]
#![allow(clippy::clone_on_copy)]

#[doc = "`Column`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Column {
    pub gdpr_class: GdprClass,
    #[doc = "For a list column (type group): the element dtype, checked against the Parquet footer (contract 1.2.0)."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub items: ::std::option::Option<ElementDtype>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub method: ::std::option::Option<::std::string::String>,
    pub name: ColumnName,
    #[serde(default)]
    pub nullable: bool,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub source_columns: ::std::vec::Vec<::std::string::String>,
    #[serde(rename = "type")]
    pub type_: Dtype,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub units: ::std::option::Option<::std::string::String>,
}
impl Column {
    pub fn builder() -> builder::Column {
        Default::default()
    }
}
#[doc = "`ColumnName`"]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct ColumnName(::std::string::String);
impl ::std::ops::Deref for ColumnName {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ColumnName> for ::std::string::String {
    fn from(value: ColumnName) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for ColumnName {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for ColumnName {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ColumnName {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for ColumnName {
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
#[doc = "`DatasetSchema`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct DatasetSchema {
    pub name: DatasetSchemaName,
    pub tables: ::std::vec::Vec<Table>,
    pub version: DatasetSchemaVersion,
}
impl DatasetSchema {
    pub fn builder() -> builder::DatasetSchema {
        Default::default()
    }
}
#[doc = "`DatasetSchemaName`"]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct DatasetSchemaName(::std::string::String);
impl ::std::ops::Deref for DatasetSchemaName {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<DatasetSchemaName> for ::std::string::String {
    fn from(value: DatasetSchemaName) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for DatasetSchemaName {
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
impl ::std::convert::TryFrom<&str> for DatasetSchemaName {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for DatasetSchemaName {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for DatasetSchemaName {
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
#[doc = "`DatasetSchemaVersion`"]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct DatasetSchemaVersion(::std::string::String);
impl ::std::ops::Deref for DatasetSchemaVersion {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<DatasetSchemaVersion> for ::std::string::String {
    fn from(value: DatasetSchemaVersion) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for DatasetSchemaVersion {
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
impl ::std::convert::TryFrom<&str> for DatasetSchemaVersion {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for DatasetSchemaVersion {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for DatasetSchemaVersion {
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
#[doc = "The Parquet footer dtype vocabulary. 'date' (contract 1.2.0) = int32 with the DATE logical type; a DATE column declared int32 is still accepted."]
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
pub enum Dtype {
    #[serde(rename = "bool")]
    Bool,
    #[serde(rename = "int32")]
    Int32,
    #[serde(rename = "int64")]
    Int64,
    #[serde(rename = "int96")]
    Int96,
    #[serde(rename = "float32")]
    Float32,
    #[serde(rename = "float64")]
    Float64,
    #[serde(rename = "string")]
    String,
    #[serde(rename = "binary")]
    Binary,
    #[serde(rename = "group")]
    Group,
    #[serde(rename = "date")]
    Date,
}
impl ::std::fmt::Display for Dtype {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Bool => f.write_str("bool"),
            Self::Int32 => f.write_str("int32"),
            Self::Int64 => f.write_str("int64"),
            Self::Int96 => f.write_str("int96"),
            Self::Float32 => f.write_str("float32"),
            Self::Float64 => f.write_str("float64"),
            Self::String => f.write_str("string"),
            Self::Binary => f.write_str("binary"),
            Self::Group => f.write_str("group"),
            Self::Date => f.write_str("date"),
        }
    }
}
impl ::std::str::FromStr for Dtype {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "bool" => Ok(Self::Bool),
            "int32" => Ok(Self::Int32),
            "int64" => Ok(Self::Int64),
            "int96" => Ok(Self::Int96),
            "float32" => Ok(Self::Float32),
            "float64" => Ok(Self::Float64),
            "string" => Ok(Self::String),
            "binary" => Ok(Self::Binary),
            "group" => Ok(Self::Group),
            "date" => Ok(Self::Date),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for Dtype {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for Dtype {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "Element dtype of a list column: the footer vocabulary without group."]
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
pub enum ElementDtype {
    #[serde(rename = "bool")]
    Bool,
    #[serde(rename = "int32")]
    Int32,
    #[serde(rename = "int64")]
    Int64,
    #[serde(rename = "int96")]
    Int96,
    #[serde(rename = "float32")]
    Float32,
    #[serde(rename = "float64")]
    Float64,
    #[serde(rename = "string")]
    String,
    #[serde(rename = "binary")]
    Binary,
    #[serde(rename = "date")]
    Date,
}
impl ::std::fmt::Display for ElementDtype {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Bool => f.write_str("bool"),
            Self::Int32 => f.write_str("int32"),
            Self::Int64 => f.write_str("int64"),
            Self::Int96 => f.write_str("int96"),
            Self::Float32 => f.write_str("float32"),
            Self::Float64 => f.write_str("float64"),
            Self::String => f.write_str("string"),
            Self::Binary => f.write_str("binary"),
            Self::Date => f.write_str("date"),
        }
    }
}
impl ::std::str::FromStr for ElementDtype {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "bool" => Ok(Self::Bool),
            "int32" => Ok(Self::Int32),
            "int64" => Ok(Self::Int64),
            "int96" => Ok(Self::Int96),
            "float32" => Ok(Self::Float32),
            "float64" => Ok(Self::Float64),
            "string" => Ok(Self::String),
            "binary" => Ok(Self::Binary),
            "date" => Ok(Self::Date),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ElementDtype {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ElementDtype {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`GdprClass`"]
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
pub enum GdprClass {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "business")]
    Business,
    #[serde(rename = "personal")]
    Personal,
    #[serde(rename = "mixed")]
    Mixed,
}
impl ::std::fmt::Display for GdprClass {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::None => f.write_str("none"),
            Self::Business => f.write_str("business"),
            Self::Personal => f.write_str("personal"),
            Self::Mixed => f.write_str("mixed"),
        }
    }
}
impl ::std::str::FromStr for GdprClass {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "none" => Ok(Self::None),
            "business" => Ok(Self::Business),
            "personal" => Ok(Self::Personal),
            "mixed" => Ok(Self::Mixed),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for GdprClass {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for GdprClass {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "The per-dataset contract each edition carries as schema.json (design §6). Registered dataset contracts live in contracts/datasets/<name>/<version>/schema.json and validate against this. Every column declares gdpr_class; only none and business publish. Held-years rules (year_column or year_independent with a reason) are checked by the publish gate, not here."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct HeadlandDatasetSchemaJsonContractV1(pub DatasetSchema);
impl ::std::ops::Deref for HeadlandDatasetSchemaJsonContractV1 {
    type Target = DatasetSchema;
    fn deref(&self) -> &DatasetSchema {
        &self.0
    }
}
impl ::std::convert::From<HeadlandDatasetSchemaJsonContractV1> for DatasetSchema {
    fn from(value: HeadlandDatasetSchemaJsonContractV1) -> Self {
        value.0
    }
}
impl ::std::convert::From<DatasetSchema> for HeadlandDatasetSchemaJsonContractV1 {
    fn from(value: DatasetSchema) -> Self {
        Self(value)
    }
}
#[doc = "`Table`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Table {
    pub columns: ::std::vec::Vec<Column>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub dropped: ::std::vec::Vec<::std::string::String>,
    pub key: ::std::vec::Vec<::std::string::String>,
    pub name: TableName,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub year_column: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub year_independent: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub year_independent_reason: ::std::option::Option<::std::string::String>,
}
impl Table {
    pub fn builder() -> builder::Table {
        Default::default()
    }
}
#[doc = "`TableName`"]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct TableName(::std::string::String);
impl ::std::ops::Deref for TableName {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<TableName> for ::std::string::String {
    fn from(value: TableName) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for TableName {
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
impl ::std::convert::TryFrom<&str> for TableName {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for TableName {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for TableName {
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
    pub struct Column {
        gdpr_class: ::std::result::Result<super::GdprClass, ::std::string::String>,
        items: ::std::result::Result<
            ::std::option::Option<super::ElementDtype>,
            ::std::string::String,
        >,
        method: ::std::result::Result<
            ::std::option::Option<::std::string::String>,
            ::std::string::String,
        >,
        name: ::std::result::Result<super::ColumnName, ::std::string::String>,
        nullable: ::std::result::Result<bool, ::std::string::String>,
        source_columns:
            ::std::result::Result<::std::vec::Vec<::std::string::String>, ::std::string::String>,
        type_: ::std::result::Result<super::Dtype, ::std::string::String>,
        units: ::std::result::Result<
            ::std::option::Option<::std::string::String>,
            ::std::string::String,
        >,
    }
    impl ::std::default::Default for Column {
        fn default() -> Self {
            Self {
                gdpr_class: Err("no value supplied for gdpr_class".to_string()),
                items: Ok(Default::default()),
                method: Ok(Default::default()),
                name: Err("no value supplied for name".to_string()),
                nullable: Ok(Default::default()),
                source_columns: Ok(Default::default()),
                type_: Err("no value supplied for type_".to_string()),
                units: Ok(Default::default()),
            }
        }
    }
    impl Column {
        pub fn gdpr_class<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::GdprClass>,
            T::Error: ::std::fmt::Display,
        {
            self.gdpr_class = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for gdpr_class: {e}"));
            self
        }
        pub fn items<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<super::ElementDtype>>,
            T::Error: ::std::fmt::Display,
        {
            self.items = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for items: {e}"));
            self
        }
        pub fn method<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
            T::Error: ::std::fmt::Display,
        {
            self.method = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for method: {e}"));
            self
        }
        pub fn name<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::ColumnName>,
            T::Error: ::std::fmt::Display,
        {
            self.name = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for name: {e}"));
            self
        }
        pub fn nullable<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<bool>,
            T::Error: ::std::fmt::Display,
        {
            self.nullable = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for nullable: {e}"));
            self
        }
        pub fn source_columns<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
            T::Error: ::std::fmt::Display,
        {
            self.source_columns = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for source_columns: {e}"));
            self
        }
        pub fn type_<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::Dtype>,
            T::Error: ::std::fmt::Display,
        {
            self.type_ = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for type_: {e}"));
            self
        }
        pub fn units<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
            T::Error: ::std::fmt::Display,
        {
            self.units = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for units: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<Column> for super::Column {
        type Error = super::error::ConversionError;
        fn try_from(value: Column) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                gdpr_class: value.gdpr_class?,
                items: value.items?,
                method: value.method?,
                name: value.name?,
                nullable: value.nullable?,
                source_columns: value.source_columns?,
                type_: value.type_?,
                units: value.units?,
            })
        }
    }
    impl ::std::convert::From<super::Column> for Column {
        fn from(value: super::Column) -> Self {
            Self {
                gdpr_class: Ok(value.gdpr_class),
                items: Ok(value.items),
                method: Ok(value.method),
                name: Ok(value.name),
                nullable: Ok(value.nullable),
                source_columns: Ok(value.source_columns),
                type_: Ok(value.type_),
                units: Ok(value.units),
            }
        }
    }
    #[derive(Clone, Debug)]
    pub struct DatasetSchema {
        name: ::std::result::Result<super::DatasetSchemaName, ::std::string::String>,
        tables: ::std::result::Result<::std::vec::Vec<super::Table>, ::std::string::String>,
        version: ::std::result::Result<super::DatasetSchemaVersion, ::std::string::String>,
    }
    impl ::std::default::Default for DatasetSchema {
        fn default() -> Self {
            Self {
                name: Err("no value supplied for name".to_string()),
                tables: Err("no value supplied for tables".to_string()),
                version: Err("no value supplied for version".to_string()),
            }
        }
    }
    impl DatasetSchema {
        pub fn name<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::DatasetSchemaName>,
            T::Error: ::std::fmt::Display,
        {
            self.name = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for name: {e}"));
            self
        }
        pub fn tables<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::vec::Vec<super::Table>>,
            T::Error: ::std::fmt::Display,
        {
            self.tables = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for tables: {e}"));
            self
        }
        pub fn version<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::DatasetSchemaVersion>,
            T::Error: ::std::fmt::Display,
        {
            self.version = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for version: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<DatasetSchema> for super::DatasetSchema {
        type Error = super::error::ConversionError;
        fn try_from(
            value: DatasetSchema,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                name: value.name?,
                tables: value.tables?,
                version: value.version?,
            })
        }
    }
    impl ::std::convert::From<super::DatasetSchema> for DatasetSchema {
        fn from(value: super::DatasetSchema) -> Self {
            Self {
                name: Ok(value.name),
                tables: Ok(value.tables),
                version: Ok(value.version),
            }
        }
    }
    #[derive(Clone, Debug)]
    pub struct Table {
        columns: ::std::result::Result<::std::vec::Vec<super::Column>, ::std::string::String>,
        dropped:
            ::std::result::Result<::std::vec::Vec<::std::string::String>, ::std::string::String>,
        key: ::std::result::Result<::std::vec::Vec<::std::string::String>, ::std::string::String>,
        name: ::std::result::Result<super::TableName, ::std::string::String>,
        year_column: ::std::result::Result<
            ::std::option::Option<::std::string::String>,
            ::std::string::String,
        >,
        year_independent: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
        year_independent_reason: ::std::result::Result<
            ::std::option::Option<::std::string::String>,
            ::std::string::String,
        >,
    }
    impl ::std::default::Default for Table {
        fn default() -> Self {
            Self {
                columns: Err("no value supplied for columns".to_string()),
                dropped: Ok(Default::default()),
                key: Err("no value supplied for key".to_string()),
                name: Err("no value supplied for name".to_string()),
                year_column: Ok(Default::default()),
                year_independent: Ok(Default::default()),
                year_independent_reason: Ok(Default::default()),
            }
        }
    }
    impl Table {
        pub fn columns<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::vec::Vec<super::Column>>,
            T::Error: ::std::fmt::Display,
        {
            self.columns = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for columns: {e}"));
            self
        }
        pub fn dropped<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
            T::Error: ::std::fmt::Display,
        {
            self.dropped = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for dropped: {e}"));
            self
        }
        pub fn key<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
            T::Error: ::std::fmt::Display,
        {
            self.key = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for key: {e}"));
            self
        }
        pub fn name<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::TableName>,
            T::Error: ::std::fmt::Display,
        {
            self.name = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for name: {e}"));
            self
        }
        pub fn year_column<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
            T::Error: ::std::fmt::Display,
        {
            self.year_column = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for year_column: {e}"));
            self
        }
        pub fn year_independent<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<bool>>,
            T::Error: ::std::fmt::Display,
        {
            self.year_independent = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for year_independent: {e}"));
            self
        }
        pub fn year_independent_reason<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
            T::Error: ::std::fmt::Display,
        {
            self.year_independent_reason = value.try_into().map_err(|e| {
                format!("error converting supplied value for year_independent_reason: {e}")
            });
            self
        }
    }
    impl ::std::convert::TryFrom<Table> for super::Table {
        type Error = super::error::ConversionError;
        fn try_from(value: Table) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                columns: value.columns?,
                dropped: value.dropped?,
                key: value.key?,
                name: value.name?,
                year_column: value.year_column?,
                year_independent: value.year_independent?,
                year_independent_reason: value.year_independent_reason?,
            })
        }
    }
    impl ::std::convert::From<super::Table> for Table {
        fn from(value: super::Table) -> Self {
            Self {
                columns: Ok(value.columns),
                dropped: Ok(value.dropped),
                key: Ok(value.key),
                name: Ok(value.name),
                year_column: Ok(value.year_column),
                year_independent: Ok(value.year_independent),
                year_independent_reason: Ok(value.year_independent_reason),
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
