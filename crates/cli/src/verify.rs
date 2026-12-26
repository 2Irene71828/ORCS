//! `orcs verify`: check a specification against this machine.
// SKELETON: remove the next line when this file is finished.
#![allow(unused_variables, unused_imports, dead_code)]

use schema::error::SchemaError;
use schema::io::read_specification;
use verifier::check::{VerifyEnv, run_checks};
use verifier::plan::plan_checks;

use crate::args::VerifyArgs;
use crate::outcome::Outcome;
use crate::render::{render_plan, render_report};

/// Run `orcs verify`.
///
/// In: the parsed arguments.
/// Out: the text to print on standard output, and the `Outcome` that decides the exit code.
/// Fails with the one-line message to print on standard error, without `orcs: error:`.
/// Steps: 1. `read_specification`; a `SchemaError::Io` error becomes its own message, any other
/// error becomes `<path>: <error>`.
/// 2. Start from `VerifyEnv::system_default()`; if `--cpuinfo` was given, replace `cpuinfo_path`;
/// if `--library-dir` was given at least once, replace `library_dirs` with exactly those.
/// 3. `plan_checks`. With `--dry-run`: return `(render_plan(..), Outcome::Clean)`; nothing is
/// read from the machine.
/// 4. Otherwise `run_checks`, then `render_report(..)` with the outcome: `Missing` if
/// `has_missing()`, else `Unknown` if `has_unknown()`, else `Clean`.
///
/// How to write it:
/// 1. `match read_specification(&args.specification)`. On `Err(error)`, choose the message with
///    `match &error { SchemaError::Io { .. } => error.to_string(), _ => format!(..) }`, return
///    `Err`.
/// 2. `let mut env = VerifyEnv::system_default();` then `if let Some(cpuinfo) = &args.cpuinfo`,
///    replace `env.cpuinfo_path` (`.clone()`); `if !args.library_dir.is_empty()`, replace the dirs.
/// 3. `let checks = plan_checks(&spec, &env);`. If `args.dry_run`, return early with the text of
///    `render_plan(&spec.executable, &checks)` and `Outcome::Clean`.
/// 4. Else `run_checks`, choose the outcome with `if` / `else if` / `else`, return
///    `Ok((render_report(&spec.executable, &report), outcome))`.
pub fn run(args: &VerifyArgs) -> Result<(String, Outcome), String> {
    todo!("write this body from the doc comment above")
}
