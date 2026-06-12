use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use extension_api::{EXTENSION_COMPONENT_FILE, EXTENSION_MANIFEST_FILE};
use zip::ZipArchive;

use crate::error::{ExtensionError, Result};
use crate::manifest::ExtensionManifest;

#[derive(Debug, Clone)]
pub struct ExtensionPackageInstaller {
    install_root: PathBuf,
}

impl ExtensionPackageInstaller {
    pub fn new(install_root: impl Into<PathBuf>) -> Self {
        Self {
            install_root: install_root.into(),
        }
    }

    pub fn install_zip(&self, package_path: impl AsRef<Path>) -> Result<ExtensionManifest> {
        let file = fs::File::open(package_path)?;
        let mut archive = ZipArchive::new(file)?;

        let manifest_text = read_zip_string(&mut archive, EXTENSION_MANIFEST_FILE)?;
        let component_bytes = read_zip_bytes(&mut archive, EXTENSION_COMPONENT_FILE)?;

        if component_bytes.is_empty() {
            return Err(ExtensionError::InvalidManifest(
                "extension.wasm must not be empty".to_string(),
            ));
        }

        let manifest = ExtensionManifest::from_toml_str(&manifest_text)?;
        validate_extension_id(&manifest.id)?;

        let install_dir = self.install_root.join(&manifest.id);
        let manifest_path = install_dir.join(EXTENSION_MANIFEST_FILE);
        let component_path = install_dir.join(EXTENSION_COMPONENT_FILE);

        fs::create_dir_all(&install_dir)?;
        fs::write(&manifest_path, manifest_text)?;
        fs::write(&component_path, component_bytes)?;

        Ok(manifest.with_component_path(component_path))
    }
}

fn read_zip_string<R>(archive: &mut ZipArchive<R>, name: &str) -> Result<String>
where
    R: Read + std::io::Seek,
{
    let bytes = read_zip_bytes(archive, name)?;
    String::from_utf8(bytes).map_err(|error| {
        ExtensionError::InvalidManifest(format!("`{name}` is not valid UTF-8: {error}"))
    })
}

fn read_zip_bytes<R>(archive: &mut ZipArchive<R>, name: &str) -> Result<Vec<u8>>
where
    R: Read + std::io::Seek,
{
    let mut file = archive
        .by_name(name)
        .map_err(|_| ExtensionError::MissingPackageFile(name.to_string()))?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    Ok(bytes)
}

fn validate_extension_id(id: &str) -> Result<()> {
    let valid = !id.is_empty()
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'));

    if valid {
        Ok(())
    } else {
        Err(ExtensionError::InvalidManifest(format!(
            "extension id `{id}` may only contain ASCII letters, digits, '.', '_' and '-'"
        )))
    }
}
