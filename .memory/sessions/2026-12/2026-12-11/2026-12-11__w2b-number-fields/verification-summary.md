# Verification summary — W2b number fields

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-5
- verified_by_agent_family: opus-5.5
- committed_by_agent: claude
- committed_by_agent_model: claude-opus-5-5
- committed_by_agent_family: opus-5.5
- attribution_basis: live

The workspace-scoped policy (AGENTS.md) decided what ran: Equation's crates and their dependents for Rust, Vitest's impact selection for TypeScript, and never Integration's tests. Gates are labelled **backend** (the engine and its checks) or **ui** (the page in a browser).

## Rust (backend; `npm run test:rust-core`, scoped: `rezanova-equation`, `rezanova-equation-wasm`, `rezanova-spike`)

All 23 steps passed on `d43ff92a` (the merge of main, #105 and #106, into 6/n):
- the scope and policy tests, the Rust policy, the toolchain, `cargo fmt --check`;
- clippy with `-D warnings`: 64-bit and 32-bit digits (all targets), wasm32, wasm32 SIMD;
- unit tests with each digit size (the Equation crate: 327 passed, 2 ignored);
- the vectors lane with the benchmark, each digit size: the base, polynomial and responses work pins as re-pinned (decision 19), every referee check, and the benchmark's grades;
- both WebAssembly builds (plain and SIMD), the spike's parity, the Equation module's product exports, and its harness parity:

  | Vectors | Exact | By meaning | Work, allocation, digest |
  | --- | --- | --- | --- |
  | Base | 16,261 | 7 | 599,495,158 · 138,483,999 · `8595392203bc9ec2`, as native |
  | Polynomial | 531 | 1 | 23,482,619 · 15,780,483 · `f9638880963497e7`, as native |
  | Responses | 5,693 | 2 | 91,057,814,628 · 1,520,995,638 · `d957d7baa3b386b5`, as native |
  | Routes | 2,904 | 0 | as native |

  The memory stop and the crash are typed as expected, in both builds.

**7/n changes only tests** (two new, one tightened, one renamed; the library's only change is the `#[cfg(test)]` line that includes the new test file). The steps a test-only change can affect were run again on it, and pass:
- `cargo fmt --check`;
- clippy with `-D warnings`: 64-bit and 32-bit digits (all targets), and with the `profile` feature;
- unit tests with each digit size: 329 passed, 2 ignored.

The vectors lane runs only ignored unit tests, and the WebAssembly builds compile no tests, so neither changes.

## Every recorded answer unchanged (backend)

- **Each of the 23,018 recorded vectors,** run on main (`acbce604`) and on the branch, gives byte-for-byte the same output: with Trager's method, with the relative van Hoeij forced, and with the default (a scratch test, not committed, compared each vector's output digest, work and allocation). This is also mutation 6 below (the method forced to each side).
- **Work** fell to 23,482,619 (polynomial) and 91,057,814,628 (responses); the base is unchanged. Re-pinned with the user's approval (decision 19).

## TypeScript and repository checks (backend)

- **`npm run test:affected`** selected 5 unit test files and no UI test files. Integration's `src/lib/calculus/new-integration/runtime.test.ts` was not run (the standing rule). The other 4 pass (15 tests), after the runner's three module builds.
- **Memory protocol, file sizes and CI-gate alignment:** pass.

## The Equation checks CI's e2e-linux runs

- **`npm run test:equation-benchmark`** (backend): 349 cases valid; the stored requests read as stored; both WebAssembly builds (plain and SIMD) grade the 272 per-PR cases with 0 differences from the pinned grades, w2-numfield-004 and w2-numfield-005 included.
- **`npm run test:equation-engine`** (ui): the 5,695 responses through fresh workers in Chromium, with the build choice, previews, the memory stop, the crash and Stop: passed (2.4 min).

## Visual evidence (ui; Playwright, AGENTS.md's visual-output rule)

The three number-field benchmark cases on the real Equation page: production build, `vite preview`, Chromium at 1280 × 900, each row typed through the page's math field and solved with the page's limits. A scratch spec was used, not committed. The screenshots are in `screenshots/` here; they stay PNG, as the owner's choice for evidence pictures allows (AGENTS.md's image policy, #106).

| Case | Domain | What the page shows | Browser time |
| --- | --- | --- | --- |
| x² − (√2 + √3)x + √6 = 0 (w2-numfield-002) | Real | x = √2 ≈ 1.414214, x = √3 ≈ 1.732051, "Verified exactly" | 0.3 s (135 ms, 673,162 work units) |
| x² − (√2 + √3)x + √6 = 0 (w2-numfield-004) | Complex | x = √2, x = √3, "Verified exactly" | 0.2 s (109 ms, 668,298 work units) |
| x² − (1 + √2)x + √2 = 0 (w2-numfield-005) | Real | x = 1, x = √2 ≈ 1.414214, "Verified exactly" | 0.3 s (96 ms, 253,199 work units) |

Nothing overlaps or is clipped; the conditions, Copy LaTeX and Copy text are shown as on every answer.

## Mutations (backend)

Each was applied in a separate worktree, and the Equation crate's unit tests were run on their finite budgets:

| Mutation | Result |
| --- | --- |
| 1. Trager accepting a shift whose norm is not square-free | Caught: at least six number-field factoring tests fail (Dedekind's field, the golden ratio, a non-integral generator, Swinnerton-Dyer S₃, x⁴ − 10x² + 1, Φ₅; the runner printed six names) |
| 2. Euclid's gcd in K[y] stopping one step early | Caught: at least six fail (the same fields, the irreducible cases, Φ₈(y + θ)) |
| 3. The relative van Hoeij's CLDs without M′(θ′) (the review's C1) | **Survived at first.** Over ℚ(√5) the index [O_K : ℤ[√5]] is 2, so twice each true vector is still short and the cut's slack keeps it. A test was added: over ℚ(θ) with θ = 1000·√5 (index 2000) the mutated method calls Φ₁₅ irreducible while Trager finds its two quartics. Now caught by `phi15_over_a_generator_of_large_index_needs_the_multiplier` |
| 4. A partition accepted without exact division in K[y] | **Survived at first.** The lattice's precision already exceeds the rebuild bound, so on the stress set it offers only true partitions. A test was added that offers the proof step all 15 partitions of Φ₁₅'s four modular factors over ℚ(√5): only the true one and the whole are proved. Now caught by `only_the_true_partition_and_the_whole_are_proved` |
| 5. The primitive element without its square-free check | Caught by `a_first_multiplier_that_is_not_primitive`, **at first by running out of memory** (the kernel killed the test process): isolating the roots of a square never separates its double roots. That test now runs on a finite budget (10⁹ work, 10⁸ allocation; the primitive element uses about 2·10⁵ of each) and stops with "stopped: allocation" in 2.2 s |
| 6. The method forced to each side | Every recorded output identical with either method (above) |

The test named `phi5_over_sqrt5_needs_the_lattice_and_the_multiplier` did not do what its name said: the prime chosen splits Φ₅ into its two true quadratics, so the singleton sweep finds them without the lattice. It is renamed `phi5_over_sqrt5_rebuilds_factors_outside_z_theta`, which is what it tests.

Every mutation was restored and the trees checked clean after each.

## Not run

- Integration's lanes and test files, Notebook, the crusher cases (standing rules).
- The parked slow runs. One ran by accident during 6/n: a name filter (`outputs`) matched `slow_response_outputs_are_the_same_everywhere`, which failed on work because its pin predates W2a's cache. It was not run again and stays parked for SLOWRUNS1.
- The full suites: they run once, in the pull request's CI.
