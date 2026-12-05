use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    process::{Command, ExitStatus},
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(clap::Args)]
pub struct Options {
    /// Specify a package to verify (not yet supported).
    #[arg(short, long = "package", value_name = "PACKAGE")]
    pub packages: Vec<String>,
    /// Specify the path to Cargo.toml.
    #[arg(long, value_name = "PATH")]
    pub manifest_path: Option<PathBuf>,
    /// Use verbose output.
    #[arg(short, long)]
    pub verbose: bool,
}

type Result<T> = std::result::Result<T, Error>;

pub fn run(options: Options) -> Result<()> {
    if !options.packages.is_empty() {
        return Err(Error::Message("package selection is not supported yet; run from the crate directory or pass --manifest-path".into()));
    }
    let mut locate = Command::new("cargo");
    locate.args(["locate-project", "--message-format", "plain"]);
    if let Some(path) = &options.manifest_path {
        locate.arg("--manifest-path").arg(path);
    }
    let output = locate
        .output()
        .map_err(|e| Error::Start("cargo locate-project", e))?;
    if !output.status.success() {
        return Err(Error::Message(format!(
            "cargo locate-project failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )));
    }
    let manifest = PathBuf::from(String::from_utf8_lossy(&output.stdout).trim());
    let project = manifest
        .parent()
        .ok_or_else(|| Error::Message("could not determine crate directory".into()))?
        .canonicalize()?;
    let work = project.join("anodized-verify-aeneas");
    fs::create_dir_all(&work)?;
    create_missing(&work.join(".gitignore"), GITIGNORE)?;
    create_missing(&work.join("lakefile.toml"), LAKEFILE)?;
    create_missing(&work.join("lean-toolchain"), LEAN_TOOLCHAIN)?;
    create_missing(&work.join("Proofs.lean"), "")?;

    let bundle = work.join(".aeneas");
    let aeneas = bundle.join("aeneas");
    let charon = bundle.join("charon");
    if !aeneas.is_file() || !charon.is_file() {
        return Err(Error::Message(format!(
            "install the Aeneas release bundle ({AENEAS_REV} for the default configuration), including aeneas and charon, in {}",
            bundle.display()
        )));
    }
    let version = Command::new(&aeneas)
        .arg("-version")
        .output()
        .map_err(|e| Error::Start("aeneas -version", e))?;
    if !version.status.success() {
        return Err(Error::Failed("aeneas -version", version.status));
    }
    let version = String::from_utf8_lossy(&version.stdout);
    // Check the configured revision without assuming the rest of the lakefile's format.
    let lakefile: toml::Table = fs::read_to_string(work.join("lakefile.toml"))?
        .parse()
        .map_err(|e| Error::Message(format!("invalid lakefile.toml: {e}")))?;
    let rev = lakefile
        .get("require")
        .and_then(toml::Value::as_array)
        .and_then(|requires| {
            requires
                .iter()
                .find(|r| r.get("name").and_then(toml::Value::as_str) == Some("aeneas"))
        })
        .and_then(|r| r.get("rev"))
        .and_then(toml::Value::as_str)
        .ok_or_else(|| {
            Error::Message("lakefile.toml must pin an aeneas dependency with a rev".into())
        })?;
    if version.trim() != format!("aeneas {rev}") {
        return Err(Error::Message(format!(
            "Aeneas bundle version {:?} does not match lakefile.toml revision {rev}",
            version.trim()
        )));
    }
    let bundle_lean = bundle.join("backends/lean/lean-toolchain");
    if fs::read_to_string(&bundle_lean)? != fs::read_to_string(work.join("lean-toolchain"))? {
        return Err(Error::Message(
            "lean-toolchain does not match the Aeneas bundle's Lean toolchain".into(),
        ));
    }
    let stage = Stage::new(&work)?;
    let llbc = stage.0.join("translation.llbc");
    let mut extract = Command::new(&charon);
    extract
        .current_dir(&project)
        .args([
            "cargo",
            "--preset=aeneas",
            "--duplicate-defaulted-methods",
            "--include",
            "anodized::__",
            "--dest-file",
        ])
        .arg(&llbc)
        .args([
            "--",
            "-Zhost-config",
            "-Ztarget-applies-to-host",
            "--config",
            "host.rustflags=[\"--cfg\", \"anodized_charon\"]",
            "--locked",
        ]);
    let flags = [
        "--cfg",
        "anodized_charon",
        "--check-cfg=cfg(anodized_charon)",
    ];
    if let Some(mut existing) = std::env::var_os("CARGO_ENCODED_RUSTFLAGS") {
        for flag in flags {
            if !existing.is_empty() {
                existing.push("\x1f");
            }
            existing.push(flag);
        }
        extract.env("CARGO_ENCODED_RUSTFLAGS", existing);
    } else {
        let mut existing = std::env::var_os("RUSTFLAGS").unwrap_or_default();
        if !existing.is_empty() {
            existing.push(" ");
        }
        existing.push(flags.join(" "));
        extract.env("RUSTFLAGS", existing);
    }
    run_command(&mut extract, "Charon extraction", options.verbose)?;
    if !llbc.is_file() {
        return Err(Error::Message(
            "Charon did not produce translation.llbc".into(),
        ));
    }
    let mut translate = Command::new(&aeneas);
    translate
        .arg(&llbc)
        .args(["-backend", "lean", "-dest"])
        .arg(&stage.0)
        .args(["-subdir", "translation", "-split-files", "-emit-json"]);
    run_command(&mut translate, "Aeneas translation", options.verbose)?;
    let generated = stage.0.join("translation");
    for entry in fs::read_dir(&generated)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if let Some(prefix) = name.strip_suffix("_Template.lean") {
            let destination = generated.join(format!("{prefix}.lean"));
            if destination.exists() {
                return Err(Error::Message(format!(
                    "Aeneas generated conflicting files for {}",
                    destination.display()
                )));
            }
            fs::rename(entry.path(), destination)?;
        }
    }
    let json =
        fs::read_to_string(stage.0.join("translation.json"))?.replace("_Template.lean", ".lean");
    fs::write(generated.join("translation.json"), json)?;
    let destination = work.join("translation");
    protect_translation(&destination)?;
    let backup = stage.0.join("previous-translation");
    let had_previous = destination.exists();
    if had_previous {
        fs::rename(&destination, &backup)?;
    }
    if let Err(error) = fs::rename(&generated, &destination) {
        if had_previous {
            if let Err(restore) = fs::rename(&backup, &destination) {
                let message = format!(
                    "could not install translation ({error}) or restore {} ({restore}); backup is at {}",
                    destination.display(),
                    backup.display()
                );
                std::mem::forget(stage);
                return Err(Error::Message(message));
            }
        }
        return Err(error.into());
    }
    println!("Translation complete: {}", destination.display());
    println!(
        "Verification is not complete: proof obligations and Lean checking are not implemented yet."
    );
    Ok(())
}

const AENEAS_REV: &str = "nightly-2026.11.09-5a392f4";

const LEAN_TOOLCHAIN: &str = r#"leanprover/lean4:v4.35.0
"#;

const GITIGNORE: &str = r#"
# Aeneas/Charon release bundle
.aeneas/
.logs/

# Charon intermediate output
*.llbc

# Lean
.lake/
"#;

const LAKEFILE: &str = r#"
name = "anodized_verify_aeneas"
defaultTargets = ["anodized_verify_aeneas"]

[leanOptions]
linter.style.nameCheck = false

[[require]]
name = "aeneas"
git = "https://github.com/AeneasVerif/aeneas.git"
subDir = "backends/lean"
rev = "nightly-2026.11.09-5a392f4"

[[lean_lib]]
name = "anodized_verify_aeneas"
roots = ["Obligations", "Proofs", "translation"]
globs = ["Obligations", "Proofs", "translation.+"]
"#;

fn create_missing(path: &Path, content: &str) -> Result<()> {
    match OpenOptions::new().write(true).create_new(true).open(path) {
        Ok(mut file) => file.write_all(content.as_bytes())?,
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => (),
        Err(e) => return Err(e.into()),
    }
    Ok(())
}

fn protect_translation(path: &Path) -> Result<()> {
    if !path.exists() {
        return Ok(());
    }
    if fs::symlink_metadata(path)?.file_type().is_symlink() {
        return Err(Error::Message(format!(
            "refusing to replace symlink {}",
            path.display()
        )));
    }
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let name = entry.file_name();
        let generated = entry.file_type()?.is_file()
            && (name == "translation.json"
                || (name.to_string_lossy().ends_with(".lean")
                    && fs::read_to_string(entry.path())?
                        .starts_with("-- THIS FILE WAS AUTOMATICALLY GENERATED BY AENEAS\n")));
        if !generated {
            return Err(Error::Message(format!(
                "refusing to replace non-generated translation file {}",
                entry.path().display()
            )));
        }
    }
    Ok(())
}

fn run_command(command: &mut Command, label: &'static str, verbose: bool) -> Result<()> {
    if verbose {
        eprintln!("Running {label}");
    }
    let status = command.status().map_err(|e| Error::Start(label, e))?;
    if !status.success() {
        return Err(Error::Failed(label, status));
    }
    Ok(())
}

struct Stage(PathBuf);

impl Stage {
    fn new(work: &Path) -> Result<Self> {
        let time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let path = work.join(format!(".translation-{}-{time}", std::process::id()));
        fs::create_dir(&path)?;
        Ok(Self(path))
    }
}

impl Drop for Stage {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0}")]
    Message(String),

    #[error("{0} failed with status {1}")]
    Failed(&'static str, ExitStatus),

    #[error("could not start {0}: {1}")]
    Start(&'static str, io::Error),

    #[error(transparent)]
    Io(#[from] io::Error),
}
