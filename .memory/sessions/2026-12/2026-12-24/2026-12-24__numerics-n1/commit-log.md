# NUMERICS N1: commit log

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- contributors: readers of the literature (subagents of the same session)
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- committed_by_agent: claude
- committed_by_agent_model: claude-opus-5-6
- committed_by_agent_family: opus-5.6
- attribution_basis: live

## Commits

On branch `claude/numerics-n1`, made from `claude/numerics-n0` at `f1183ab7`. The session commits and pushes to it freely and asks before its pull request (owner, 2026-12-24).

- Records: the request to the bigint session, the handoff for the outside review, the review checked, the readers' reports and the list of papers.
- The specification and the owner's decisions.
- The type `Dyadic`, its costs and its tests (native, both digit sizes). The golden cases and the proofs follow, so `tools/proofs-check.mjs` does not pass on this branch yet.
- 906 golden cases for the exact numbers, with answers and work counts from a separate Python program (`golden-cases.py.txt`).
- Records: Graphing's package, the block count on its polynomials, and the fourth reader's report.
- Proofs, first part: the facts assumed about bigint, the references for every operation and their tests.
- **Integration's G2b question** (2026-12-24, through the owner): its needs and our answer are in `integration-g2b.md`. Item 1 (balls) is gate N2; item 2 (rounded numbers without a radius) goes to the owner in N2's specification.
- **Two notes from the bigint session for later gates** (2026-12-24; its `interface-review-request.md` in the BIGINT8 dossier has the full answers):
  - **For N3:** 512 bits is the highest precision X2's cover reached, and the cover doubles without an upper limit. `Fixed` multiplies up to 8 words, so N3 needs a way above that: `BigInt`, or longer operands in `Fixed`, which the bigint session would measure first.
  - **For N4:** X2 needs cost figures that follow real time, with a version of their own. Whether they live in bigint or in this crate is the owner's decision, not made yet.
- **Integration reviewed the work meter: fine** (2026-12-24, through the owner). Its notes for N2 are in `integration-g2b.md`. Of N0's two reviews, only Graphing's is open.
- **Graphing reviewed the meter and the exact numbers: fine, with one change** (2026-12-24, through the owner; `review-request-graphing.md`): the plain-integer figures become public. It also wishes for a midpoint. Both of N0's reviews are in. BIGINT8 is on `main` (#167), so step B1 can go into the repository.
- `main` with BIGINT8 is merged, and the crate uses bigint's shared meter.
- **Graphing's changes:** the four cost figures for plain integers are public and answer for every size, and there is a `midpoint` at the cost of the sum. Both are proved, and tested with 237 new golden cases from Python.
- **The proofs of N1's own code are complete:** 46 theorems, all 32 public functions. 36 mistakes were planted in the Rust one at a time, and the proofs caught every one, among them "charged after the work", which no test can see (`planted-in-proofs.txt`). `golden-cases.py.txt` is the generator as it is now.
- **The owner's answers** (2026-12-24, in a dialog): N0's pull request is opened (#168); no handoff to Gemini about step B1, the next one is for N2; the cost figures for plain integers stay in the numerics crate.
- **Found while watching #168:** `ci-linux` has failed on `main` since #164, at "Run golden math corpus", because two expected answers were not updated (`new-equation-certified-system`, `new-equation-absolute-value`). The steps after it (unit and UI tests, lint, build, desktop) are skipped there. The Equation session owns the fix.
- **Step B1 is complete:** the facts A1 to A4 about `BigInt` are proved from the number down to its digits, with 64-bit and with 32-bit digits: constants, copies, zero, odd, sign, length, trailing zeros, equality, order and both shifts. Also the basic squaring, and the sum of two digit lists (part of step B2). `tools/proofs-check.mjs` writes the 32-bit proofs from the 64-bit ones. The check has 78 theorems and takes about 140 seconds.
- N0 is on `main` (#168, squashed), and `main` is merged into this branch.
- **Speed in Chrome measured on the finished crate** (`speed-chrome.md`): products meet the target, short sums miss it. A direct path for short numbers in bigint's right shift would bring 4.5 times down to 1.8; the request is written, not sent (`bigint-request-short-shifts.md`).
- The list of faults for the proof check is repaired, and all 11 are caught. `verification-summary.md` is written.
- **The bigint session's note on BIGINT9** (2026-12-24, by message): `BigInt`'s sum, difference, product, division and gcd get short cuts for small operands, and owned operands reuse their memory; signatures, meaning and results stay, and so do the functions in `nat/` that we read. It asks us to prove `nat/` first and to wait with theorems about `BigInt`'s own operators. It plans `+=`, `-=`, `add_shl` and `sub_shl`, as we had asked. Step B2 in the roadmap says so now; our answer is in `bigint-request-short-shifts.md`.
- **BIGINT9 part A takes our two wishes** (the bigint session, 2026-12-24, by message), and perhaps a direct path in `shl`. The proofs for both cases are written and pass in a private copy (`bigint9-proofs-*.patch.txt`).
- **A flaw in our check, found that way and fixed:** the stored translation kept the line numbers of code that a macro wrote, so moving lines in bigint's `ops.rs` would have failed the check. A test failed first; with two lines added to `ops.rs` the check now passes.
- **The owner's word on the pull request** (2026-12-24): "Yes, open N1's pull request now but make sure the missing speed target is recorded". It is in the specification §7, the roadmap's N1 row, the decisions, the open questions, the current state, the verification summary and the pull request's text.
