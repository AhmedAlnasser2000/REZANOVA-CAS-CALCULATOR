# Graphing Outcome Ladder and Finishing Rule

Date: 2026-12-04. Status: **contract, decided by the user on 2026-12-04; nothing is built.** The kernel, the interface and the tests cite this document. How the states look on screen was decided on 2026-12-25 in the experience track's investigation gate (E0), with mock-ups: [the look](graphing-look.md) §2.

It replaces, for the Rust kernel, the eight evidence levels of today's TypeScript engine (§7). It is Graphing's own ladder; Equation's benchmark outcome ladder is a different contract.

## 1. The states

Every pixel of a curve or region, and every reported point (root, extremum, intersection, special point), is in exactly one state.

| State | Meaning | What is shown |
| --- | --- | --- |
| **exact** | The object is known exactly: a closed form, or an exact description such as "the root of this polynomial in this interval", with its multiplicity where that applies. Only for input in an exact class (roadmap §2.2). | The point or curve, with as many digits as the user asks for. |
| **proved** | A certified test proved the claim. For a point: it exists and is the only one in its enclosure. For a pixel: the curve crosses it, or the curve does not. | The point or pixel. Every digit shown is proved. |
| **proved count** | Exactly k solutions, counted with multiplicity, lie in a stated small disc or box. The test cannot tell one k-fold root from k close roots. | One marker with the count and the disc. |
| **undecided at this resolution** | No test decided it down to the floor (§2). Everything outside the stated box is proved empty. | Always drawn: a pixel is lit as part of the curve; a point shows a marker and its enclosing box. Never a blank spot. |
| **still working** | The work for this view is not finished. | The curve, drawn at once (§3). |
| **out of memory** | The work reached the memory ceiling before deciding. | The unfinished pixels or points, marked as such. The rest of the picture stays. |
| **unsupported** | The input or feature is outside what the kernel evaluates. A typed reason is given. | The reason. |

- **Final states:** exact, proved, proved count, undecided at this resolution, out of memory, unsupported.
- **Transient state:** still working.
- **Order for "never worse":** exact, then proved, then proved count, then undecided at this resolution. A kernel change must not move a result down this order on the test corpus.

## 2. When a picture is finished

1. **A picture is finished when nothing in the view is "still working".**
2. **The floor.** A pixel that no test decides is refined down to cells 1/16 of a device pixel wide. If it is still not decided, it becomes "undecided at this resolution". The value 1/16 follows a published precedent (CurveTopology refines to 1/16 of a pixel; research record G1). It is a resolution, not a tolerance on values: no number is ever compared against it to call something zero.
3. **Zooming, panning or editing starts a new view.** Work on the view the user left gives way to the new one. An undecided pixel is taken up again at the new scale.
4. **Nothing else stops the work.** There is no Stop button, no work count and no time limit. A faster machine finishes sooner.
5. **Memory is the one remaining limit.** WebAssembly has a hard memory ceiling. Reaching it produces the "out of memory" state for what is unfinished; it never crashes the worker and is never reported as "undecided". Zooming in frees the work and continues.

## 3. What may be shown before it is proved

| Situation | The curve | Labels (roots, extrema, intersections) |
| --- | --- | --- |
| **A slider is moving** | Drawn at once each frame. | A provisional value may be shown, marked as provisional. When the movement pauses it becomes a final state. |
| **A still picture** (after typing, zooming or panning) | Drawn at once, then confirmed in the background. | Shown only once in a final state. No number appears and later changes or disappears. |

A provisional value or curve:

- belongs to the "still working" state; it is not a state of its own;
- never survives into a finished picture;
- can never be copied, exported, traced as a result, or pinned;
- comes only from the kernel's own methods before their proof completes, never from a separate sampling shortcut.

## 4. What is never shown

- **No estimate in a finished picture.** There is no "estimated", "numeric" or "suspected" state. Where a proof fails, the result is "proved count" or "undecided at this resolution", both of which say where to look.
- **Nothing estimated is presented as proved.**
- **No root is merged with another, or called real, by a tolerance.**

## 5. Coordinates

- Coordinates do not depend on pixel size or zoom.
- **Exact class:** the coordinate is exact; digits are produced on request without limit.
- **Otherwise:** every displayed digit is proved. A label shows six and grows to 16 on a click (owner, 2026-12-25; before, 16 by default); a shortened number is cut, never rounded, and ends in dots. More digits come on request through the any-precision ladder: for polynomial work from X3a, for the elementary functions from X3b.
- A "proved count" or "undecided" point shows its enclosing disc or box, not a single number.

## 6. Evidence this contract requires

1. No finished picture contains a "still working" entry (which also proves no provisional value is left).
2. A provisional value cannot reach copy, export, trace or pin.
3. Every "undecided" and "out of memory" entry carries its box and is drawn.
4. Native and both WebAssembly builds give the same state for every pixel and point, apart from "out of memory", which depends on the machine.
5. At K5 and K6: the share of pixels and labels in each state on the everyday corpus (roadmap §4), against the bar the user sets.

## 7. From today's eight evidence levels

| TypeScript level | In the ladder |
| --- | --- |
| `exact-proved` | exact |
| `interval-proved` | proved |
| `inconclusive` | undecided at this resolution |
| `unsupported` | unsupported |
| `numeric-validated`, `sampled-estimate`, `suspected` | Not carried over. Their finders (the 400-point sampling, the seed-grid complex Newton) are not ported; a complete method takes their place or the result is undecided. |
| `conditional` | Settled when K5 defines the finders' outputs: proved with its stated condition shown, or undecided. |

The TypeScript engine keeps its levels while it serves the app. Persisted graph documents that store a level (pinned annotations store `exact-proved` or `numeric-validated`) are handled at K6.

## 8. Open

1. **Settled (2026-12-25):** how each state looks, and how quiet a fully proved picture is ([the look](graphing-look.md) §2: it carries no mark).
2. The bar for the everyday corpus.
3. The `conditional` level (§7).
4. The words shown to users for each state: proposed in [the look](graphing-look.md) §2 and shown to the owner on the mock sheet; to be tried on students before they are fixed.
