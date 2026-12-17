use std::{ffi::OsString, io};

#[derive(clap::Args)]
#[command(disable_help_flag = true)]
pub struct Options {
    /// Arguments to pass to `cargo test`.
    #[arg(allow_hyphen_values = true)]
    args: Vec<OsString>,
}

type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("could not launch or wait for `cargo test`: {0}")]
    Io(#[from] io::Error),
}

pub fn test(options: Options, fwd_args: Vec<OsString>) -> Result<()> {
    const RUSTFLAGS: &[&str] = &[
        "--cfg",
        "anodized_panic",
        "--cfg",
        "anodized_print",
        "--cfg",
        "anodized_try",
    ];
    crate::cargo::run("test", options.args, fwd_args, RUSTFLAGS).map_err(Error::from)
}
