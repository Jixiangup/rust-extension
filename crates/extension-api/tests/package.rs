#![cfg(feature = "build-tools")]

use std::fs;

use extension_api::{
    EXTENSION_COMPONENT_FILE, EXTENSION_MANIFEST_FILE, package::package_extension_zip,
};
use zip::ZipArchive;

#[test]
fn package_extension_zip_writes_standard_manifest_and_component_entries()
-> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let temp = tempfile::tempdir()?;
    let manifest_path = temp.path().join("extension.toml");
    let component_path = temp.path().join("extension.wasm");
    let out_path = temp.path().join("barcode-openfoodfacts.zip");

    fs::write(
        &manifest_path,
        r#"
id = "barcode.openfoodfacts"
api_version = "0.0.1"

[[capabilities]]
point = "barcode.lookup"
"#,
    )?;
    fs::write(&component_path, b"\0asm")?;

    package_extension_zip(&manifest_path, &component_path, &out_path)?;

    let file = fs::File::open(&out_path)?;
    let mut archive = ZipArchive::new(file)?;
    assert_eq!(
        archive.by_name(EXTENSION_MANIFEST_FILE)?.name(),
        EXTENSION_MANIFEST_FILE
    );
    assert_eq!(
        archive.by_name(EXTENSION_COMPONENT_FILE)?.name(),
        EXTENSION_COMPONENT_FILE
    );
    Ok(())
}
