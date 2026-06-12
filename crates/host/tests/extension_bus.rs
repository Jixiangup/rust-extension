use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use anyhow::{Context, Result};
use extension_api::{
    BarcodeInfo, BarcodeLookupRequest, EXTENSION_COMPONENT_FILE, EXTENSION_MANIFEST_FILE,
    ExtensionApiVersion, ExtensionPoint,
};
use jixiangup_host::{
    CapabilityRegistry, ExtensionBus, ExtensionManifest, ExtensionPackageInstaller, WasmRuntime,
};
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

#[test]
fn registry_routes_api_version_and_point_to_registered_extension() -> Result<()> {
    let manifest = ExtensionManifest::builder("barcode.openfoodfacts", ExtensionApiVersion::V0_0_1)
        .point(ExtensionPoint::BarcodeLookup)
        .component_path("fixtures/extension.wasm")
        .build()?;

    let registry = CapabilityRegistry::from_manifests([manifest])?;
    let registration = registry.resolve(ExtensionPoint::BarcodeLookup)?;

    assert_eq!(registration.extension_id(), "barcode.openfoodfacts");
    assert_eq!(
        registration.extension_point().api_version,
        ExtensionApiVersion::V0_0_1
    );
    assert_eq!(
        registration.extension_point().point,
        ExtensionPoint::BarcodeLookup
    );
    Ok(())
}

#[test]
fn manifest_loader_reads_extension_toml_capabilities_and_config() -> Result<()> {
    let manifest_path = workspace_root().join("extensions/barcode-openfoodfacts/extension.toml");
    let manifest_text = fs::read_to_string(&manifest_path)?;
    let manifest = ExtensionManifest::from_toml_file(manifest_path)?;

    assert_eq!(manifest.id, "barcode.openfoodfacts");
    assert_eq!(manifest.api_version, ExtensionApiVersion::V0_0_1);
    assert_eq!(
        manifest
            .config
            .get("fixture.product_name")
            .map(String::as_str),
        Some("Example Cola")
    );
    assert!(manifest.point(ExtensionPoint::BarcodeLookup).is_some());
    assert!(manifest_text.contains("api_version = \"0.0.1\""));
    assert!(manifest_text.contains("point = \"barcode.lookup\""));
    assert!(!manifest_text.contains("point = \"barcode.lookup@1\""));
    assert!(!manifest_text.contains("id = \"barcode.lookup@1\""));
    assert!(manifest.component_path().is_err());
    assert!(!manifest_text.contains("component"));
    assert!(!manifest_text.contains("request_schema"));
    assert!(!manifest_text.contains("response_schema"));
    Ok(())
}

#[test]
fn manifest_loader_rejects_unknown_extension_point() -> Result<()> {
    let error = ExtensionManifest::from_toml_str(
        r#"
id = "customer.metadata"
api_version = "0.0.1"

[[capabilities]]
point = "customer.metadata.lookup"
"#,
    )
    .unwrap_err();

    assert!(
        error
            .to_string()
            .contains("unknown extension point `customer.metadata.lookup`")
    );
    Ok(())
}

#[test]
fn manifest_loader_rejects_unknown_api_version() -> Result<()> {
    let error = ExtensionManifest::from_toml_str(
        r#"
id = "barcode.openfoodfacts"
api_version = "9.9.9"

[[capabilities]]
point = "barcode.lookup"
"#,
    )
    .unwrap_err();

    assert!(
        error
            .to_string()
            .contains("unknown extension API version `9.9.9`")
    );
    Ok(())
}

