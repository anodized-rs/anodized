use std::{env, ffi::OsString, io, process::Command};

pub fn run(
    subcommand: &str,
    args: Vec<OsString>,
    fwd_args: Vec<OsString>,
    rustflags: &[&str],
) -> io::Result<()> {
    let mut cargo = Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    cargo.arg(subcommand).args(args);
    if !fwd_args.is_empty() {
        cargo.arg("--").args(fwd_args);
    }

    if !rustflags.is_empty() {
        // Preserve argument boundaries, including spaces inside a compiler argument.
        let mut flags = match env::var_os("CARGO_ENCODED_RUSTFLAGS") {
            Some(flags) => flags,
            None => match env::var("RUSTFLAGS") {
                Ok(flags) => flags
                    .split(' ')
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
                    .join("\x1f")
                    .into(),
                Err(env::VarError::NotPresent) => OsString::new(),
                Err(error) => return Err(io::Error::new(io::ErrorKind::InvalidData, error)),
            },
        };
        if !flags.is_empty() {
            flags.push("\x1f");
        }
        flags.push(rustflags.join("\x1f"));
        cargo.env("CARGO_ENCODED_RUSTFLAGS", flags);
    }

    let status = cargo.status()?;
    if !status.success() {
        std::process::exit(status.code().unwrap_or(1));
    }
    Ok(())
}
