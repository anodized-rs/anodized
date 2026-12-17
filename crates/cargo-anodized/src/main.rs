mod cargo;
mod command;

use std::ffi::OsString;

#[derive(clap::Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(clap::Subcommand)]
enum Command {
    /// Format a Cargo project.
    Fmt(command::fmt::Options),
    /// Run a binary or example with each `spec` turned into runtime checks.
    Run(command::run::Options),
    /// Run tests with each `spec` turned into runtime checks.
    Test(command::test::Options),
    /// Emulates `z3 -smt2 -in`.
    #[cfg(feature = "z3")]
    Z3Smt2In(command::z3::Options),
}

fn main() {
    if let Err(error) = run() {
        eprintln!("Error: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Error> {
    let (cli, fwd_args) = parse_cargo_plugin_args(std::env::args_os())?;

    match cli.command {
        Command::Fmt(options) => command::fmt::fmt(options, fwd_args)?,
        Command::Run(options) => command::run::run(options, fwd_args)?,
        Command::Test(options) => command::test::test(options, fwd_args)?,
        #[cfg(feature = "z3")]
        Command::Z3Smt2In(options) => command::z3::emulate_smt2_in(options, fwd_args)?,
    }

    Ok(())
}

/// Parse the arguments, handling both direct execution and invocation by Cargo.
///
/// When invoked as `cargo anodized`, Cargo passes in `anodized` as the first argument. In that case
/// suggest usage as `cargo anodized` instead of the actual executable name.
///
/// Split arguments at the first `--`, and return all following arguments verbatim for forwarding.
fn parse_cargo_plugin_args(
    args: impl IntoIterator<Item = OsString>,
) -> Result<(Cli, Vec<OsString>), Error> {
    use clap::{CommandFactory, FromArgMatches};

    let mut args = args.into_iter().peekable();
    let executable = args.next();
    let mut command = Cli::command();
    if args.next_if(|arg| arg == "anodized").is_some() {
        command = command.bin_name("cargo anodized");
    }

    let plugin_args = args.by_ref().take_while(|arg| arg != "--");
    let matches = command.get_matches_from(executable.into_iter().chain(plugin_args));
    let cli = Cli::from_arg_matches(&matches)?;

    Ok((cli, args.collect()))
}

#[derive(Debug, thiserror::Error)]
enum Error {
    #[error(transparent)]
    Cli(#[from] clap::error::Error),

    #[error(transparent)]
    Fmt(#[from] command::fmt::Error),

    #[error(transparent)]
    Run(#[from] command::run::Error),

    #[error(transparent)]
    Test(#[from] command::test::Error),

    #[cfg(feature = "z3")]
    #[error(transparent)]
    Z3Smt2In(#[from] command::z3::Error),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forwards_everything_after_the_first_separator() {
        let args = [
            "cargo-anodized",
            "anodized",
            "test",
            "--lib",
            "--",
            "--exact",
            "--",
            "two words",
        ];
        let (cli, forwarded) = parse_cargo_plugin_args(args.map(OsString::from)).unwrap();
        assert!(matches!(cli.command, Command::Test(_)));
        assert_eq!(forwarded, ["--exact", "--", "two words"]);
    }
}
