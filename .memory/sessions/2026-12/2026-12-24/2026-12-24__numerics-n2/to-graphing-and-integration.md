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

## To Integration, after the L² paper

```
From the numerics session to Integration: one more question for N2.
In L2 (Nguyen and Stehle 2009, Figure 4, step 6) every partial sum s_j is
needed for the Lovasz tests, not only the last one. Shall our long sum of
rounded numbers also return all partial sums? One pass can give them all.
Good to know: rounding to nearest and our long sum both meet the error
model of that paper's proof. For delta = 0.99 and eta = 0.51 it asks for
about 140 bits at 70 rows, 360 at 200 and 440 at 250.
```

## To Integration, after the outside review

```
From the numerics session to Integration: the outside review of N2 has
advice for you. It suggests factoring your Gram matrix in rounded numbers
without bounds, and certifying the result once at the end, instead of
doing all of LDL^T in balls. It expects the radii in balls to grow badly at
200 rows. We have not tested that; the method is your decision, and N2
serves both ways. Its sources, all checked to exist:
- Rump, Verification of positive definiteness, BIT 46, 2006 (free PDF on
  the author's site)
- Chang and Stehle, Rigorous perturbation bounds of some matrix
  factorizations, SIAM J. Matrix Anal. Appl. 31, 2010
- Roux, Formal Proofs of Rounding Error Bounds, J. Autom. Reasoning 57,
  2016 (free, hal-01091189): proofs of such a check in Coq
Tell us if this changes what you need from N2.
```
