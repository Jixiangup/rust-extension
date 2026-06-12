use std::error::Error;
use std::fs;
use std::io::Write;
use std::path::Path;

use zip::ZipWriter;
use zip::write::SimpleFileOptions;

use crate::{EXTENSION_COMPONENT_FILE, EXTENSION_MANIFEST_FILE};

pub type PackageResult<T> = Result<T, Box<dyn Error + Send + Sync>>;

pub fn package_extension_zip(
    manifest_path: impl AsRef<Path>,
    component_path: impl AsRef<Path>,
    out_path: impl AsRef<Path>,
) -> PackageResult<()> {
    let manifest_path = manifest_path.as_ref();
    let component_path = component_path.as_ref();
    let out_path = out_path.as_ref();

    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let manifest_bytes = fs::read(manifest_path)?;
    let component_bytes = fs::read(component_path)?;

    let file = fs::File::create(out_path)?;
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);

    zip.start_file(EXTENSION_MANIFEST_FILE, options)?;
    zip.write_all(&manifest_bytes)?;
    zip.start_file(EXTENSION_COMPONENT_FILE, options)?;
    zip.write_all(&component_bytes)?;
    zip.finish()?;

    Ok(())
}
