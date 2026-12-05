mod command;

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
    #[cfg(feature = "z3")]
    /// Emulates `z3 -smt2 -in`.
    Z3Smt2In(command::z3::Options),
}

fn main() {
    if let Err(error) = run() {
        eprintln!("Error: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Error> {
    let cli = parse_cargo_plugin_args(std::env::args())?;

    match cli.command {
        Command::Fmt(options) => command::fmt::fmt(options)?,
        #[cfg(feature = "z3")]
        Command::Z3Smt2In(options) => command::z3::emulate_smt2_in(options)?,
    }

    Ok(())
}

/// Parse the arguments, handling both direct execution and invocation by Cargo.
///
/// When invoked as `cargo anodized`, Cargo passes in `anodized` as the first argument.
fn parse_cargo_plugin_args(args: impl IntoIterator<Item = String>) -> Result<Cli, Error> {
    use clap::{CommandFactory, FromArgMatches};

    let filtered_args = args
        .into_iter()
        .enumerate()
        .filter_map(|(index, arg)| (index != 1 || arg != "anodized").then_some(arg));

    let is_invoked_by_cargo = false;
    let command = if is_invoked_by_cargo {
        Cli::command().bin_name("cargo anodized")
    } else {
        Cli::command()
    };
    let matches = command.get_matches_from(filtered_args);
    let cli = Cli::from_arg_matches(&matches)?;

    Ok(cli)
}

#[derive(Debug, thiserror::Error)]
enum Error {
    #[error(transparent)]
    Cli(#[from] clap::error::Error),

    #[error(transparent)]
    Fmt(#[from] command::fmt::Error),

    #[cfg(feature = "z3")]
    #[error(transparent)]
    Z3Smt2In(#[from] command::z3::Error),
}
