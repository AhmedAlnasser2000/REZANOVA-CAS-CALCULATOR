# Independent review of BIGINT9 part A

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- contributors: none
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live

A reader without this session's reasoning reviewed the branch on 2026-12-24, first at `1278b98a`, then again at `43343e4c`. **No defect was found in the code.** Three gaps in the tests, all closed the same evening:

| # | Gap | What was done |
|---|---|---|
| 1 | No test noticed when `charge_sum` ran in a context that had already stopped | One test in each engine |
| 2 | The test of `is_even` took its expected value from `is_odd`, which is defined by `is_even` | It reads the lowest bit now |
| 3 | A comment said "the functions as they were before"; most referees are the general path, and one gcd referee ends in the new code | The comment says so; the gcd of two words has the real old one |

Each of the mistakes that had slipped through fails a test now.

**What the reviewer compared,** `main` and the branch in one program, with no difference:

| What | Amount |
|---|---|
| `BigInt` operations on random and edge numbers | 1.6 million pairs with 64-bit digits, 4 million with 32-bit digits |
| Chains of fraction operations in both engines, with tight and unlimited budgets, going on after a stop, nested caps | 600,000 rounds |
| Whole Integration page requests, byte for byte | 13,414 runs, 13,080 at random or nearly exact limits |
| Whole Equation requests, byte for byte | 10,028 runs, 8,592 limited |

The reviewer also derived every fixed sum by hand from the steps and `cost.rs`. All are right, the smallest `i64` included.

**Not checked by the reviewer:** WebAssembly, speed, the Lean proofs, and the slow recorded suites. The replay in the SIMD build passed here; CI runs the rest.
