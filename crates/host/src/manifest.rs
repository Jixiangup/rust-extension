use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use extension_api::{ExtensionApiVersion, ExtensionPoint};
use serde::Deserialize;

use crate::error::{ExtensionError, Result};

#[derive(Debug, Clone, PartialEq)]
pub struct ExtensionManifest {
    pub id: String,
    pub api_version: ExtensionApiVersion,
    component_path: Option<PathBuf>,
    pub capabilities: Vec<ExtensionPointManifest>,
    pub config: BTreeMap<String, String>,
    pub permissions: HostPermissions,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExtensionPointManifest {
    pub point: ExtensionPoint,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HostPermissions {
    pub http_allowed_hosts: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ExtensionManifestBuilder {
    id: String,
    api_version: ExtensionApiVersion,
    component_path: Option<PathBuf>,
    capabilities: Vec<ExtensionPointManifest>,
    config: BTreeMap<String, String>,
    permissions: HostPermissions,
}

#[derive(Debug, Deserialize)]
struct RawManifest {
    id: String,
    api_version: String,
    #[serde(default)]
    config: BTreeMap<String, String>,
    #[serde(default)]
    permissions: RawPermissions,
    capabilities: Vec<RawCapability>,
}

#[derive(Debug, Default, Deserialize)]
struct RawPermissions {
    #[serde(default)]
    http_allowed_hosts: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct RawCapability {
    point: String,
}

impl ExtensionManifest {
    pub fn builder(
        id: impl Into<String>,
        api_version: ExtensionApiVersion,
    ) -> ExtensionManifestBuilder {
        ExtensionManifestBuilder {
            id: id.into(),
            api_version,
            component_path: None,
            capabilities: Vec::new(),
            config: BTreeMap::new(),
            permissions: HostPermissions::default(),
        }
    }

    pub fn from_toml_file(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        let text = fs::read_to_string(path)?;
        Self::from_toml_str(&text)
    }

    pub fn from_toml_str(text: &str) -> Result<Self> {
        let raw: RawManifest = toml::from_str(&text)?;
        let api_version = raw
            .api_version
            .parse::<ExtensionApiVersion>()
            .map_err(|error| ExtensionError::InvalidManifest(error.to_string()))?;
        let mut builder = Self::builder(raw.id, api_version).permissions(HostPermissions {
            http_allowed_hosts: raw.permissions.http_allowed_hosts,
        });

        for cap in raw.capabilities {
            let point = cap
                .point
                .parse::<ExtensionPoint>()
                .map_err(|error| ExtensionError::InvalidManifest(error.to_string()))?;
            builder = builder.point(point);
        }

        for (key, value) in raw.config {
            builder = builder.config(key, value);
        }

        builder.build()
    }

    pub fn point(&self, point: ExtensionPoint) -> Option<&ExtensionPointManifest> {
        self.capabilities
            .iter()
            .find(|capability| capability.point == point)
    }

    pub fn component_path(&self) -> Result<&Path> {
        self.component_path
            .as_deref()
            .ok_or_else(|| ExtensionError::MissingComponentPath(self.id.clone()))
    }

    pub fn with_component_path(mut self, component_path: impl Into<PathBuf>) -> Self {
        self.component_path = Some(component_path.into());
        self
    }
}

impl ExtensionManifestBuilder {
    pub fn component_path(mut self, component_path: impl Into<PathBuf>) -> Self {
        self.component_path = Some(component_path.into());
        self
    }

    pub fn point(mut self, point: ExtensionPoint) -> Self {
        self.capabilities.push(ExtensionPointManifest { point });
        self
    }

    pub fn config(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.config.insert(key.into(), value.into());
        self
    }

    pub fn permissions(mut self, permissions: HostPermissions) -> Self {
        self.permissions = permissions;
        self
    }

    pub fn build(self) -> Result<ExtensionManifest> {
        if self.capabilities.is_empty() {
            return Err(ExtensionError::ManifestWithoutExtensionPoints(self.id));
        }

        Ok(ExtensionManifest {
            id: self.id,
            api_version: self.api_version,
            component_path: self.component_path,
            capabilities: self.capabilities,
            config: self.config,
            permissions: self.permissions,
        })
    }
}
