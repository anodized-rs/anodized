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
    /// Verify a Cargo project with Aeneas and Lean.
    VerifyAeneas(command::verify_aeneas::Options),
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
        Command::VerifyAeneas(options) => command::verify_aeneas::run(options)?,
        #[cfg(feature = "z3")]
        Command::Z3Smt2In(options) => command::z3::emulate_smt2_in(options)?,
    }

    Ok(())
}

/// Parse the arguments, handling both direct execution and invocation by Cargo.
///
/// When invoked as `cargo anodized`, Cargo passes in `anodized` as the first argument. In that case
/// suggest usage as `cargo anodized` instead of the actual executable name.
fn parse_cargo_plugin_args(args: impl IntoIterator<Item = String>) -> Result<Cli, Error> {
    use clap::{CommandFactory, FromArgMatches};

    let mut args = args.into_iter().peekable();
    let executable = args.next();
    let mut command = Cli::command();
    if args.next_if(|arg| arg == "anodized").is_some() {
        command = command.bin_name("cargo anodized");
    }

    let matches = command.get_matches_from(executable.into_iter().chain(args));
    let cli = Cli::from_arg_matches(&matches)?;

    Ok(cli)
}

#[derive(Debug, thiserror::Error)]
enum Error {
    #[error(transparent)]
    Cli(#[from] clap::error::Error),

    #[error(transparent)]
    Fmt(#[from] command::fmt::Error),

    #[error(transparent)]
    VerifyAeneas(#[from] command::verify_aeneas::Error),

    #[cfg(feature = "z3")]
    #[error(transparent)]
    Z3Smt2In(#[from] command::z3::Error),
}
