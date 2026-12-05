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
    let args = handle_cargo_plugin_args(std::env::args());
    let cli: Cli = clap::Parser::parse_from(args);

    match cli.command {
        Command::Fmt(options) => command::fmt::fmt(options)?,
        #[cfg(feature = "z3")]
        Command::Z3Smt2In(options) => command::z3::emulate_smt2_in(options)?,
    }

    Ok(())
}

/// Filter out the first argument (counting from zero) if it is `anodized`.
///
/// This is intended to handle the invocation as `cargo anodized`, where Cargo passes in `anodized`
/// as the first argument.
fn handle_cargo_plugin_args(
    args: impl IntoIterator<Item = String>,
) -> impl Iterator<Item = String> {
    args.into_iter()
        .enumerate()
        .filter_map(|(index, arg)| (index != 1 || arg != "anodized").then_some(arg))
}

#[derive(Debug, thiserror::Error)]
enum Error {
    #[error(transparent)]
    Fmt(#[from] command::fmt::Error),

    #[cfg(feature = "z3")]
    #[error(transparent)]
    Z3Smt2In(#[from] command::z3::Error),
}
