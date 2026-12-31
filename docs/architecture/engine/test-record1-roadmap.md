# TEST-RECORD1: never test the same thing twice

**Status (2026-12-31):** direction set by the owner; nothing is built. **It starts first and is finished before anything else** (owner: "this one will start first and it must finish before anything else"). The next step is the study (§6).

## 1. Why

Owner: "every agent wasted tons of time rerunning tests always", "this really tired me waiting for hours", "It is very important as it saves tons of times especially when we go further in development".

Measured on 2026-12-31 from GitHub's own times:
- **One full run** takes about 40 minutes of waiting and about 157 minutes of machine time (two runs read step by step).
- **About three quarters of the machine time is the Rust core.** Its four workers took 17 to 44 minutes. All of it runs on every pull request and every push to `main`, whatever changed.
- **Between 25 and 31 December** at least 42 runs of the `CI` workflow finished, 11 of them failed. That is roughly 100 hours of machine time, estimated from the two runs above.
- **Other large steps:** the golden maths tests 8 to 9 minutes, the preview build 7 to 9, the Equation engine's loader check 5 to 6.5.
- **What agents rerun on their own machines** is not measured.

## 2. The six ideas

| | Idea | Notes |
| --- | --- | --- |
| 1 | **Remember what passed.** Each group of tests gets a fingerprint of all it depends on: code, test data, tools, settings, command. The same fingerprint that already passed is skipped, with a note of where it passed | The base of everything; shared by GitHub and every agent |
| 2 | **Remember what failed, with its full output** | An agent reads the error instead of running again |
| 3 | **Run more at the same time:** more workers for the Rust core | No test is skipped |
| 4 | **Reuse compiled code** | Tried once and dropped (RUST-CI-PERFORMANCE1 G4: a checkout's new file times make Cargo rebuild everything). The study measures the share of compiling and looks for another way |
| 5 | **The riskiest tests first,** from which tests touch which code | Changes the order only. It never decides to skip |
| 6 | **Make the slow tests faster,** and find groups that repeat each other | The golden tests first |

One command for agents, working name `verify`, says what passed before and what still has to run. It becomes the required way to test once it is trusted.

## 3. Goals, not promises

| Change | Now | Goal |
| --- | --- | --- |
| Notes and records only | about 40 min | under 5 |
| Screens and TypeScript | about 40 | 10 to 15 |
| One Rust crate that no other uses | about 40 | 10 to 15 |
| The heart of the Equation engine | about 40 | about 20, first failures in minutes |
| A merge whose code already passed | runs again | about 1 |

## 4. Safety

A wrong skip is worse than a slow test. The maths' trust rests on these checks.
1. **When in doubt, it runs.** An unknown file, tool or setting means no skip.
2. **Only GitHub's own runs write the shared record.** Agents read it and cannot mark anything as passed.
3. **The full set still runs** once a week and before every release. If a skipped test then fails, the record is thrown away and the rule is corrected.
4. **No hidden files.** A full run notes every file each group really opens. One that was not declared is an error.
5. **The record is tested itself:** every input is changed on purpose, and the right groups must run.
6. **Speed measurements and unstable tests are never remembered.**

## 5. Our own tool

The agent recommends a small tool of our own on top of Cargo and npm; the owner approves it with the design. It starts from what exists: the list of Rust steps (`tools/rust-core-steps.mjs`), the map of crates and outside files (`tools/rust-core-scope.mjs`) and `test:affected`.
- **Bazel is not adopted.** It would take over from Cargo and npm across Rust, WebAssembly, Tauri, the web app and the proofs. Its ideas are studied.
- **Blood is not used for the tests.** It skips tests by knowing Blood's code. Rust and TypeScript would be closed boxes to it, and about 90,000 lines of tests would have to be rewritten.

## 6. The order

1. **Study.** Clone and read, in depth and for notes only: Bazel (fingerprints, sandbox, rules for reusing a test's result, shared cache, and above all its history of wrong skips), Buck2, Turborepo, and Cargo's freshness check. No code is copied. Bazel is run only where reading cannot settle a question (owner). It also maps our own waiting: compiling, testing, repeating, for every step.
2. **Our design.**
3. **Gemini's review of the design** (owner). Its questions: hidden inputs we missed; how a failed test could be made to look passed; where a wrong skip could come from; what similar tools do better; what not to build. Every claim is checked before it is used.
4. **The owner's approval.** No code before it.
5. **Build, in stages:** the shared record for the Rust steps; failures kept; `verify` for agents; the app's and browser tests; finer groups and shared builds. A small live comparison with Bazel on two or three crates only if it is needed.

## 7. To settle with the owner

- **RUST-CI-PERFORMANCE1's decisions of 2026-12-19 stand until the design is approved:** every Rust check on every pull request and push, no path filters (its decision 2), and at most four workers (its decision 3). Ideas 1 and 3 change both, so the design asks for them by name.
- **An early, smaller step** was offered and is not decided: more workers, and no Rust checks when no Rust or shared file changed.
- **Where the shared record lives,** and how agents read it.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- attribution_basis: live
