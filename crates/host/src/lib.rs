pub mod bus;
pub mod error;
pub mod installer;
pub mod manifest;
pub mod registry;
pub mod runtime;

pub use bus::ExtensionBus;
pub use error::{ExtensionError, Result};
pub use installer::ExtensionPackageInstaller;
pub use manifest::{
    ExtensionManifest, ExtensionManifestBuilder, ExtensionPointManifest, HostPermissions,
};
pub use registry::{CapabilityRegistration, CapabilityRegistry};
pub use runtime::{HostPolicy, WasmRuntime};
