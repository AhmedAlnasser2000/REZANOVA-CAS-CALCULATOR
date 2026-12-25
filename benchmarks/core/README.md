# The core benchmark

Is a change to the Rust core faster or slower on real problems, with the same answers? This benchmark says so for Equation, Integration and Graphing at once (CORE-BENCH1, owner 2026-12-24; it replaced SPIKE1).

Every change to `rezanova-bigint`'s kernels, switch points or number format runs it (`AGENTS.md`, **Changing `rezanova-bigint`**). It is also useful before and after any speed work in a workspace.

## Running it

```bash
node tools/core-bench.mjs
```

This compares your tree with the commit it branched from. It needs Node 26, Rust and Playwright's Chromium, and a quiet machine. If Playwright's own Chromium is not installed, set `SPIKE_CHROMIUM` to one. The benchmark never runs in CI. A full run takes about 15 minutes of timing, plus 6 to 7 minutes for each build it does not have yet (measured on a 4-core cloud machine).

| Option | What it does |
|---|---|
| `--base <commit>` | compare with another commit |
| `--same` | compare your tree with itself, to see how noisy the machine is. It must pass. The two sides are different files with the same code, because the browser shares the work on identical files |
| `--group <name>` | run one group only (repeat it for more) |
| `--record <name>` | also write `results-<name>.json` here |
| `--scan` | time every problem once and list those over the limit |

## How it decides

- **Both builds, in turn.** Three copies of each side's browser build (SIMD) are loaded into one Chromium page, and every problem runs on all six, round by round.
- **A side counts by its fastest run.** Disturbances only make a run slower. Several copies are needed because an identical copy can stay up to 25% slower, just because of where its memory lies.
- **Same answers.** One byte of difference fails, however fast it is.
- **No problem more than 2% slower.** One that looks slower runs again, 12 rounds, up to twice, each time in a new browser. It fails only if it is slower every time. Problems under 1 ms are too short to judge alone and count in their group.
- **When more than a quarter of a group looks slower,** the group fails at once: that is no chance, and repeating it would only take time.
- **No group more than 1% slower** (geometric mean).

## The problems

| Group | Where they come from |
|---|---|
| `equation-typed` | the Equation benchmark's page requests, `benchmarks/equation/requests.jsonl`, without the parked ones |
| `equation-heavy` | `benchmarks/equation/w2e-stress-requests.jsonl`, and SPIKE1's CAD and Gröbner cases in `cases.json` |
| `integration-typed`, `integration-heavy` | the page problems that end in an answer, `crates/rezanova-integration/tests/vectors/page.tsv`; the `seeded…` ones are the heavy ones |
| `graph-heavy` | four cases of Graphing's exact tier in `cases.json`. The app does not use that tier yet, so there is no typed group |

- **Equation and Integration run through the modules the app ships.** `rezanova-bench` runs the rest.
- **`problems.json`** names the problems left out because one run takes more than 5 seconds in Chromium. A `null` time means it was still running after 15 seconds. Run `--scan` after adding problems.
- **`answers.txt`** pins the answers of `cases.json`, checked natively with 64-bit and 32-bit digits (`rezanova-bench`'s tests).
