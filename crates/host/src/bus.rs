use serde::Serialize;
use serde::de::DeserializeOwned;

use extension_api::{
    CURRENT_EXTENSION_API_VERSION, ExtensionPoint, ExtensionRequest, ExtensionResponse,
};

use crate::error::{ExtensionError, Result};
use crate::registry::CapabilityRegistry;
use crate::runtime::WasmRuntime;

#[derive(Debug, Clone)]
pub struct ExtensionBus {
    registry: CapabilityRegistry,
    runtime: WasmRuntime,
}

impl ExtensionBus {
    pub fn new(registry: CapabilityRegistry, runtime: WasmRuntime) -> Self {
        Self { registry, runtime }
    }

    pub fn invoke<TRequest, TResponse>(
        &self,
        point: ExtensionPoint,
        request: &TRequest,
    ) -> Result<TResponse>
    where
        TRequest: Serialize,
        TResponse: DeserializeOwned,
    {
        let registration = self.registry.resolve(point)?;
        let payload = serde_json::to_value(request)?;
        registration.validate_request(&payload)?;

        let request = ExtensionRequest {
            api_version: CURRENT_EXTENSION_API_VERSION,
            point,
            payload,
        };
        let request_bytes = serde_json::to_vec(&request)?;
        let response_bytes = self
            .runtime
            .invoke(registration.manifest(), request_bytes)?;
        let response: ExtensionResponse = serde_json::from_slice(&response_bytes)?;

        if response.api_version != CURRENT_EXTENSION_API_VERSION {
            return Err(ExtensionError::ExtensionPointMismatch {
                expected: format!("{CURRENT_EXTENSION_API_VERSION}:{point}"),
                actual: format!("{}:{}", response.api_version, response.point),
            });
        }

        if response.point != point {
            return Err(ExtensionError::ExtensionPointMismatch {
                expected: format!("{CURRENT_EXTENSION_API_VERSION}:{point}"),
                actual: format!("{}:{}", response.api_version, response.point),
            });
        }

        registration.validate_response(&response.payload)?;
        Ok(serde_json::from_value(response.payload)?)
    }
}
