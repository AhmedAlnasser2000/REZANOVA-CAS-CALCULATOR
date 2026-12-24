# BIGINT9: short cuts for trivial numbers, and the standard functions (draft plan)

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

Status: **draft.** The owner decided the scope (§3). An outside review by Gemini comes next (`gemini-review-handoff.md`), then the final plan for approval. Nothing is built. Kind: `backend`; additive public interface of `rezanova-bigint`, and new insides for a few existing functions with identical results.

**Goal:** make today's pages faster by not doing full work on trivial numbers, and give the crate the functions people expect of an integer type, once and tested, instead of copies in each crate.

**Who gains:** Integration's and Equation's pages (part A); the numerics session, for its gate N4 (adding in place); the primes session (random numbers); everyone who uses the published crate.

## 1. What the measurements say (`measurements.md`)

- **Most numbers are trivial.** 64 to 95% of the gcds have 0 or 1 as one number; 95% of the divisions in typed Integration are by 1. Short cuts make Integration 1.13 to 1.15× faster and Equation 1.02 to 1.04×.
- **Adding in place** is 1.9 to 3.7× faster than making a new number, but gives the engines at most 0.5%. It is for numerics.
- **Reading decimal text** is at most 0.2% of the work. Left out.

## 2. Design

### Part A: short cuts

| Operation | Short cut |
|---|---|
| gcd | 1 at once when either number is 1 or −1; short numbers go straight to the word method. To be measured: one division first when their sizes differ much, as GMP does |
| product | both numbers within 32 bits: one plain 64-bit product; one number is 1 or −1: copy, with the sign |
| sum, difference | one number is 0: copy the other |
| division with remainder | by 1: copy, remainder 0; short numbers: one division, the remainder from the quotient |

Results, signatures and cost figures stay. The functions in `nat/`, which the numerics session proves, are not touched.

### Part B: the functions

| Group | Functions |
|---|---|
| Arithmetic | `lcm` (never negative; 0 when either is 0); `+=`, `-=`, `*=`, `/=`, `%=`; `add_shl` and `sub_shl` (± b·2ᵏ in place); an owned operand gives its memory to the result; `Sum` and `Product` |
| Conversions | `From` for the missing integer types and `bool`; `TryFrom` back to every integer type, with an error type |
| Bits | `&`, `\|`, `^`, `!` as on endless two's complement, like JavaScript's BigInt; `<<` and `>>`; `bit(k)`; `low_bits(k)`, the value modulo 2ᵏ; `count_ones`; `is_power_of_two` |
| Bases | Text in any base from 2 to 36, both ways; `{:x}`, `{:X}`, `{:o}`, `{:b}` with a minus sign for negative numbers |
| Hashing | `Hash` over the sign and the 64-bit words, so that it is the same with either digit size |
| Random | `random_below(bound, next)` and `random_bits(bits, next)`, where the caller gives the source of 64-bit words. Which words are taken, and the result, are fixed for good |

- **`cost.rs`:** new functions get figures of their own, so that a budget can cover them. Existing figures stay.
- **The engines are not switched over** in this gate. Their sessions use `lcm` and `+=` when they work on those places; the gain there is tidiness, not speed.

## 3. Decisions

| # | Decision | Answer |
|---|---|---|
| D1 | The short cuts | **Part A of this gate** (owner, 2026-12-24) |
| D2 | Which functions | **All on the list but faster decimal reading** (owner, 2026-12-24) |
| D3 | May the inside of public functions change, with identical results? | **Yes, as a standing rule** (owner, 2026-12-24; `AGENTS.md`) |
| D4 | Room left in a number that grows in place | proposal: never shrink; asked in the review |
| D5 | How random numbers are drawn from words | proposal: draw as many bits as the bound less 1 has, lowest word first, and draw again if too large; asked in the review |
| D6 | Hexadecimal of negative numbers: minus sign, or two's complement | proposal: minus sign |

## 4. Tasks

1. **Part A,** tests first: the old functions stay in the tests as referees; every pair from a set of edge values (0, ±1, ±2, around 2^31, 2^32, 2^63, 2^64, long numbers). Then the instruction count and the core benchmark on all 630 problems.
2. **Part B,** group by group, each with its tests first: against plain references natively on both digit sizes, and against JavaScript's BigInt in both WebAssembly builds.
3. **Random numbers and hashes:** recorded values that must never change.
4. **Deliberate mistakes,** each of which must fail a test.
5. **Examples in the documentation** of every new function, a README and changelog entry, and a decision with the owner about the published version.
6. **Reviews:** an independent reader; the numerics, primes, Equation, Graphing and Integration sessions for the interface.

## 5. It passes when

- part A: every answer of the core benchmark is identical; no problem needs more than 0.5% more instructions; typed Integration needs at least 10% fewer; the timing of every group is at least level;
- part B: adding in place is at least 1.5× faster than making a new number from 128 bits up;
- the app's modules grow by no more than 1 KB;
- all checks are green.

If one is missed, I stop and bring the numbers.

## 6. Risks

- **The crate is published.** New public functions cannot be taken back lightly, so names and meanings follow Rust's own integers where they exist.
- **More `From` types can make a literal ambiguous** in someone's code. All crates here are compiled as the check.
- **Proofs.** The numerics session was told that `BigInt`'s operators change here and that `nat/` does not.