#[test]
fn bus_invokes_barcode_extension_and_returns_typed_response() -> Result<()> {
    let component_path = build_barcode_extension()?;
    let temp = tempfile::tempdir()?;
    let package_path = temp.path().join("barcode-openfoodfacts.zip");
    write_extension_zip(&package_path, &component_path)?;

    let installer = ExtensionPackageInstaller::new(temp.path().join("installed"));
    let manifest = installer.install_zip(&package_path)?;

    let registry = CapabilityRegistry::from_manifests([manifest])?;
    let bus = ExtensionBus::new(registry, WasmRuntime::new()?);

    let info: BarcodeInfo = bus.invoke(
        ExtensionPoint::BarcodeLookup,
        &BarcodeLookupRequest {
            barcode: "5901234123457".to_string(),
        },
    )?;

    assert_eq!(info.barcode, "5901234123457");
    assert_eq!(info.product_name, "Example Cola");
    assert_eq!(info.brand, "Jixiang Labs");
    assert_eq!(info.source, "barcode.openfoodfacts");
    Ok(())
}

#[test]
fn installer_rejects_zip_missing_component() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let package_path = temp.path().join("missing-component.zip");
    let manifest_text = fs::read_to_string(
        workspace_root().join("extensions/barcode-openfoodfacts/extension.toml"),
    )?;
    write_zip_entries(
        &package_path,
        &[(EXTENSION_MANIFEST_FILE, manifest_text.as_bytes())],
    )?;

    let installer = ExtensionPackageInstaller::new(temp.path().join("installed"));
    let error = installer.install_zip(&package_path).unwrap_err();

    assert!(
        error
            .to_string()
            .contains("extension package is missing `extension.wasm`")
    );
    Ok(())
}

fn build_barcode_extension() -> Result<PathBuf> {
    static COMPONENT: OnceLock<PathBuf> = OnceLock::new();
    if let Some(path) = COMPONENT.get() {
        return Ok(path.clone());
    }

    ensure_wasip2_target()?;

    let workspace = workspace_root();
    let status = Command::new("cargo")
        .current_dir(&workspace)
        .args([
            "build",
            "-p",
            "barcode-openfoodfacts",
            "--target",
            "wasm32-wasip2",
        ])
        .status()
        .context("failed to spawn cargo build for barcode-openfoodfacts")?;

    anyhow::ensure!(status.success(), "wasm extension build failed");

    let component_path = workspace.join("target/wasm32-wasip2/debug/barcode_openfoodfacts.wasm");
    let component_path = component_path
        .canonicalize()
        .with_context(|| format!("missing wasm component at {}", component_path.display()))?;

    let _ = COMPONENT.set(component_path.clone());
    Ok(component_path)
}

fn write_extension_zip(package_path: &Path, component_path: &Path) -> Result<()> {
    let manifest_text = fs::read_to_string(
        workspace_root().join("extensions/barcode-openfoodfacts/extension.toml"),
    )?;
    let component_bytes = fs::read(component_path)?;
    write_zip_entries(
        package_path,
        &[
            (EXTENSION_MANIFEST_FILE, manifest_text.as_bytes()),
            (EXTENSION_COMPONENT_FILE, component_bytes.as_slice()),
        ],
    )
}

fn write_zip_entries(package_path: &Path, entries: &[(&str, &[u8])]) -> Result<()> {
    let file = fs::File::create(package_path)?;
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);

    for (name, bytes) in entries {
        zip.start_file(*name, options)?;
        zip.write_all(bytes)?;
    }

    zip.finish()?;
    Ok(())
}

fn ensure_wasip2_target() -> Result<()> {
    let installed = Command::new("rustup")
        .args(["target", "list", "--installed"])
        .output()
        .context("failed to inspect installed Rust targets")?;
    let stdout = String::from_utf8_lossy(&installed.stdout);
    if stdout.lines().any(|line| line.trim() == "wasm32-wasip2") {
        return Ok(());
    }

    let status = Command::new("rustup")
        .args(["target", "add", "wasm32-wasip2"])
        .status()
        .context("failed to install wasm32-wasip2 target")?;
    anyhow::ensure!(status.success(), "rustup target add wasm32-wasip2 failed");
    Ok(())
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("workspace root exists")
}
