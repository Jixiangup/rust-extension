use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::Command;

use extension_api::package::package_extension_zip;

pub type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommandLine {
    Build(BuildOptions),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildOptions {
    pub package: String,
    pub manifest: PathBuf,
    pub target: String,
    pub profile: Profile,
    pub out: PathBuf,
    pub no_build: bool,
    pub component: Option<PathBuf>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    Dev,
    Release,
}

impl CommandLine {
    pub fn parse<I, S>(args: I) -> Result<Self>
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let mut args = args.into_iter().map(Into::into);
        let Some(command) = args.next() else {
            return Err("missing command; try `cargo xtask build --help`".into());
        };

        match command.as_str() {
            "build" => Ok(Self::Build(BuildOptions::parse(args)?)),
            "--help" | "-h" => Err(help().into()),
            unknown => Err(format!("unknown xtask command `{unknown}`").into()),
        }
    }
}

impl BuildOptions {
    fn parse<I>(args: I) -> Result<Self>
    where
        I: IntoIterator<Item = String>,
    {
        let mut package = "barcode-openfoodfacts".to_string();
        let mut manifest: Option<PathBuf> = None;
        let mut target = "wasm32-wasip2".to_string();
        let mut profile = Profile::Dev;
        let mut out: Option<PathBuf> = None;
        let mut no_build = false;
        let mut component = None;

        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--package" | "-p" => package = require_value(&arg, &mut args)?,
                "--manifest" => manifest = Some(require_value(&arg, &mut args)?.into()),
                "--target" => target = require_value(&arg, &mut args)?,
                "--release" => profile = Profile::Release,
                "--out" => out = Some(require_value(&arg, &mut args)?.into()),
                "--component" => component = Some(require_value(&arg, &mut args)?.into()),
                "--no-build" => no_build = true,
                "--help" | "-h" => return Err(build_help().into()),
                unknown => return Err(format!("unknown build argument `{unknown}`").into()),
            }
        }

        let manifest = manifest.unwrap_or_else(|| {
            Path::new("extensions")
                .join(&package)
                .join("extension.toml")
        });
        let out = out.unwrap_or_else(|| Path::new("target").join(format!("{package}.zip")));

        Ok(Self {
            package,
            manifest,
            target,
            profile,
            out,
            no_build,
            component,
        })
    }

    pub fn component_path(&self) -> PathBuf {
        match &self.component {
            Some(component) => component.clone(),
            None => {
                let profile = match self.profile {
                    Profile::Dev => "debug",
                    Profile::Release => "release",
                };
                let artifact = format!("{}.wasm", self.package.replace('-', "_"));
                Path::new("target")
                    .join(&self.target)
                    .join(profile)
                    .join(artifact)
            }
        }
    }
}

pub fn build(options: BuildOptions) -> Result<()> {
    if !options.no_build {
        build_wasm(&options)?;
    }

    package_extension_zip(&options.manifest, options.component_path(), &options.out)?;
    println!("{}", options.out.display());
    Ok(())
}

pub fn help() -> &'static str {
    "Usage: cargo xtask build [--package <cargo-package>] [--manifest <path>] [--release] [--component <path>] [--out <path>] [--no-build]"
}

fn build_help() -> &'static str {
    help()
}

fn require_value<I>(flag: &str, args: &mut I) -> Result<String>
where
    I: Iterator<Item = String>,
{
    args.next()
        .ok_or_else(|| format!("`{flag}` requires a value").into())
}

fn build_wasm(options: &BuildOptions) -> Result<()> {
    let mut command = Command::new("cargo");
    command.args(["build", "-p", &options.package, "--target", &options.target]);
    if options.profile == Profile::Release {
        command.arg("--release");
    }

    let status = command.status()?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("cargo build failed for package `{}`", options.package).into())
    }
}
