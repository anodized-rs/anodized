use std::{ffi::OsString, io};

#[derive(clap::Args)]
pub struct Options {
    /// Arguments to pass to `cargo test`.
    args: Vec<OsString>,
}

type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("could not launch or wait for `cargo test`: {0}")]
    Io(#[from] io::Error),
}

pub fn test(options: Options) -> Result<()> {
    crate::cargo::with_checks("test", options.args).map_err(Error::from)
}
