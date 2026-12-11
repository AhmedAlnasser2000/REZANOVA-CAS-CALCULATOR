# W2b: the number-field methods, measured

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

Date: 2026-12-11. The table is `measure-report.md` beside this file, written by `tests/number_field_measure.rs` (optimised, 64-bit digits, the page's budget 2·10¹⁰). The run after the change is `profile-after-report.md`, with Trager's method in the tower; the per-vector work below uses the default the user chose.

## The stress set

- **The polynomials:**
  - x⁴ − 10x² + 1 over ℚ(√2);
  - S₃ and S₄ over ℚ(√2), ℚ(√2 + √3) and ℚ(√2 + √3 + √5);
  - Φₙ(y + θ) for n ∈ {8, 12, 15, 20, 24, 30} over ℚ(√2), ℚ(∛3), ℚ(ζ₅) and ℚ(ζ₇), after Belabas 2004 §3.11.2;
  - (y − θ)(y + θ) over ℚ(2^(1/16)), after Belabas §3.11.3.
- **Agreement:** both methods (and L²) give the same factor degrees on every one; the unit tests check the factors themselves.
- **The relative van Hoeij** is faster on 24 of 31, by up to 636 times (S₄ over ℚ(√2, √3, √5): 7.1·10⁶ units, 0.06 s, against 4.5·10⁹ units, 8.3 s).
- **Trager** is faster on Φ₈ and Φ₁₂ over ℚ(√2) and ℚ(ζ₇), and on (y − θ)(y + θ) over ℚ(2^(1/16)): small polynomials over larger fields.
- **L²** inside the relative van Hoeij: 52.1M units against 53.5M for the exact LLL over the set, better on 10 of 31, about the same time.

## The recorded runs (per vector, against main at `acbce604`)

| Default | Outputs differing | Polynomial work | Responses work |
| --- | --- | --- | --- |
| main | — | 23,601,759 | 91,189,800,136 |
| Trager | 0 | 23,632,884 | 91,069,018,312 |
| Relative van Hoeij (chosen, decision 18) | 0 | 23,482,619 | 91,057,814,628 |

Base is unchanged (599,495,158). With Trager, 346 response vectors and 21 polynomial vectors change work: 238 lower by 129.5M units and 129 higher by 8.8M, the largest rise 0.23M.

## User decisions (2026-12-11)

18. The relative van Hoeij is the default.
19. Re-pin.
20. The benchmark cases are added (two new; the first was already w2-numfield-002).
21. L² stays off by default.
