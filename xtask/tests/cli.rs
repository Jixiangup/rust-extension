use std::path::{Path, PathBuf};

use xtask::{BuildOptions, CommandLine, Profile};

#[test]
fn build_command_uses_barcode_extension_defaults() {
    let command = CommandLine::parse(["build"]).unwrap();
    let CommandLine::Build(options) = command;

    assert_eq!(options.package, "barcode-openfoodfacts");
    assert_eq!(
        options.manifest,
        PathBuf::from("extensions/barcode-openfoodfacts/extension.toml")
    );
    assert_eq!(options.target, "wasm32-wasip2");
    assert_eq!(options.profile, Profile::Dev);
    assert_eq!(
        options.component_path(),
        Path::new("target/wasm32-wasip2/debug/barcode_openfoodfacts.wasm")
    );
    assert_eq!(
        options.out,
        PathBuf::from("target/barcode-openfoodfacts.zip")
    );
}

#[test]
fn build_command_accepts_release_profile_and_custom_package() {
    let command = CommandLine::parse([
        "build",
        "--package",
        "customer-metadata",
        "--manifest",
        "../customer/extension.toml",
        "--release",
        "--out",
        "dist/customer.zip",
    ])
    .unwrap();
    let CommandLine::Build(options) = command;

    assert_eq!(options.package, "customer-metadata");
    assert_eq!(options.profile, Profile::Release);
    assert_eq!(
        options.component_path(),
        Path::new("target/wasm32-wasip2/release/customer_metadata.wasm")
    );
    assert_eq!(
        options.manifest,
        PathBuf::from("../customer/extension.toml")
    );
    assert_eq!(options.out, PathBuf::from("dist/customer.zip"));
}

#[test]
fn package_only_writes_standard_zip_entries() {
    let temp = tempfile::tempdir().unwrap();
    let manifest = temp.path().join("extension.toml");
    let component = temp.path().join("component.wasm");
    let out = temp.path().join("extension.zip");
    std::fs::write(
        &manifest,
        r#"
id = "test.extension"
api_version = "0.0.1"

[[capabilities]]
point = "barcode.lookup"
"#,
    )
    .unwrap();
    std::fs::write(&component, b"\0asm").unwrap();

    let options = BuildOptions {
        package: "test-extension".to_string(),
        manifest,
        target: "wasm32-wasip2".to_string(),
        profile: Profile::Dev,
        out: out.clone(),
        no_build: true,
        component: Some(component),
    };

    xtask::build(options).unwrap();

    let file = std::fs::File::open(out).unwrap();
    let mut archive = zip::ZipArchive::new(file).unwrap();
    assert!(archive.by_name("extension.toml").is_ok());
    assert!(archive.by_name("extension.wasm").is_ok());
}
