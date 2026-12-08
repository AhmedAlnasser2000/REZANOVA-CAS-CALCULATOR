# Completion report — W0A-6 SIGNREFINE1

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
- attribution_basis: live

## Outcome

- **Built:** Abbott's quadratic interval refinement replaces bisection in `refine_real`, which `sign_at_point` uses to narrow algebraic coordinates (`crates/rezanova-equation/src/refine.rs`). It is the default; bisection stays as `Refinement::Bisection`, the reference and the measurement baseline.
- **Exact:** an interval is only replaced by a part across which the polynomial changes sign, so every result isolates the same root. The spike's outputs stay byte-identical to TypeScript's.
- **Fast:**
  - The CAD exact-zero cases: 13.6×, 43.2× and 84.0× of TypeScript on Chromium, and 26.5×, 81.1× and 152.3× on Node. They were 0.67–1.20×.
  - Natively, QIR is 7.8–76× faster than bisection on them, and the ordinary cases are unchanged.
- **The exact-zero test** (owner: measure first) is not needed, so it was not built.
- **TypeScript** is unchanged by decision; its bisection remains the referee.

## Not done here

- **QIR in TypeScript:** it would speed up the live app's zero cases until W0C retires that engine. The owner chose Rust only.
- **A wider rework of the zero path:** interval Horner with directed rounding, or a better precision schedule. Not needed now.
- **S₅ factorization** stays near parity, as after BIGINT3. It is Hensel lifting, not refinement.
