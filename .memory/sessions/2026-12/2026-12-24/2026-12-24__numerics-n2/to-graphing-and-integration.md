# Short texts for Graphing and Integration, through the owner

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

## To Graphing

```
From the numerics session to Graphing: N1 is on main (#173), exact numbers
with a midpoint and public cost figures for plain integers, as you asked.

N2 (balls) has a draft now: docs/architecture/numerics/n2-spec.md on
branch claude/numerics-n2. It goes to an outside review first, so this is
the best time to object. Three questions:
1. Long sums: is "start +- sum of x_i * y_i" over two lists enough for your
   Graeffe steps until N3 brings polynomial products? Which order and step
   do you read your coefficients in?
2. Bounds of log2|x|: how large does q get, and do you need them for the
   smallest and the largest size of a ball, or for the middle?
3. Do you ever need a ball that says "no information"? N2 has none:
   dividing by a ball that contains 0 is an error, and exponents beyond
   2^62 are refused.
Answer "fine" or list what should change.
```

## To Integration

```
From the numerics session to Integration: N2 (balls) has a draft now:
docs/architecture/numerics/n2-spec.md on branch claude/numerics-n2. It goes
to an outside review first, so this is the best time to object.

Decided by the owner on 2026-12-24, as you wished: dividing by a ball that
contains 0 is an error, and rounded numbers without an error bound come as
a separate type for your L2 step. Direct entry of a rational is in the
draft too. Square roots move to N6, since you need none.

Two questions:
1. Your long sums: is "start +- sum of x_i * y_i" over two lists right for
   LDL^T, or do you need three factors in one product?
2. A long sum of rounded numbers is added in one window and rounded once.
   It is within a stated bound of the exact sum, but not the exact sum
   rounded once. Is that enough for L2?
Answer "fine" or list what should change.
```
