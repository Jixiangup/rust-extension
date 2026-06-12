use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer, de::DeserializeOwned};
use serde_json::{Value, json};

#[cfg(feature = "build-tools")]
pub mod package;

pub const EXTENSION_MANIFEST_FILE: &str = "extension.toml";
pub const EXTENSION_COMPONENT_FILE: &str = "extension.wasm";

const EXTENSION_API_VERSION_0_0_1: &str = "0.0.1";
const BARCODE_LOOKUP: &str = "barcode.lookup";

pub const CURRENT_EXTENSION_API_VERSION: ExtensionApiVersion = ExtensionApiVersion::V0_0_1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ExtensionApiVersion {
    V0_0_1,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtensionApiVersionParseError {
    value: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ExtensionPoint {
    BarcodeLookup,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtensionPointParseError {
    value: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExtensionPointSpec {
    pub api_version: ExtensionApiVersion,
    pub point: ExtensionPoint,
    pub request_schema: Value,
    pub response_schema: Value,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BarcodeLookupRequest {
    pub barcode: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BarcodeInfo {
    pub barcode: String,
    pub product_name: String,
    pub brand: String,
    pub source: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExtensionRequest {
    pub api_version: ExtensionApiVersion,
    pub point: ExtensionPoint,
    pub payload: Value,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExtensionResponse {
    pub api_version: ExtensionApiVersion,
    pub point: ExtensionPoint,
    pub payload: Value,
}

impl ExtensionRequest {
    pub fn new<T>(
        api_version: ExtensionApiVersion,
        point: ExtensionPoint,
        payload: &T,
    ) -> serde_json::Result<Self>
    where
        T: Serialize,
    {
        Ok(Self {
            api_version,
            point,
            payload: serde_json::to_value(payload)?,
        })
    }

    pub fn decode_payload<T>(self) -> serde_json::Result<T>
    where
        T: DeserializeOwned,
    {
        serde_json::from_value(self.payload)
    }
}

impl ExtensionResponse {
    pub fn new<T>(
        api_version: ExtensionApiVersion,
        point: ExtensionPoint,
        payload: &T,
    ) -> serde_json::Result<Self>
    where
        T: Serialize,
    {
        Ok(Self {
            api_version,
            point,
            payload: serde_json::to_value(payload)?,
        })
    }

    pub fn decode_payload<T>(self) -> serde_json::Result<T>
    where
        T: DeserializeOwned,
    {
        serde_json::from_value(self.payload)
    }
}

impl ExtensionPoint {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::BarcodeLookup => BARCODE_LOOKUP,
        }
    }
}

impl ExtensionApiVersion {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::V0_0_1 => EXTENSION_API_VERSION_0_0_1,
        }
    }
}

impl fmt::Display for ExtensionApiVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ExtensionApiVersion {
    type Err = ExtensionApiVersionParseError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            EXTENSION_API_VERSION_0_0_1 => Ok(Self::V0_0_1),
            _ => Err(ExtensionApiVersionParseError {
                value: value.to_string(),
            }),
        }
    }
}

impl fmt::Display for ExtensionApiVersionParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown extension API version `{}`", self.value)
    }
}

impl std::error::Error for ExtensionApiVersionParseError {}

impl Serialize for ExtensionApiVersion {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for ExtensionApiVersion {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        value.parse().map_err(serde::de::Error::custom)
    }
}

impl fmt::Display for ExtensionPoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ExtensionPoint {
    type Err = ExtensionPointParseError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            BARCODE_LOOKUP => Ok(Self::BarcodeLookup),
            _ => Err(ExtensionPointParseError {
                value: value.to_string(),
            }),
        }
    }
}

impl fmt::Display for ExtensionPointParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown extension point `{}`", self.value)
    }
}

impl std::error::Error for ExtensionPointParseError {}

impl Serialize for ExtensionPoint {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for ExtensionPoint {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        value.parse().map_err(serde::de::Error::custom)
    }
}

pub fn extension_point_spec(
    api_version: ExtensionApiVersion,
    point: ExtensionPoint,
) -> ExtensionPointSpec {
    match (api_version, point) {
        (ExtensionApiVersion::V0_0_1, ExtensionPoint::BarcodeLookup) => ExtensionPointSpec {
            api_version,
            point,
            request_schema: barcode_lookup_request_schema(),
            response_schema: barcode_info_response_schema(),
        },
    }
}

pub fn barcode_lookup_request_schema() -> Value {
    json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "type": "object",
        "additionalProperties": false,
        "required": ["barcode"],
        "properties": {
            "barcode": {
                "type": "string",
                "minLength": 1,
                "pattern": "^[0-9A-Za-z._:-]+$"
            }
        }
    })
}

pub fn barcode_info_response_schema() -> Value {
    json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "type": "object",
        "additionalProperties": false,
        "required": ["barcode", "product_name", "brand", "source"],
        "properties": {
            "barcode": { "type": "string", "minLength": 1 },
            "product_name": { "type": "string", "minLength": 1 },
            "brand": { "type": "string" },
            "source": { "type": "string", "minLength": 1 }
        }
    })
}
