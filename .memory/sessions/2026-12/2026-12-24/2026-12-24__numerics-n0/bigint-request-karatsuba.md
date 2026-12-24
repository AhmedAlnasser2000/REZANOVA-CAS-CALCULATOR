# Request to the bigint session: two loops of Karatsuba

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- attribution_basis: live

Date: 2026-12-24. From the numerics session. **Sent the same day,** after the bigint session wrote that BIGINT5 is closed without being built (its branch `claude/zen-keller-ydb5is`, `951b1f22`). Needed before the numerics gate N3 closes; no hurry before that.

**What we ask.** Write two loops by index, as `add_in_place` already is. Our proof tool (Aeneas, `nightly-2026.12.24`) cannot translate them as they are: `sub_in_place`, and the subtraction in `abs_diff_into`. The results stay identical.

**Why.** The owner decided on 2026-12-24 that Karatsuba is proved before N3 closes (`docs/architecture/numerics/numerics-roadmap.md` §5, step B3).

**Answer (2026-12-24):** the bigint session measured the change at 0.99 to 1.04 times today's speed from 40 to 800 digits, so it costs nothing. It proposes to the owner to include it in BIGINT8's pull request.

**What to check first.** Speed: we have not measured these loops. If writing them by index costs time in Chrome, tell us, and we look for another form or wait for a newer tool.

**The change we tried,** on our own copy:

```diff
33c33
<     for (i, d) in out.iter_mut().enumerate() {
---
>     for i in 0..out.len() {
39c39
<         *d = r;
---
>         out[i] = r;
49c49
<     for (i, slot) in acc.iter_mut().enumerate() {
---
>     for i in 0..acc.len() {
53,54c53,54
<         let (d, br) = sub_borrow(*slot, b.get(i).copied().unwrap_or(0), borrow);
<         *slot = d;
---
>         let (d, br) = sub_borrow(acc[i], b.get(i).copied().unwrap_or(0), borrow);
>         acc[i] = d;
```

**For information.** `mul_basecase_into` and the two functions it calls are proved for both digit sizes. The CI job `proofs` checks those proofs again whenever `rezanova-bigint` changes. A change to one of the three makes the job fail until its proof is repaired; the numerics session does that, so please tell it.
