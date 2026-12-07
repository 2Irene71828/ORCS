//! Reads an ELF executable without running it: checks that it is a file ORCS can analyse,
//! lists its needed shared libraries and the symbol versions it requires.
// SKELETON: remove the next line when this file is finished.
#![allow(unused_variables, unused_imports, dead_code)]

pub mod error;
pub mod needed;
pub mod validate;
pub mod versions;
