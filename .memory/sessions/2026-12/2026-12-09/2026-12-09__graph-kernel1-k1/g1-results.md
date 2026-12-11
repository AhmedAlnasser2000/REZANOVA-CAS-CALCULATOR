# G1 results — crates and wiring

## Attribution

- primary_agent: claude
- primary_agent_model: claude-fable-5-2
- primary_agent_family: fable-5.2
- recorded_by_agent: claude
- recorded_by_agent_model: claude-fable-5-2
- recorded_by_agent_family: fable-5.2
- verified_by_agent: claude
- verified_by_agent_model: claude-fable-5-2
- verified_by_agent_family: fable-5.2
- attribution_basis: live

## What exists now

| Thing | State |
| --- | --- |
| `crates/rezanova-graph` | builds natively and for WebAssembly; three documented, empty modules; depends on `rezanova-bigint` only |
| `crates/rezanova-graph-wasm` | builds to a WebAssembly module in both builds; exports `rg_version` |
| The float rule | enforced: clippy refuses the forbidden methods in both crates; the policy refuses a changed list, a `std::` path in the kernel and a toolchain other than the lists' |
| The module rule | enforced by its own step of `npm run test:rust-core` |

## The float methods of Rust 1.100.1

- Documented methods of `f64`: 81 (and 4 associated functions).
- Existing only with the standard library: 37. Allowed: `sqrt`, `floor`, `ceil`, `trunc`, `round_ties_even`. Forbidden: `abs_sub`, `acos`, `acosh`, `asin`, `asinh`, `atan`, `atan2`, `atanh`, `cbrt`, `cos`, `cosh`, `div_euclid`, `exp`, `exp2`, `exp_m1`, `fract`, `hypot`, `ln`, `ln_1p`, `log`, `log10`, `log2`, `mul_add`, `powf`, `powi`, `rem_euclid`, `round`, `sin`, `sin_cos`, `sinh`, `tan`, `tanh`.
- Unstable, forbidden as well: `erf`, `erfc`, `gamma`, `ln_gamma`.
- Of the core library, forbidden because the documentation leaves the result open: `min`, `max` ("either input may be returned non-deterministically" for `+0.0` and `-0.0`), `algebraic_add`, `algebraic_sub`, `algebraic_mul`, `algebraic_div`, `algebraic_rem` ("allows optimizations based on algebraic rules").
- The same lists for `f32`.

## Planted violations

Thirteen, in the real crates, one at a time; each is caught, and the tree without them passes (`verification-summary.md`).

## Gains over TypeScript

None yet: G1 computes nothing. It makes the later gates' guarantees checkable: no function whose result differs between machines can enter the kernel unnoticed.
