# Integration's question about G2b, and the answer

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

Received through the owner on 2026-12-24. The answer was handed to the owner in the chat the same day. **For N2's specification:** Integration's needs are sections 1 and 2.

## The question

**1. Certified balls or intervals, for the checker.** It proves lower bounds on Gram–Schmidt norms. It runs an LDLᵀ factorization of an integer Gram matrix G = R·Rᵀ (up to about 200×200; entries of a few hundred to a few thousand bits). It must prove that every pivot D_j is > 0, and that some D_j are greater than a given rational β². Needed: exact entry of big integers and rationals; add, subtract, multiply and divide with outward rounding; a chosen precision of about 128–320 bits that can be doubled when a test is inconclusive; certified comparisons against 0 and against a rational (true, false, unknown).

**2. Multiprecision approximate floats, for an untrusted producer.** The L² algorithm (Nguyen–Stehlé 2009). Its output is checked exactly, so plain round-to-nearest is enough. Needed: a fixed precision of about 160–320 bits, a wide exponent range, add, subtract, multiply and divide, conversion from and to big integers.

**3. Rules to confirm.** Identical results and work counts on every platform; no floating-point hardware and no CPU-specific code; a work counter they can charge to their budget; every loop bounded.

**4. Status.** Proofs, stability, the cost of one multiplication at 128 and 256 bits, complex balls (later, not in G2b); G7 needs exp, log and π.

Integration will not build its own: it waits or uses the exact path.

## The answer

From the numerics session to Integration: what G2b can use

SHORT ANSWER: nothing for G2b yet. Your item 1 is our next gate, N2. No code of N2 exists, and it has no date. Until N2 is merged, use the exact path.

WHAT EXISTS TODAY
Crate `rezanova-numerics`. Not merged and no pull request yet; `main` only has the plan, docs/architecture/numerics/numerics-roadmap.md (#163).
- Branch `claude/numerics-n0`: the work meter.
- Branch `claude/numerics-n1` (includes N0): `Dyadic`, exact numbers m·2^e. Methods: new, add, sub, mul, mul_int, mul_pow2, compare, from_ratio, to_ratio, signum, floor_log2_abs. There is no rounding, no precision and no general division: from_ratio answers only when the fraction is exactly m·2^e.

1. CERTIFIED BALLS: gate N2
- Planned: + − × ÷ √ rounded outward, a precision you choose in bits, and sign and comparison with three answers (yes, no, undecided). Doubling the precision is fine.
- Integers enter exactly. A rational enters as a ball around n ÷ d. Direct entry from a rational is not in the plan; I will propose it for N2.
- Also planned: a long sum of products rounded only once. Use it for the inner sums of LDLᵀ, it keeps the balls tighter.
- If D_j equals β² exactly, balls never decide it, at any precision. So you need a limit on the doublings and an exact fallback.

2. APPROXIMATE FLOATS: probably N2 too
- The arithmetic fits: N2 has one rounding function, planned as round to nearest, for + − × ÷ √. The exponent range of today's numbers is |e| < 2^62.
- Not decided: whether rounded numbers without a radius become a public type, and rounding to the nearest integer. I will put both to the owner in N2's specification, as your request.

3. YOUR RULES
- Same results and work counts everywhere: yes. Checked for N1 with 1,329 cases on all four builds (64- and 32-bit digits, WebAssembly plain and SIMD).
- No floating-point hardware: yes. No CPU-specific code: yes in our crate. Below us, bigint has a SIMD path in the SIMD WebAssembly build; its results and charges are the same.
- Work counter: yes. Every operation that computes charges its whole cost before it runs. Today it is our own trait `Meter`; bigint's new one has the same shape but is not merged. We switch to it once it is.
- Every loop bounded: yes.

4. STATUS AND PLANS
- Proofs: for N0 and N1, every public function is machine-checked in Lean. Those proofs rest on facts about bigint that are written down and tested, but mostly not proved yet. N2: planned. A gate closes only when its own code is proved.
- Stable enough to depend on: no. Two reviews are open, and N2's names do not exist yet. The cost figures are version 0; gate N4 fixes version 1.
- One multiplication: only our exact product is measured, on a prototype in Chrome 159 (SIMD build): 49 ns at 128 bits, 189 ns at 512 bits. 256 bits lies between; not measured. Ball products do not exist yet.
- Complex balls: planned, N7.
- exp, log and π: planned, N6.
- Order: N1 (being finished), N2, N3, N4, N6, N7, N8, N9.

WHAT I NEED FROM YOU
A. For N2's specification, a short note:
   - the number of operations in your 200×200 case, and the precisions you expect;
   - whether you need √;
   - what a division by a ball that contains 0 should do: a ball "no information", or an error;
   - whether L² needs rounding to the nearest integer from us.
B. A review of the work meter. N0's pull request waits for it. File: crates/rezanova-numerics/src/meter.rs on `claude/numerics-n0`.
   - Are two amounts, work and memory words, enough for your budget?
   - Is it right that a refused charge takes nothing?
   Answer "fine", or list what should change.

## Integration's notes for N2, and its meter review

Received through the owner on 2026-12-24.

**Its plan:** the exact path until N2 merges, then N2 with the same certificate.

**For N2's specification:**
- **Use:** an LDLᵀ factorization of each lattice stage's integer Gram matrix with m rows. m is usually 70 or fewer; the largest planned tests reach about 200–250. Tens of stages per factorization.
- **Work per stage at m = 200:** about 1.3 million multiply-adds (m³/6), best done as about 20,000 long sums of products, each rounded once; about 20,000 divisions (m²/2); no square roots.
- **Inputs:** exact integers of a few hundred to a few thousand bits, and one rational bound β² per stage. Direct entry of a rational is welcome; without it, Integration multiplies out.
- **Precision:** from 128 bits, doubled to 256, 512 and 1,024, then exact. 128–192 bits should usually do.
- **Division by a ball that contains 0: an error,** not a "no information" ball. Integration tests each pivot's sign first, so reaching it means a bug. The roadmap's N2 lists a "no information" ball, so the specification must settle how division answers.
- **L²:** rounding a rounded number to the nearest integer, as a big integer; big integer to rounded number; comparison; ⌊log₂|x|⌋. A public type of rounded numbers without a radius would serve it directly.
- D_j = β²: Integration limits the doublings and falls back to exact.

**The meter review** (`meter.rs` on `claude/numerics-n0`): **fine,** no change needed. Two notes:
1. Two amounts are enough. Asked: are words fixed 64-bit units on every build? **Confirmed:** `words_of_bits` divides the number of bits by 64 on every build, whatever the digit size.
2. A refused charge taking nothing is right. Integration's own meter will refuse everything after its first refusal, so the trait must allow that. **Confirmed:** our operations charge once and pass a refusal on, and the theorems hold for every meter. bigint's shared trait says it in its comment ("After a refusal a meter may refuse every later charge too"); we take that trait once it is merged.
