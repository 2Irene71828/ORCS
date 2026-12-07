//! The 'orcs' program. Exit codes, fixed for the whole project:
//! 0 success, 1 a Missing verdict or a difference was found, 2 any error.
// SKELETON: remove the next line when this file is finished.
#![allow(unused_variables, unused_imports, dead_code)]

mod args;
mod inspect;

use std::process::ExitCode;

use clap::Parser;

use crate::args::{Cli, Command};

fn main() -> ExitCode {
    todo!("write this body from the doc comment above")
}
