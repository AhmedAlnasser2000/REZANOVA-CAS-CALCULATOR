# NUMERICS N2: the reviews of Graphing and Integration

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live

Both answers came through the owner on 2026-12-24, on the draft at `c1c1268a`.

## Graphing: fits, with two additions (both taken)

1. **`log2_high` of a ball that is exactly 0 returns `None`,** meaning "this number is 0". Its polynomials often have zero coefficients.
2. **Long sums read their lists in place:** from one array, with a start index and a step that may be negative; both lists may come from the same array; an empty list returns the start rounded to p.

- **Long sums are enough until N3.** Coefficient i of a Graeffe step is (−1)^i·Pᵢ² + 2·Σ (−1)^j·Pⱼ·P₂ᵢ₋ⱼ over j < i. Even and odd j go in two calls, with steps +2 and −2; the start is the middle term halved, and the result is doubled. **Checked:** right for all 306 coefficients tried, and at most 218 products in one call at degree 870 (it says about 220).
- **log₂:** for the smallest and the largest size of a ball. q = 3 for the hull, 8 for a bound of log₂(4·degree), and up to about 56 (degree 870) or 71 (degree 10,000) for cut points, which are exact numbers. It asks for at least 128.
- **No "no information" ball,** no x², |x| or overlap now. Its exponents stay near 2^40.
- Fine as they are: rounding to nearest, one charge for a long sum, the same answers with both digit sizes.

## Integration: fine

- **Two lists are right.** For LDLᵀ it stores W = L·D once, so every sum is G − Σ W·L.
- **All partial sums of a long sum of `Rounded`** in one pass, each within §5's bound with E over the whole list. **Checked:** 65,321 partial sums, none outside the bound. For L² the first term is |b|², the largest one up to rounding, so the paper's error model holds for each of them.
- **The long sum's error model is enough.** L² only proposes; a certificate checks its result. For balls it relies on the exact sum lying inside.
- **The review's advice** (factor in `Rounded`, certify at the end) is decided after N2, once it has read the papers.
- Nothing is urgent: G2b runs on the exact path. Its largest lattice has 69 rows, which is the range of about 140 bits.
