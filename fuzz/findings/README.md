# Kept inputs

One folder per fuzz target (`input_parse`, `input_bind`, `equation_solve`). A file here is replayed by every run of `node tools/fuzz-replay.mjs`, so on every pull request that changes the Rust core.

A file is added here, by pull request, in two cases:

- **A finding.** A fuzzing run wrote an input to `fuzz/artifacts/` because it crashed, hung past 10 seconds or passed 2 GB of memory. After the cause is fixed, the input (made as small as it will go with `cargo fuzz tmin`) is kept here, and an ordinary test of the same input is added to the crate that owned the fault, so the core's own test run covers it on the pinned stable compiler.
- **An input a review chose to keep**, because it reaches code the seeds do not.

The seeds themselves are not kept here: `tools/fuzz-replay.mjs` writes them on every run from the Equation corpus and the recorded Equation requests.

As of 2026-12-19 the folder holds no input: the first run (10 minutes per target) found nothing.
