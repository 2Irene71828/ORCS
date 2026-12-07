//! The command line, described as Rust types. 'clap' turns these types into a parser,
//! the '--help' text and the error messages.
// SKELETON: remove the next line when this file is finished.
#![allow(unused_variables, unused_imports, dead_code)]

use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

/// The whole command line of 'orcs'.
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

/// The commands. Later weeks add 'Record', 'Verify' and 'Diff'.
#[derive(Subcommand)]
pub enum Command {
    /// Read an executable without running it and print its specification as JSON.
    Inspect(InspectArgs),
}

/// Arguments of 'orcs inspect'
#[derive(Args)]
pub struct InspectArgs {
    /// Path of the executable to inspect.
    pub executable: PathBuf,
}
