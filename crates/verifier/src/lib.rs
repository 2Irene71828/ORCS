//! Compares a specification with a machine and gives a verdict for each entry.
//! `plan` lists the checks without touching the machine; `check` performs them; `report` holds
//! the results.

pub mod check;
pub mod plan;
pub mod report;
