use thiserror::Error;

pub type Result<T> = std::result::Result<T, ExtensionError>;

#[derive(Debug, Error)]
pub enum ExtensionError {
    #[error("unknown extension point `{0}`")]
    UnknownExtensionPoint(String),

    #[error("extension manifest `{0}` is missing its installed wasm component path")]
    MissingComponentPath(String),

    #[error("extension package is missing `{0}`")]
    MissingPackageFile(String),

    #[error(
        "duplicate extension point `{point}` claimed by `{existing_extension}` and `{new_extension}`"
    )]
    DuplicateExtensionPoint {
        point: String,
        existing_extension: String,
        new_extension: String,
    },

    #[error("extension manifest `{0}` must declare at least one extension point")]
    ManifestWithoutExtensionPoints(String),

    #[error("invalid manifest: {0}")]
    InvalidManifest(String),

    #[error("schema validation failed for extension point `{point}` {direction}: {errors}")]
    SchemaValidation {
        point: String,
        direction: &'static str,
        errors: String,
    },

    #[error("extension response point mismatch: expected `{expected}`, got `{actual}`")]
    ExtensionPointMismatch { expected: String, actual: String },

    #[error("extension `{extension_id}` failed: {message}")]
    ExtensionFailed {
        extension_id: String,
        message: String,
    },

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("TOML error: {0}")]
    Toml(#[from] toml::de::Error),

    #[error("ZIP error: {0}")]
    Zip(#[from] zip::result::ZipError),

    #[error("wasmtime error: {0}")]
    Wasmtime(#[from] wasmtime::Error),
}
