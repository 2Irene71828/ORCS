# Verdicts of `orcs verify`

<!-- SKELETON: replace every "TODO" paragraph with text written in your own words, then delete this line.
How to write it, for every section:
1. Run the command first (`cargo run -- verify ...` with the files in tests/test_fixtures), then describe
   what you saw; copy example output lines from tests/test_regression/, never invent them.
2. Check every rule against the code that makes it (the function named in the TODO).
3. Short sentences; one idea per bullet; no word that the reader has not seen explained.
4. Delete each TODO paragraph once its section is written. -->

## 1. The three verdicts

TODO: explain Satisfied, Missing and Unknown in one table (verdict, meaning, example).
Then state the two rules:

- ORCS never prints the word "compatible". It reports what it observed and tested.
- Unknown is never turned into Satisfied or Missing.

Source: `Verdict` in `crates/verifier/src/report.rs`.

## 2. Exit codes

TODO: one table: 0 when every verdict is Satisfied (or there are no checks); 1 when at least one
verdict is Missing; 3 when no verdict is Missing but at least one is Unknown; 2 for any error (for
example the specification file cannot be read). `--dry-run` always exits with 0, because it tests
nothing.
Then explain why Unknown has its own code: a check that could not be answered is not a pass (so not
0), and not a failure either (so not 1); a script can tell "something is missing" from "something
could not be tested".

Source: `Outcome::code` in `crates/cli/src/outcome.rs`, and `crates/cli/src/verify.rs : run`.

## 3. The checks

### 3.1 Library

TODO: what is tested, which verdict in which case, one example output line.

Source: `judge_library` in `crates/verifier/src/check.rs`.

### 3.2 Symbol version

TODO: what is tested, which verdict in which case (including why "library not found" gives
Unknown here and not Missing), one example output line.

Source: `judge_symbol_version` in `crates/verifier/src/check.rs`.

### 3.3 CPU feature

TODO: what is tested, which verdict in which case, one example output line.

Source: `judge_cpu_feature` in `crates/verifier/src/check.rs`.

## 4. Limits

TODO: one short paragraph for each:

- only the seven directories in `host::libraries::DEFAULT_LIBRARY_DIRS` are searched (no
  `/etc/ld.so.cache`, no `LD_LIBRARY_PATH`, no RPATH);
- a CPU flag counts only if it is in the flags line of every logical CPU;
- a CPU feature with no known cpuinfo flag is Unknown;
- an entry ORCS cannot test makes the exit code 3 on every machine where nothing is Missing, so
  read the printed verdicts to see which entries were not tested.
