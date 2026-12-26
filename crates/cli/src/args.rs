//! The command line, described as Rust types. `clap` turns these types into a parser,
//! the `--help` text and the error messages.

use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

/// The whole command line of `orcs`.
#[derive(Parser)]
#[command(
    name = "orcs",
    version,
    about = "Observed Runtime Capability Specification"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

/// The commands. Later weeks add `Record` and `Diff`.
#[derive(Subcommand)]
pub enum Command {
    /// Read an executable without running it and print its specification as JSON.
    Inspect(InspectArgs),
    /// Check a specification against this machine and print a verdict for each entry.
    Verify(VerifyArgs),
}

/// Arguments of `orcs inspect`.
#[derive(Args)]
pub struct InspectArgs {
    /// Path of the executable to inspect.
    pub executable: PathBuf,
}

/// Arguments of `orcs verify`.
#[derive(Args)]
pub struct VerifyArgs {
    /// Path of the specification file (JSON) to check.
    pub specification: PathBuf,
    /// Print the checks that would be performed, without performing any.
    #[arg(long)]
    pub dry_run: bool,
    /// Read CPU flags from this file instead of /proc/cpuinfo.
    #[arg(long, value_name = "FILE")]
    pub cpuinfo: Option<PathBuf>,
    /// Search libraries only in this directory; may be given several times. Replaces the
    /// default list.
    #[arg(long, value_name = "DIR")]
    pub library_dir: Vec<PathBuf>,
}
