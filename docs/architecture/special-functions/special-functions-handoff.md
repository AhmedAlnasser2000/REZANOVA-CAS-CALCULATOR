# Special functions: handoff to the crate's own session

**Status (2026-12-29):** the owner approved the crate ("yes create the crate"). Nothing is built. This handoff is the starting point for the session that will own it. Working name: `rezanova-special`; the owner confirms the name with the study.

Read first:
1. `AGENTS.md`, the **Sharing** rule under "Native core";
2. [the findings](../../../.memory/research/architecture/special-functions-findings-2026-12.md): the frameworks, what the repository has, the rough sizes and the reading list;
3. the [numerics](../numerics/numerics-roadmap.md), [primes](../primes/primes-roadmap.md) and [bigint](../bigint/bigint-roadmap.md) roadmaps.

The owner also has a handoff on frameworks of 2026-12-16, outside the repository. Ask for it.

## 1. The goal

One shared crate for special functions, built on frameworks and not function by function. It serves Integration, Equation, Graphing, Notebook, and later Statistics and Geometry. Special functions are a capability of these workspaces. They never get a workspace of their own.

## 2. The owner's terms

- **No duplicates.** The crate uses what `rezanova-bigint`, `rezanova-numerics` and `rezanova-primes` have or plan. What is missing there is asked for in writing.
- **Powerful, accurate, efficient and honest.** Its size is no obstacle. An impossible case is answered "undecided", with the reason.
- **No code from Integration,** or from any other workspace. The crate writes its own algebra. What workspaces have in common is shared later, because they change quickly now.
- **Each workspace takes what it needs** and tunes it for itself.
- **Equation's list of 300 functions is not a basis or a catalogue.** It came before the search for frameworks.

## 3. Boundaries

| Part | Owner |
| --- | --- |
| Definitions, holonomic operations, conversions between frameworks, naming, certified values of solutions of differential equations | This crate |
| Definite and indefinite integrals, convergence, proofs that no answer exists | Integration. It is indefinite only for now; definite integration will be part of it |
| Solving equations and inverting functions | Equation |
| Fast sampling and drawing | Graphing |
| Display | Notebook and each page |
| Integers | bigint |
| Balls, π, e, elementary functions | numerics. Its roadmap names "Gamma and similar functions" under "Later": agree in writing who builds Γ |
| Factoring, modular roots, factorials, binomials, Bernoulli numbers | primes |

The dependency goes one way: the crate never depends on a workspace.

## 4. The first step is a study, with no engine code

1. **Read the literature in full,** starting with the list in the findings (§7), and search live for the newest work. The findings are a discussion: check each claim before using it. The live search on holonomic integration, creative telescoping and integration in terms of special functions has not been done.
2. **Study the strongest existing tools** by running them, for notes only. Their code is never copied, translated or linked.
3. **Settle the design points** in §5, with the owner where they are the owner's to decide.
4. **Ask each workspace what it needs,** through the owner: Integration, Equation, Graphing, Notebook, and the numerics, bigint and primes sessions.
5. **Write the roadmap:** gates in build order, each with its exit evidence. The owner approves it before any code.

## 5. Design points for the study

- **The one representation** of a function that every framework converts to and from, with its starting values, singular points and branch cuts.
- **Equality.** Functions with exact starting values can be compared exactly. Starting values that are constants, such as values of Γ, may not be comparable; the answer is then "undecided".
- **Domains and convergence** as conditions that travel with every result.
- **Naming:** when an equation is turned back into Bessel, Legendre or another named function, and what is shown when no name is found.
- **Functions outside both engines** (Γ, ζ, Lambert W, ℘): how far each is supported.
- **Work costs:** every operation has a fixed cost, charged before it runs, as in numerics. A resource stop is reported separately and is never an answer.
- **Proof policy** (the owner decides). Suggested: the certificate checkers and the error bounds are machine-checked, and the search code is not trusted.
- **Download size:** separable parts, so that a page loads only what it uses.
- **Several variables** can grow beyond any practical limit. They come after the one-variable core.

## 6. To settle with other sessions

- **Equation:** its roadmap plans special-function stages of its own (S1–S9: a holonomic layer, a core pFq layer, Meijer G). None is built. The owner and both sessions decide what moves here. Equation's documents change only by Equation's session.
- **Integration:** its towers take erf, Ei, Li₂ and elliptic integrals as further levels, in its own code. The crate gives it holonomic operations, telescoping building blocks, names and certified values.
- **Interface reviews:** suggested, as for primes: every workspace that uses a part reviews its interface before the gate closes.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- attribution_basis: live
- Written by the Integration session. The owner, Ahmed Faisal Alnasser, set the direction and the terms.
