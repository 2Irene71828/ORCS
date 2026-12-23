//! The 'orcs' program. Exit codes, fixed for the whole project:
//! 0 success, 1 a Missing verdict or a difference was found, 2 any error.

mod args;
mod inspect;

use std::process::ExitCode;

use clap::Parser;

use crate::args::{Cli, Command};

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match cli.command {
        Command::Inspect(args) => inspect::run(&args),
    };
    match result {
        Ok(output) => {
            print!("{output}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("orcs: error: {message}");
            ExitCode::from(2)
        }
    }
}
