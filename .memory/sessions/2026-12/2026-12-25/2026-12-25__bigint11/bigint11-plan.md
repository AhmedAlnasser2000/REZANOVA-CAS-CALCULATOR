# BIGINT11: modular products that stay in their form, and division (plan, draft 1)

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

**Status: a draft. Nothing is approved for building.** Requests: `requests.md`. Sources: `sources.md`.

## 1. What and why

- **Part A, for the primes session, now.** Its prime tests are long chains of products modulo one odd number. Today every `MontgomeryCtx::mod_mul` brings both numbers into Montgomery form, multiplies, and brings the result back; each step asks for memory. At 1,000 digits one product costs 3.5 times what it costs inside `mod_pow` (its measurement).
- **Part B, for the numerics session, before its gate N4.** It divides in its current gate and wants to prove that code. It also throws the remainder away after asking whether it is 0.
- **Equation and Integration gain little.** Integration uses `mod_pow` in four places, nobody uses `mod_mul`; an earlier division with half the allocations gave the engines 0.98 to 1.007×.

Two pull requests, A first (owner, 2026-12-25).

## 2. Part A: the interface

One new type, `Residue`, a number modulo the modulus of its context, always fully reduced. Everything else is a method of the existing `MontgomeryCtx`.

| Function | Notes |
|---|---|
| `enter(&BigInt) -> Residue`, `leave(&Residue) -> BigInt` | any integer goes in, also a negative one; 0 to m − 1 comes out |
| `zero()`, `one()`, `minus_one()` | |
| `is_zero`, `is_one`, `is_minus_one`, `==` | without leaving the form |
| `mul_into(out, a, b, scratch)`, `square_into(out, a, scratch)` | no memory is asked for once `out` and `scratch` have been used |
| `mul_assign(x, b, scratch)`, `square_assign(x, scratch)` | the same for `x = x·b`, which Rust's borrowing rules do not allow with `mul_into` |
| `add_into`, `sub_into`, `neg_into`, `double_into` | |
| `mul_small_into(out, a, k: i64, scratch)` | for Lucas parameters and curve constants |
| `pow_into(out, base, e: &BigInt, scratch)`, `pow_u64_into` | base and result in the form; a negative exponent is refused |
| `pow2(e: &BigInt) -> Residue` | 2^e by squaring and doubling, for base-2 tests |
| `invert(a) -> Result<Residue, BigInt>` | the error is gcd(a, m), which is what a factoring method looks for |
| `Residue::clone_from` | reuses memory |

- **Halving is left out:** the primes session no longer needs it, and doubling's inverse can be added later.
- **The form itself stays hidden.** Which power of 2 is used, and into how many bits per digit the number is cut, may differ between builds. So `Residue` has no `Hash`, no byte output, and its `Debug` prints no digits.
- **Two contexts:** a residue belongs to its context. Debug builds check it; release builds do not, and the documentation says so.
- **`mod_mul` and `mod_pow` keep their results** and use the same new code inside (standing rule in `AGENTS.md`: the inside may change when every result stays identical).

**Cost figures,** from bit lengths only, one for each operation: to and from the form, product, square, add (also subtract, negate, double), `mul_small`, power, base-2 power, inverse. Existing figures stay. The primes session moves to them with its own version bump.

## 3. Part A: what must be measured before the plan is final

1. **How the digits are cut in WebAssembly.** With 32-bit digits every product needs a carry; with 29 or 30 bits several products can be added first. For one fixed length this was 5 times faster (`sources.md`). Our lengths run from 128 to 33,000 bits and are only known at run time, so the gain must be measured at each length, together with the cost of converting in and out.
2. **From which length product and reduction should be separated,** so that the fast products can be used.
3. **Whether a square of its own pays.**

Natively, 64-bit digits stay as they are unless a measurement says otherwise.

## 4. Part B: division, agreed with the numerics session

- `reciprocal_word`, `div_2by1`, `reciprocal_3by2`, `div_3by2` and `submul` stay as they are; they are being proved now.
- `knuth` gets a new form on slices: one quotient digit in a function of its own, loops by index, no allocation inside. Adding the divisor back stays a loop until the proof shows that once is enough. The two test counters stay behind `#[cfg(test)]`.
- **New public function:** the quotient, and whether anything is left over, without building the remainder. Name to be agreed with numerics.
- Allocations inside the recursive division of long numbers go down, if that is measurable.
- **Not built:** exact division from the low end. Nobody asked for it.
- The new form goes to the numerics session before the review, so that it can try its proof tool.

## 5. It passes when

**Part A**
- a chain like the primes session's Lucas test is at least 4× faster than today's `mod_mul` at 300 and at 1,000 digits, natively and in Chromium;
- such a chain asks for no memory after its first step;
- `mod_pow` is slower at no measured length;
- every result equals JavaScript's BigInt in both WebAssembly builds, and the plain definition natively with both digit sizes.

**Part B**
- the numerics session's tool reads the new form;
- a quotient without remainder is faster than today's division from 64 to 2,000 bits;
- no counted problem of the engines needs more than 0.5% more instructions.

**Both:** the core benchmark passes, the modules of the app grow by no more than 1 KB, all checks are green, an independent review and the sessions' interface review find nothing open.

## 6. How it is tested

- **Against plain references:** every operation against the same calculation on `BigInt` with a remainder, and against JavaScript's BigInt.
- **Moduli that are easy to get wrong:** 3, 5, one below and above every digit border, numbers whose top digit is full or 1, all ones, and random ones to 33,000 bits. Values 0, 1, m − 1 with each.
- **Long chains** compared at every step, with buffers that held something else before.
- **Memory** counted with a counting allocator.
- **Deliberate mistakes** in every new function; each must be noticed.

## 7. Risks

- **Two ways to cut digits mean conversions.** If numbers are cut into 29 or 30 bits, entering and leaving costs more. Short chains must not become slower.
- **The gain may be smaller than in the source:** a fixed length lets a compiler unroll loops, ours cannot.
- **A residue used with the wrong modulus gives a wrong number silently in release builds.** The primes session accepts this; the documentation must say it in the first lines.
- **Proofs:** the numerics session does not need part A, so nothing there waits for it.

## 8. Steps

1. The owner decides on this plan; the Gemini handoff and the review by Fable 5.2 come first.
2. Part A: measurements (§3), interface review by primes, tests, code, checks, pull request.
3. Part B: the new form to numerics, tests, code, checks, pull request.
