# Verification summary — W2a the factoring base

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

The workspace-scoped policy (AGENTS.md, #101) decided what ran: Equation's crates and their dependents for Rust, Vitest's impact selection for TypeScript, and never Integration's tests.

## Rust (`npm run test:rust-core`, scoped: `rezanova-equation`, `rezanova-equation-wasm`, `rezanova-spike`)

All 23 steps passed on `819f6fef` (14/n; the later commits are records, and main's merge touches only Graphing, Integration and a runner script):
- the scope and policy tests, the Rust policy, the toolchain, `cargo fmt --check`;
- clippy with `-D warnings`: 64-bit and 32-bit digits (all targets), wasm32, wasm32 SIMD; and with the `profile` feature;
- unit tests with each digit size (the Equation crate: 308 passed, 2 ignored);
- the vectors lane with the benchmark, each digit size: the base, polynomial and responses work pins as re-pinned, every referee check, and the benchmark's 347 grades;
- both WebAssembly builds (plain and SIMD), the spike's parity, the Equation module's product exports, and its harness parity:

  | Vectors | Exact | By meaning | Work, allocation, digest |
  | --- | --- | --- | --- |
  | Base | 16,261 | 7 | 599,495,158 · 138,483,999 · `8595392203bc9ec2`, as native |
  | Polynomial | 531 | 1 | 23,601,759 · 15,747,793 · `56baa5c36e77aff3`, as native |
  | Responses | 5,693 | 2 | 91,189,800,136 · 1,561,305,593 · `e8ee76a12158cd4b`, as native |
  | Routes | 2,904 | 0 | as native |

  The memory stop and the crash are typed as expected, in both builds.

## Every recorded answer unchanged

- **Each of the 23,018 recorded vectors,** run once on main (`61c226d1`) and once on the branch, gives byte-for-byte the same output (a scratch test, not committed, compared each vector's output digest, work and allocation).
- **The referee checks pass:** the base layers, the routes, the polynomial decisions and the responses.
- **Work fell on 4,112 vectors** and rose by 12–16 units on 53. The three work pins were re-pinned with the user's approval (specification §4.4).

## TypeScript and repository checks

- **`npm run test:affected`** selected 5 unit test files and no UI test files. Integration's `src/lib/calculus/new-integration/runtime.test.ts` was not run (the standing rule). The other 4 pass (15 tests).
- **Memory protocol, file sizes and CI-gate alignment:** pass.
- **The benchmark files:** 347 cases valid; the stored requests equal the page's reading (`requests.ts --check`).

## The Equation checks CI's e2e-linux runs

- **`npm run test:equation-benchmark`:** 347 cases valid; requests read as stored; both WebAssembly builds (plain and SIMD) grade the 270 per-PR cases with 0 differences from the pinned grades, the three W2a cases included.
- **`npm run test:equation-engine`:** the 5,695 responses through fresh workers in Chromium, with the build choice, previews, the memory stop, the crash and Stop: passed (2.2 min).

## Visual evidence (Playwright, AGENTS.md's visual-output rule)

The three W2a benchmark cases on the real Equation page: production build, `vite preview`, Chromium at 1280 × 900, each row typed through the page's math field and solved with the page's limits. A scratch spec was used, not committed; the screenshots are in `screenshots/` here.

| Case | What the page shows | Browser time |
| --- | --- | --- |
| x¹²⁰ − 1 = 0 | The answer x = −1, x = 1, "Verified exactly", the conditions, Copy LaTeX and Copy text | 0.4 s (183 ms, 13,023,642 work units shown) |
| S₅·S₃ = 0 | The 40 roots, each "x ≈ v, the k-th smallest real root of" its irreducible factor (S₅ of degree 32 or S₃ of degree 8) | 4.5 s |
| S₆(x) = 0 | "Equation could not be solved: Canonical result rejected: Canonical result exceeds the 10000 node limit." (the open question) | 5.0 s |

- **Readability:** nothing overlaps.
- **S₅·S₃'s lines are wider than the card:** each line of the answer scrolls horizontally on its own (`overflow-x: auto`; about 3,300 px of content in a 760 px box). Nothing is clipped, but a degree-32 polynomial needs scrolling to read. This is existing display behaviour, recorded for the presentation waves, not W2a's.
- **S₆'s error card** renders as the page renders every rejected result; its wording is technical (the node-limit open question).

## Mutations

| Mutation | Result |
| --- | --- |
| Lovász's condition weakened (swap only when it fails by a factor 4) | 2 LLL property tests fail |
| The cut's bound without the columns' part | 5 van Hoeij and large-path tests fail (before the test budget: some looped until stopped) |
| A partition accepted without exact division | 4 van Hoeij and large-path tests fail |
| The threshold set to 0 (in a separate worktree) | The polynomial work pin fails (23,601,759 → 30,331,433); the referee check still passes, so every answer is unchanged |
| L²'s precision at 8 bits | The larger knapsack lattice and the precision test fail (before the test budget: it hung) |
| L²'s precision at 16 bits | Only the precision test fails: the exact check still finds the larger lattice reduced. Precision affects speed and termination, never an answer |

Every mutation was restored and the tree checked clean after each.

## Not run

- Integration's lanes and test files, Notebook, the crusher cases (standing rules).
- The parked slow runs, except L430 over ℂ's approved profile.
- The full suites: they run once, in the pull request's CI.
