//! The `orcs` program. Exit codes, fixed for the whole project:
//! 0 success, 1 a Missing verdict or a difference was found, 2 any error,
//! 3 no Missing verdict but at least one Unknown.

mod args;
mod inspect;
mod outcome;
mod render;
mod verify;

use std::process::ExitCode;

use clap::Parser;

use crate::args::{Cli, Command};

/// Parse the command line, run the command, print its text, and choose the exit code.
///
/// `inspect::run` gives `Result<String, String>`; `verify::run` gives `Result<(String, Outcome),
/// String>`. Turn the inspect result into the same shape (`(text, Outcome::Clean)`), so one
/// `match` prints and exits for both commands:
/// `Ok((text, outcome))`: print the text, exit with `outcome.code()`.
/// `Err(message)`: print `orcs: error: {message}` on standard error, exit 2.
///
/// How to write it:
/// 1. Add `use crate::outcome::Outcome;` under the other `use` lines.
/// 2. Write `let result = match cli.command { .. };` so that every arm gives a
///    `Result<(String, Outcome), String>`. Inspect arm: `match inspect::run(&inspect_args)`;
///    `Ok(text)` becomes `Ok((text, Outcome::Clean))`, `Err(message)` stays `Err(message)`.
/// 3. Verify arm: `Command::Verify(verify_args) => verify::run(&verify_args),`.
/// 4. Then one `match result`: `Ok((text, outcome))` does `print!("{text}")` (the text already
///    ends with a newline) and returns `ExitCode::from(outcome.code())`; `Err` stays as it is.
fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match cli.command {
        Command::Inspect(inspect_args) => inspect::run(&inspect_args),
        // SKELETON: this line only keeps the program compiling. Replace it, and reshape the rest
        // of `main`, as "How to write it" above says.
        Command::Verify(_) => todo!("write this arm from the doc comment above main"),
    };
    match result {
        Ok(text) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("orcs: error: {message}");
            ExitCode::from(2)
        }
    }
}
