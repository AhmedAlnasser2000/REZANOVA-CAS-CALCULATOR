# REZANOVA Guide · Editorial handoff for Claude

**20 December 2026 · From Codex to Claude, for discussion with Ahmed**

**Review target** — [claude/guide7 at cd7eeb50](https://github.com/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR/tree/cd7eeb50828e74769a5b320ac1678d3744206f50) · 12 chapters, 31 distinct articles, 38 worked examples.

Claude, Ahmed asked for my candid assessment and a handoff he can discuss with you. Please bring your own judgment to the findings. **Ahmed is deciding what to do next.** He has neither signed off the chapters through this review nor authorized the proposed editorial program. This document grants no permission to change a workspace, publish, push, merge or open a PR.

## 1. My judgment

I would keep the architecture. I would close a small set of reference and evidence gaps before recommending GUIDE7 acceptance. I would then give three articles a thorough editorial pass before commissioning a rewrite or embedding live editors everywhere.

My subjective assessment is **8/10 as a technical manual and 4/10 as a place to explore mathematics**. These are editorial judgments. They say nothing about test pass rates. I give the manual high marks because it takes conditions, verification, refusal and recovery seriously. I rate exploration much lower because a reader who follows a mathematical question often arrives at a list of software tasks and must construct the explanation alone.

Ahmed's ambition is a place people want to visit even when they have no immediate calculation to perform. My test for that ambition is simple. After a page solves my problem, have I found a question I want to try next? Can I make a prediction, test it, and explain what I saw?

### What I would protect

- **One Guide with two entrances.** Keep “Use REZANOVA” and “Explore Mathematics”. Share accurate explanations and examples between them. Give the second entrance an authored line of inquiry.
- **The layered article.** A reader in a hurry can act immediately. A curious reader can open “Why it works” or “Go deeper”. A condition that changes the validity of an answer belongs in the visible layer.
- **Mathematical honesty.** Retain original exclusions, conditional answers, scope, uncertainty, distinctions between checked and unchecked work, and the limits of graphical evidence. These are among the strongest parts of the product.
- **Examples people can actually open.** Preserve Copy Input, Open in New Tab, return position, bookmarks, Symbols, message-specific Explain links and stable article and section IDs. Preserve each workspace's authority over computation.
- **Ownership.** Guide explains, teaches and helps people investigate. Notebook owns authoring, recording and sharing substantial work. Keep Guide in TypeScript for now. The proposed editorial work can proceed independently of Aero, a Rust migration or new Notebook features.

## 2. What I examined and how to read this handoff

I reviewed Ahmed's 61-page **Guide chapter read - Claude.pdf**, including the embedded desktop article and result captures, and checked the relevant source at the revision printed on its first page. The branch head still matched that revision when I prepared this handoff. The local Guide checkout used to write the review is older. Use the pinned sources below or the current GUIDE7 branch, and check for subsequent changes before editing.

I also consulted earlier Playwright captures for context. I did **not** independently rerun the GUIDE7 suite, test a physical phone, verify a native package, or inspect all possible states. The PDF shows a width selector, but the article captures in this printout are labelled desktop. Some long screenshots cross paper boundaries and some disclosures are closed. A split at a paper edge is not evidence of an app clipping bug. An invisible disclosure is not evidence that the explanation is absent. The PDF is a review aid. Ahmed's chapter decisions and CI evidence belong in the acceptance record.

Use these distinctions in discussion.

| Kind | Meaning | Suggested treatment |
|---|---|---|
| Observed | The supplied capture or pinned source directly shows it | Reproduce at the current revision and correct or explain it |
| Interpretation risk | A reasonable reader could infer too much | Clarify scope and check what the workspace actually knows |
| Editorial proposal | My preference for making the material easier to learn | Discuss the trade-off with Ahmed before expanding scope |
| Evidence gap | This review cannot establish the claim | Locate existing evidence first, then collect what is missing |

The [GUIDE7 plan](https://github.com/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR/blob/cd7eeb50828e74769a5b320ac1678d3744206f50/docs/architecture/guide/guide7-plan.md) already separates small wording, label and layout corrections from changes in workspace behavior. Follow that distinction. Record behavior issues for the owner and the responsible workspace. Treat the PDF's sign-off prompts as instructions for its human reviewer.

## 3. Findings to settle during GUIDE7

### 3.1 Graphing · See a complex function · pages 31–33

**Observed.** The logarithm example `cuts` uses `f(z) = ln(z² + 1)`. The captured status combines “branch geometry not determined” with “0 branch cuts in view”. The [viewport status code](https://github.com/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR/blob/cd7eeb50828e74769a5b320ac1678d3744206f50/src/app/graphing/GraphComplexViewport.tsx#L378-L382) appends a count from the branch-cut list even when analyticity is unknown.

**Risk.** A reader can mistake an empty collection of identified cuts for a proof that the visible region contains none. The Guide already cautions against interpreting color alone. Make the connection to this exact message explicit.

**Suggested copy when the geometry is unknown and the list is empty**

> The graph could not determine the branch cuts. A cut may still be present.

If the renderer knows some cuts but cannot certify completeness, retain the useful count and qualify it as detected. Confirm the data contract with the Graphing owner. Keep Explain working if message text changes. A wording change should leave the underlying detection and evidence unchanged.

**Observed.** The `complex-map` example shows `f(z) = z³/(z² + 1)` with the status “holomorphic”. The article's opening also says “Each input point has a complex output.” The expression is undefined at `i` and `−i`. The article eventually explains those exclusions.

**Interpretation risk.** “Holomorphic” is correct on the function's domain. The captured view includes both excluded inputs. The label alone does not tell a beginner what set it describes. I am flagging ambiguity, without diagnosing a kernel error.

**Suggested article opening**

> At each point where the function is defined, the color helps you read its output. Here the numerator is zero at the origin. The denominator vanishes at i and −i while the numerator stays nonzero. Those two points are poles.

Ask the Graphing owner what `tile.analyticity` certifies. If it describes the domain, “Holomorphic on its domain” may be enough. Avoid claiming the software detected particular poles unless it actually did. A human explanation based on the displayed formula can establish more than a rendering status.

**Acceptance evidence.** Show both maps at the same scale, the status, Explain destination where present and the component panels. Check that unknown, partially detected and known-empty states remain distinguishable wherever the app can produce them. Keep the working real 3D surface and the unavailable complex Riemann-surface view clearly separated.

### 3.2 Graphing · Investigation from a moving curve to a proof · pages 23–26

**Observed in the expanded source.** [graphs.ts, line 39](https://github.com/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR/blob/cd7eeb50828e74769a5b320ac1678d3744206f50/src/lib/guide/content/graphs.ts#L35-L45) directs the reader through “Solve for a name and keep parameters”. The current title is [Unknowns, parameters and assumptions](https://github.com/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR/blob/cd7eeb50828e74769a5b320ac1678d3744206f50/src/lib/guide/content/article-new-equation.ts#L36).

**Suggested replacement**

> Open **Unknowns, parameters and assumptions** to see which letter you can vary. Then open **Logic and quantifiers** and try **Keep an entire parabola above zero**. Does the interval include the two values where the graph just touches the axis?

Check the actual links to `parameters` and `logic-rows` and the `positive` example. If a link can target a section today, use it. If only article links exist, keep the exact example title visible. A short regression check for this reference is sufficient. Longer term, prefer link labels derived from stable IDs wherever the renderer supports it.

### 3.3 Integration · Recognize the same derivative · pages 37–39

**Observed.** The [rational example](https://github.com/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR/blob/cd7eeb50828e74769a5b320ac1678d3744206f50/src/lib/guide/content/integrals.ts#L63-L66) asks the reader to look for the roots of the denominator. The compact result shows a sum indexed by `a` with `a² + 1/4 = 0` and argument `x + 2a`. A reader looking for `±i` in the first polynomial will instead find `±i/2`. Both statements can be right. The example skips the step that connects them.

**Small correction worth making now**

> The sum runs over a = i/2 and a = −i/2. Substitute them into x + 2a. The factors become x + i and x − i. Their zeros are the two roots of the original denominator.

Keep the general warning that a root-sum index need not be a pole location. Use this substitution only for this displayed representation. Check the current exact output before retaining the wording. Section 5 gives a longer teaching version.

**Related evidence gap.** The `cancelled-pole` card on page 39 has Conditions collapsed. Keep that capture and show the expanded restriction as well. The reader should see why the smooth-looking polynomial answer still excludes `x = 1` in the original problem. Check Original condition entries when the article asks the reader to use them.

### 3.4 Mathematical input · Shared articles and reading context · pages 9–11 and 57–60

**Observed.** “Logic and quantifiers” is first presented under Mathematical input in the packet, but its article header says Guide / Equation. [Navigation](https://github.com/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR/blob/cd7eeb50828e74769a5b320ac1678d3744206f50/src/lib/guide/navigation.ts#L63-L73) derives the breadcrumb from the article's primary domain. The same article is also reachable through Logic and sets.

**Check before classifying.** Open it by each route, use Back and check the chapter and scroll position. The breadcrumb alone does not show a broken Back action. If navigation works, consider retaining the originating chapter in the reading context, or label Equation clearly as the article's home. Any behavior change belongs in the owner discussion.

## 4. Finish reference acceptance without expanding it indefinitely

I would ask for a short response to each finding above. Has it been corrected, is there already evidence that resolves it, or does a workspace owner need to decide it? Keep the eight earlier GUIDE6 issues and platform checks in their existing records. Reconcile them against the current branch before counting outstanding work. A later editorial redesign should not become a prerequisite for closing the reference.

### What the existing checks establish

- [The example test](https://github.com/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR/blob/cd7eeb50828e74769a5b320ac1678d3744206f50/e2e/guide7-examples.spec.ts) launches the examples from Guide. Equation and verified Integration results are checked through copied answer fragments. The Integration refusal path checks the heading. These are useful checks. They cannot establish that every explanatory sentence is true or that a reader can find an assumption.
- The Graphing part of that test checks Ready and the row kinds. A relation can have the expected kind while the picture fails to demonstrate the intended fact. Consult [the earlier browser tests](https://github.com/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR/blob/cd7eeb50828e74769a5b320ac1678d3744206f50/e2e/guide-reference3.spec.ts) for existing geometry and interaction evidence before adding any checks. Keep the visual review.
- [The control census](https://github.com/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR/blob/cd7eeb50828e74769a5b320ac1678d3744206f50/e2e/guide7-census.spec.ts), source checks and [route tests](https://github.com/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR/blob/cd7eeb50828e74769a5b320ac1678d3744206f50/e2e/guide7-routes.spec.ts) help detect a missing label or destination. An article can contain the label and still leave the reader unsure what to do. Sample the task behind the label.
- The [workflow](https://github.com/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR/blob/cd7eeb50828e74769a5b320ac1678d3744206f50/.github/workflows/ci.yml) lists the six Guide browser specs. Confirm their actual run and conclusions on the candidate revision before reporting CI acceptance. Keep local verification focused on affected files and scenarios.

### Evidence I would request for Ahmed's chapter review

| Reader claim | What should be visible or demonstrable |
|---|---|
| A positive assumption changes the answer | The input, selected unknown, active assumption, checked answer and the case excluded by the assumption |
| A jump has two one-sided heights | Open point at (1, 1), filled point at (1, 2), and the branch that owns x = 1 |
| The upper boundary of x² ≤ y < 4 is excluded | Solid parabola, dashed upper line and an explanation of why x = ±2 yields no point |
| A computed candidate has been checked | Verification status, restrictions and relevant detail panel. Include an unchecked or withdrawn comparison where teaching the distinction |
| A graph or derivation can be recovered | Actual steps and resulting state, including which input remains in the original tab |
| Explain helps a reader recover | Original message, precise landing section, corrective action and a successful retry or an honest remaining limitation |
| A long page works at both widths | Desktop and 360 px touch captures, including one expanded explanation, long formula, example buttons, and restored position after returning |

Reuse existing verified captures when they match the revision and task. For a changed claim, capture the relevant state with Playwright against the real application. Look at the image as well as checking the DOM. A compact review packet could show the initial view and a second crop of the evidence the reader is asked to inspect. Keep any physical phone, WebKit or packaged-app results distinct from Chromium emulation.

For each chapter, record the revision, what was exercised, what remains unverified, the issue disposition and Ahmed's actual response. Preserve the approved CI and owner-read criteria. No sign-off is implied here.

## 5. Three editorial pilots I recommend discussing

**Proposal only.** I suggested the working name **GUIDE-EDITORIAL1**. The least expensive way to judge it is to show Ahmed three before-and-after articles in the existing design. Reuse current examples, links and verified workspace behavior. Start with a short practical answer, then a concrete question. Give the reader a chance to predict before revealing the outcome. Defer technical machinery until the question motivates it.

### Pilot A · Logic and quantifiers

**Reader question** — Can you prove a curve stays above the axis, even beyond the edge of the screen?

Use `graph/parabola` and `logic-rows/positive`. The ingredients already exist. Make them a continuous investigation. Let the reader who simply needs syntax open the Equation example immediately.

1. Enter `a = 2` and `y = x² + ax + 1` on separate Graphing rows using the existing example. Keep the view fixed.
2. Ask the reader what will happen at `a = 3`, `1` and `−2`. Will the curve touch, cross or miss the axis? Where will it touch when the sign changes?
3. Reveal the comparison after the prediction.

| a | Minimum height | Real intersections |
|---:|---:|---|
| 0 | 1 | None |
| 1 | 3/4 | None |
| 2 | 0 | One, at x = −1 |
| 3 | −5/4 | Two |
| −2 | 0 | One, at x = 1 |

4. Show the identity `x² + ax + 1 = (x + a/2)² + 1 − a²/4`. The square reaches zero at `x = −a/2`. That proves the minimum equals `1 − a²/4` over the whole real line. The graph suggested the answer. The identity covers every real input.
5. In Equation, explain the roles before showing `∀x: x² + ax + 1 > 0`. The reader can choose `a`. Every real `x` must then pass. The answer is the interval `−2 < a < 2`. Ask why changing `>` to `≥` admits both endpoints.
6. Offer a challenge. Replace 1 by `b` and see whether the reader can derive `b > a²/4`. Keep this as a reasoning task until its exact app input and result are verified. A second route can use the existing witness example to explore why reversing two quantifiers changes the claim.

**One visual worth drawing.** An accessible SVG with the same axes for three curves, labeled vertices and a short text equivalent. Direct labels or line patterns should distinguish the cases without relying on color.

**Success test.** The reader can explain why a finite picture alone cannot prove a universal claim, and why the endpoints change when equality is allowed.

### Pilot B · See a complex function

**Reader question** — Does every sudden change of color mean a pole?

Begin with the two real axes of the input plane. Explain that one point represents one complex input. Give one concrete reading before words such as “analyticity” and “meromorphic” appear. Use the same pair of maps reviewed in section 3.

| Place to examine | What the formula establishes | What to inspect in Graphing |
|---|---|---|
| Origin in `z³/(z²+1)` | Numerator zero and denominator one, hence a zero of order three | Compare nearby magnitude with phase. Phase at the zero itself is undefined |
| `i` and `−i` in the rational map | Simple denominator zeros, nonzero numerator, hence simple poles | Compare nearby magnitude and the expression. The excluded points have no finite output |
| `i` and `−i` in `ln(z²+1)` | The logarithm's argument vanishes. These are logarithmic branch points | Read the branch status and compare the component views. A colored edge cannot establish pole type |

Move from Domain color to the four components. Ask the reader which panel helps distinguish small magnitude from large magnitude. Explain that the phase is shown cyclically. Only after that introduce branches, the scope of root counts and the contour argument.

**One visual worth drawing.** A small labeled plane showing the three locations, with magnified sketches of nearby behavior. Mark the mathematical annotations as explanatory. The diagram must never imply that the software certified an overlay it did not compute.

**Success test.** Given an unfamiliar color boundary, the reader can name what to check next and what the picture alone leaves undecided.

### Pilot C · Read a verified primitive

**Reader question** — I expected arctan(x). Why did the calculator return logarithms?

Begin with `rational` before `root-sum` for readers entering through Calculus. A user arriving from a specific message should still land on the relevant explanation immediately.

**Visible first answer**

> Different-looking formulas can have the same derivative. Check the derivative and the conditions first. Here the familiar real answer is arctan(x) + C. REZANOVA has expressed a primitive using complex logarithms.

**Why it works**

1. The derivative of `arctan(x)` is `1/(x² + 1)`.
2. Over the complex numbers, `x² + 1 = (x − i)(x + i)`.
3. Partial fractions give the identity below.

$$
\frac{1}{x^2+1}
=\frac{1}{2i}\left(\frac{1}{x-i}-\frac{1}{x+i}\right).
$$

4. On a region where the logarithm branches are chosen consistently, a local primitive is

$$
F(x)=\frac{\log(x-i)-\log(x+i)}{2i}+C.
$$

5. Differentiate it to recover the integrand. On a connected real interval where both expressions are differentiable, the difference from arctan is constant. Avoid asserting that arbitrary global branch choices give the same value.

**Go deeper**

Connect the displayed terms directly. For this example, `q₁(a) = a² + 1/4` has roots `±i/2`. The sum of `a log(x + 2a)` over those two indices gives the logarithmic expression above, up to the local constant. That is why the index polynomial and original denominator look different. Introduce the cubic only after the reader can identify the variable, bound index, polynomial and argument in the simpler case.

**Two follow-ups.** In `cancelled-pole`, ask why the original exclusion remains after simplifying. In `chain`, `non-elementary` and `independent`, compare a verified primitive, a verified non-elementarity result and a method refusal. The status of a run and the mathematical existence of a primitive are different questions. An exhausted limit establishes neither existence nor nonexistence.

**Success test.** The reader can explain the role of the index and the conditions, and can distinguish “no elementary primitive” from “the method did not decide”.

## 6. Chapter-by-chapter editorial priorities

Page numbers refer to the review packet. These are recommendations for discussion, beyond the specific acceptance findings in section 3. Reuse current articles where they work.

| Chapter | First improvement I would make | Reader outcome |
|---|---|---|
| Getting started · pp. 1–5 | Lead with one minute from an empty Equation tab to a checked result and back to Guide. Then explain menus, shortcuts and offline setup | A new user knows what a successful run looks like |
| Mathematical input · pp. 5–13 | Pair two nearly identical inputs with their rendered meanings. Show `1/(x+1)` beside `1/x+1` and `(−x)²` beside `−x²`. Separate typed keys, displayed math and copied LaTeX | A reader can spot a grouping mistake and repair it |
| Equation · pp. 13–23 | Put the first solve above the extended control survey. Move cylindrical algebraic decomposition from the introductory “Real or Complex?” paragraph into optional depth. Keep domain restrictions visible | A beginner can solve, substitute and explain an excluded candidate |
| Graphing · pp. 23–34 | Connect each control to a visible observation. Ask which endpoint owns x = 1 in the jump example. Name y explicitly in the surface slices at y = 0 and y = π/2 | A reader can distinguish a value from a limit and a surface from one slice |
| New Integration · pp. 34–40 | Lead with a familiar derivative. Explain the result card in reading order, then the exact representation. Use the three-way result comparison in Pilot C | A reader can decide what the check establishes and where it applies |
| Notebook · pp. 41–48 | Walk through one short document from a question to a shareable copy. Include a recovery exercise using a disposable copy | A writer understands what is authored, verified elsewhere, saved locally and portable |
| Settings and History · pp. 48–52 | Put “What will still be here tomorrow?” first. Compare restored drafts, earlier History records, graph settings, local notebooks and exported derivations. Mark saved-but-inactive preferences explicitly | A reader can choose an appropriate way to keep work |
| Troubleshooting · pp. 53–57 | Give each frequent symptom a small reproduction, the visible message, the reason, one action and a recovery check | A user can tell whether a correction worked or a limitation remains |
| Algebra and functions · pp. 57–58 | Start with the moving parabola. Let a parameter change the number of intersections before introducing the discriminant | A reader connects motion, roots and conditions |
| Logic and sets · pp. 58–59 | Ask whether one choice can work for everyone. Reverse the order in the witness example and invite a counterexample | A reader can explain why order matters |
| Curves and surfaces · p. 59 | Draw one circle by an implicit relation, two explicit arcs and a parametric path. Explain what each representation reveals or hides | A reader can choose a representation for a purpose |
| Calculus · pp. 60–61 | Ask how a derivative checks an integral. Compare two forms, retain the domain, then link to saving the evidence | A reader can reason about an unexpected answer |

### Notebook and troubleshooting deserve worked tasks

The packet lists zero executable math examples for Notebook and one example introduced under Troubleshooting. Those counts reflect the current example format. A useful workflow can have a checkable outcome without invoking a solver.

**Notebook example.** Start a Worked Example. Write the question, add a displayed expression, and record the assumptions beside a result checked in Equation. Explain what the Evidence placeholder does today and how a reader can record the status manually. Save, reopen and inspect the result. Compare a PDF for reading with a desktop portable package for continuing work. Verify actual export and recovery behavior on the relevant platform before publishing a claim. No editor changes are implied.

**Recovery example.** A reader expects yesterday's Equation answer in History. Explain which input drafts can return and how to rerun one. State that the reviewed version adds no current workspace entries to History. Show how to preserve a result intentionally. Never promise recovery of unsaved data. Use a harmless example for any destructive operation.

**Input example.** A reader thinks the whole sum is under a fraction bar. Show the rendered grouping first. Ask them to inspect the denominator slot, correct the grouping and compare the resulting equations. A syntactically valid input can still express the wrong question. That is a useful troubleshooting lesson even when the app reports no error.

## 7. Give Explore Mathematics its own reason to exist

The four [subject chapters](https://github.com/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR/blob/cd7eeb50828e74769a5b320ac1678d3744206f50/src/lib/guide/domains.ts#L21-L26) currently collect 4, 3, 3 and 3 existing article references. All four have zero first appearances in the packet. Reuse is efficient. The weakness is that a chapter asks a compelling question, then leaves the reader to discover how the cards answer it.

For example, Calculus asks how differentiation can check an integral. Its cards cover entering an integral, reading a primitive and saving a derivation. A short chapter introduction could carry the question through the first comparison in Pilot C, then connect the reader to those exact tasks. Preserve one source of truth for commands, eligibility, error messages and example data.

I would give each subject chapter one original opening investigation before adding more categories. Use a prediction, one worked observation, a reason it holds, a counterexample or boundary and a meaningful next question. This can work with existing new-tab launches. Inline execution can follow when isolation and cancellation are ready.

### Reading and visual design

- Put **what to do**, **what to expect** and **what can invalidate it** within easy reach. Keep direct entry points for readers arriving from Explain.
- Long articles currently offer many equally weighted pills and boxed paragraphs. Try a short contents list grouped by task, explanation and example. Retain keyboard access, focus visibility, deep links, Back, and article position. On a phone, make sure navigation leaves room for the first useful instruction.
- Use rendered mathematics for the expression someone should understand. Show literal typed syntax when explaining how to enter it. Keep Copy Input's actual behavior clear, particularly for declarations and multiple rows.
- Differentiate a warning, a definition, a proof and a question through headings, spacing and semantics. Avoid relying on color. Consider moving Clear reading data into reading preferences, provided a reader can still find it and understand the effect.
- Prefer one accurate, labeled SVG diagram that teaches a specific relationship over decorative imagery. Include a textual equivalent. Use the existing theme tokens and preserve contrast at different scales. Review screenshots remain evidence. The wider Aero design can wait.

## 8. Suggested sequence for Ahmed and Claude

| Decision | My recommendation | Boundary |
|---|---|---|
| GUIDE7 acceptance | Resolve the specific wording and evidence items, then finish the agreed chapter read and CI checks | Ahmed owns chapter sign-off. Keep new educational ambitions separate from this decision |
| Proposed GUIDE-EDITORIAL1 | Compare three pilot articles with their current versions, using the same inputs and controls. Ask a beginner to act, an advanced reader to explain and an expert to audit a limitation | No broad rewrite until the pilots demonstrate value |
| Planned GUIDE8 | Start inline work with the moving parabola. Establish explicit Start and Reset, private drafts, separation from History, safe cancellation and protection against late results before embedding execution | Keep Open in New Tab and ordinary reading available. No calculation on article open |
| Planned GUIDE9 | Build deeper subject stories, prerequisites, foundations, historical context and cited research. Verify sources and distinguish an algorithm the app uses from one explained for context | Avoid overstating implemented capability. Settle the ownership of personal notes with Ahmed |
| Possible GUIDE10 | Discuss whether learning journeys and links to Notebook merit a separate stage | A suggestion only. Existing plans already mention learning notes. Avoid two competing stores of personal work |

**Questions I would take to the discussion, in order**

1. Which GUIDE7 items can be cleared by better evidence or wording, and which need a decision from Graphing? Can the reference close once those are dispositioned and the agreed checks pass?
2. Would Ahmed like to compare the three pilots before starting inline execution, or develop one alongside the first GUIDE8 investigation? My preference is a short editorial pilot first.
3. Should the subject chapters lead with original investigations that link to shared reference material? I recommend one per subject before expanding the catalog.
4. For the first pilot, what should a new reader be able to do unaided after five minutes? Pick one observable outcome and test it with someone unfamiliar with the feature.

**The most useful response from Claude** would be a short assessment of which findings still reproduce, which recommendations you disagree with and why, and one proposed before-and-after page for Ahmed to judge. Please keep your own conclusions independent. The aim is to make a reliable manual that also gives readers a reason to return out of curiosity.

### Reference map

The linked source paths are pinned to the reviewed revision so this document can travel independently of the checkout.

- [Guide purpose and delivery sequence](https://github.com/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR/blob/cd7eeb50828e74769a5b320ac1678d3744206f50/docs/architecture/guide/guide-plan.md) · [GUIDE6 audit and known limits](https://github.com/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR/blob/cd7eeb50828e74769a5b320ac1678d3744206f50/docs/architecture/guide/guide6-audit.md) · [GUIDE7 acceptance plan](https://github.com/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR/blob/cd7eeb50828e74769a5b320ac1678d3744206f50/docs/architecture/guide/guide7-plan.md)
- [Logic and quantifiers](https://github.com/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR/blob/cd7eeb50828e74769a5b320ac1678d3744206f50/src/lib/guide/content/article-new-equation.ts#L171-L196) · [Complex Graphing](https://github.com/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR/blob/cd7eeb50828e74769a5b320ac1678d3744206f50/src/lib/guide/content/graphs.ts#L116-L145) · [Reading a primitive](https://github.com/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR/blob/cd7eeb50828e74769a5b320ac1678d3744206f50/src/lib/guide/content/integrals.ts#L36-L68)
- [Engine example checks](https://github.com/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR/blob/cd7eeb50828e74769a5b320ac1678d3744206f50/src/lib/guide/examples.test.ts) · [Coverage inventory](https://github.com/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR/blob/cd7eeb50828e74769a5b320ac1678d3744206f50/src/lib/guide/coverage.ts) · [Message and navigation checks](https://github.com/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR/blob/cd7eeb50828e74769a5b320ac1678d3744206f50/e2e/guide7-routes.spec.ts)
