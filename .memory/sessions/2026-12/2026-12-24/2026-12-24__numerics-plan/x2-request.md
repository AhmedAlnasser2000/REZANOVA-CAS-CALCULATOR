# Graphing's X2 request, as received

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
- attribution_basis: handoff

Written by the Graphing session on 2026-12-24 as a handoff to the numerics session. The owner asked that the crate's plan cover it. His message arrived without the pasted text, so it was read from the Graphing session's transcript the same day. Condensed here.

- **Sections 1–3** (exact dyadic numbers, fixed-point polynomial steps, balls) say the same as `x2-numerics-needs.md` on main (`../2026-12-24__graph-x2/`).
- **Sections 4 and "asks"** were not on main. Their substance follows.

## 4. A fixed work cost for every operation

Dsc and the root-radius filter take equal turns counted in work, never time, so every engine stops at the same points and gives the same answer. The filter and ANewDsc run on the crate's numbers, so X2 needs what `rezanova-bigint` gives in `cost.rs`:
- **What gets a figure:** every operation of sections 1–3. It depends only on operand sizes and precision, and is identical on 32-bit WebAssembly and 64-bit native builds.
- **How close to real time:** within a small factor in Chrome (SIMD build), at both ends:
  - small operations such as 64-bit balls, where the fixed cost of a call dominates;
  - products of millions of words, where each doubling above 2^16 words costs 2.2–2.7 times more (measured natively).
- **When and how:** charged before the operation runs. Later speed-ups leave it unchanged; it is a versioned model, like `MODEL_VERSION`.
- **Why the fit matters:** in the prototype, undercharging one method by 1.3–1.8 times in a browser moved the turns from about 2 to 2.5–2.9 times the faster method.
- X2's own gate sets its final turn figures in Chrome, from the crate's operations.

## What Graphing asks

1. Sections 1–4 in the crate's plan, each with the gate that delivers it (roadmap §6).
2. Graphing reviews the interface of each part it uses before that gate lands.
3. It offers its 18 benchmark polynomials as test inputs. They are on the owner's machine: a little-endian u32 count, then for each coefficient an i32 with ± the word count and the 32-bit words.

## Not needed by X2

Complex balls (X3a), any-precision elementary functions (X3b), double-precision functions for drawing (K2, Graphing's own), word-size prime fields and integer polynomials (X1, Graphing's own).
