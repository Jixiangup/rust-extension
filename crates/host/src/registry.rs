use std::collections::BTreeMap;
use std::sync::Arc;

use extension_api::{
    CURRENT_EXTENSION_API_VERSION, ExtensionApiVersion, ExtensionPoint, ExtensionPointSpec,
    extension_point_spec,
};
use serde_json::Value;

use crate::error::{ExtensionError, Result};
use crate::manifest::ExtensionManifest;

#[derive(Debug, Clone, Default)]
pub struct CapabilityRegistry {
    extensions: BTreeMap<String, Arc<ExtensionManifest>>,
    capabilities: BTreeMap<(ExtensionApiVersion, ExtensionPoint), CapabilityRegistration>,
}

#[derive(Debug, Clone)]
pub struct CapabilityRegistration {
    extension: Arc<ExtensionManifest>,
    extension_point: ExtensionPointSpec,
}

impl CapabilityRegistry {
    pub fn from_manifests<I>(manifests: I) -> Result<Self>
    where
        I: IntoIterator<Item = ExtensionManifest>,
    {
        let mut registry = Self::default();
        for manifest in manifests {
            registry.register(manifest)?;
        }
        Ok(registry)
    }

    pub fn register(&mut self, manifest: ExtensionManifest) -> Result<()> {
        let extension = Arc::new(manifest);

        if extension.capabilities.is_empty() {
            return Err(ExtensionError::ManifestWithoutExtensionPoints(
                extension.id.clone(),
            ));
        }

        for capability in &extension.capabilities {
            let key = (extension.api_version, capability.point);
            if let Some(existing) = self.capabilities.get(&key) {
                return Err(ExtensionError::DuplicateExtensionPoint {
                    point: format!("{}:{}", extension.api_version, capability.point),
                    existing_extension: existing.extension.id.clone(),
                    new_extension: extension.id.clone(),
                });
            }
        }

        for capability in &extension.capabilities {
            let spec = extension_point_spec(extension.api_version, capability.point);
            self.capabilities.insert(
                (spec.api_version, spec.point),
                CapabilityRegistration {
                    extension: Arc::clone(&extension),
                    extension_point: spec,
                },
            );
        }

        self.extensions.insert(extension.id.clone(), extension);
        Ok(())
    }

    pub fn resolve(&self, point: ExtensionPoint) -> Result<&CapabilityRegistration> {
        self.resolve_for_api(CURRENT_EXTENSION_API_VERSION, point)
    }

    pub fn resolve_for_api(
        &self,
        api_version: ExtensionApiVersion,
        point: ExtensionPoint,
    ) -> Result<&CapabilityRegistration> {
        self.capabilities
            .get(&(api_version, point))
            .ok_or_else(|| ExtensionError::UnknownExtensionPoint(format!("{api_version}:{point}")))
    }
}

impl CapabilityRegistration {
    pub fn extension_id(&self) -> &str {
        &self.extension.id
    }

    pub fn manifest(&self) -> &ExtensionManifest {
        &self.extension
    }

    pub fn extension_point(&self) -> &ExtensionPointSpec {
        &self.extension_point
    }

    pub fn validate_request(&self, value: &Value) -> Result<()> {
        validate_json(
            self.extension_point.point.as_str(),
            "request",
            &self.extension_point.request_schema,
            value,
        )
    }

    pub fn validate_response(&self, value: &Value) -> Result<()> {
        validate_json(
            self.extension_point.point.as_str(),
            "response",
            &self.extension_point.response_schema,
            value,
        )
    }
}

fn validate_json(
    point: &str,
    direction: &'static str,
    schema: &Value,
    value: &Value,
) -> Result<()> {
    let validator = jsonschema::validator_for(schema)
        .map_err(|error| ExtensionError::InvalidManifest(error.to_string()))?;
    let errors = validator
        .iter_errors(value)
        .map(|error| error.to_string())
        .collect::<Vec<_>>();

    if errors.is_empty() {
        Ok(())
    } else {
        Err(ExtensionError::SchemaValidation {
            point: point.to_string(),
            direction,
            errors: errors.join("; "),
        })
    }
}
