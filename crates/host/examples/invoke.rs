use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::Command;

use extension_api::{
    BarcodeInfo, BarcodeLookupRequest, EXTENSION_COMPONENT_FILE, EXTENSION_MANIFEST_FILE,
    ExtensionPoint,
};
use jixiangup_host::{CapabilityRegistry, ExtensionBus, ExtensionPackageInstaller, WasmRuntime};
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

fn main() -> jixiangup_host::Result<()> {
    let workspace = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let status = Command::new("cargo")
        .current_dir(&workspace)
        .args([
            "build",
            "-p",
            "barcode-openfoodfacts",
            "--target",
            "wasm32-wasip2",
        ])
        .status()?;
    if !status.success() {
        return Err(jixiangup_host::ExtensionError::InvalidManifest(
            "failed to build barcode-openfoodfacts wasm component".to_string(),
        ));
    }

    let component_path = workspace.join("target/wasm32-wasip2/debug/barcode_openfoodfacts.wasm");
    let package_path = workspace.join("target/barcode-openfoodfacts.zip");
    write_extension_zip(&workspace, &component_path, &package_path)?;

    let installer = ExtensionPackageInstaller::new(workspace.join("target/installed-extensions"));
    let manifest = installer.install_zip(&package_path)?;
    let registry = CapabilityRegistry::from_manifests([manifest])?;
    let bus = ExtensionBus::new(registry, WasmRuntime::new()?);

    let info: BarcodeInfo = bus.invoke(
        ExtensionPoint::BarcodeLookup,
        &BarcodeLookupRequest {
            barcode: "5901234123457".to_string(),
        },
    )?;

    println!("{}", serde_json::to_string_pretty(&info)?);
    Ok(())
}

fn write_extension_zip(
    workspace: &Path,
    component_path: &Path,
    package_path: &Path,
) -> jixiangup_host::Result<()> {
    let manifest_text =
        fs::read_to_string(workspace.join("extensions/barcode-openfoodfacts/extension.toml"))?;
    let component_bytes = fs::read(component_path)?;
    let file = fs::File::create(package_path)?;
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);

    zip.start_file(EXTENSION_MANIFEST_FILE, options)?;
    zip.write_all(manifest_text.as_bytes())?;
    zip.start_file(EXTENSION_COMPONENT_FILE, options)?;
    zip.write_all(&component_bytes)?;
    zip.finish()?;

    Ok(())
}
