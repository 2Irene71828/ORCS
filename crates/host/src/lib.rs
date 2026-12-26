//! Reads facts about the machine ORCS runs on: the CPU flags and the shared libraries.
//! This crate only reads; it never decides whether something is enough. That is `verifier`.

pub mod cpu;
pub mod error;
pub mod libraries;
