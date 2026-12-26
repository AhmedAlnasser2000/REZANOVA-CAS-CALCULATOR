# W3a task 5: benchmark, your approval list, Guide, pull request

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

Approved by the owner in plan mode on 2026-12-25.

**Branch:** `claude/w3a`, now at `0c26aac6a` (tasks 1–4 committed and pushed).
**Design:** `docs/architecture/equation/w3a-spec.md`. **Dossier (D):** `.memory/sessions/2026-12/2026-12-24/2026-12-24__w3a/`.

## Context

W3a makes Equation answer systems with letters, conditions written as signs, symmetric unknowns, and constants such as π beside letters. All of that is built. What is left is to add it to the benchmark, have the owner approve the recorded answers that change, describe it in the Guide, replay everything on every build, and open the pull request. Until the list is approved, three checks fail on purpose: benchmark grades, planted counts and recorded responses.

**Owner's decisions in this plan session (2026-12-25), to be recorded as 29–32:**
- **29. Root formulas go to W3b:** T = 2π√(L/g) for g, f = 1/(2π√(LC)) for C, A = πr√(r² + h²) for h. W3b must answer them by name.
- **30. Constants in systems without letters go to W3b:** x² + y² = π² with x + y = 1, and x² + y² ≤ π. They join the five problems of decision 27.
- **31. The slow problem keeps its answer:** (z+a)/(z+b) + (z+c)/(z+d) = e is shown as "Not checked", with the reason.
- **32. The pull request is opened after the owner approves the list** and all checks pass. The owner merges.

## Step 1: records of the decisions

- Design §2 (29–32), `.memory/decisions.md`, W3b's line in `docs/architecture/equation/equation-phase2-roadmap.md` (the three formulas and the two systems by name), `.memory/current-state.md`, the journal.
- Attribution names the model that is serving when each part is written.

## Step 2: benchmark cases

`benchmarks/equation/cases.jsonl`, `requests.jsonl`, `grades.tsv`; ids continue from `w3-par-014`. About 24 new cases. Each expected answer is worked out by hand first, and only then compared with the solver.

| Group | Problems |
|---|---|
| Systems with letters (about 11) | circle and line y = mx + c; parabola and line; ellipse and line; v = u + gt with s = ut + gt²/2; x + y = s, xy = p; xy = a, x² + y² = b; x² = a⁴, x³ = b⁴; Vieta in three unknowns; T1, T2; Gemini's problem 2 |
| Conditions as signs (about 5) | x³ + bx + a; x⁵ + ax + b; (x⁵ + a)/(x − m); x³ − ax² + bx − 1; x³ − 3a²x + 2a³ − 1 = 0 with x > b |
| Constants beside letters (about 8) | A = πr²; ax² + ex + 1 = 0; √2x² + √3x + a = 0; the sphere's radius; Kepler's third law; the pendulum for L; sin(πx) = a; x² + y² ≤ πa |

- `crosscheck.py` checks the expected answers against outside systems where they can read them. Where they cannot, the case says so.
- **Planted mistakes:** about 6 constants problems join `crates/rezanova-equation/tests/vectors/planted-requests.jsonl`, chosen so that the test's own comparison can read them (no regions with letters, no numbered roots with π).

## Step 3: the list for approval, then stop

One readable file, D `approval-list.md`, sent with SendUserFile. It holds:
1. **Changed answers** (21 entries and their copies): before and after, grouped by reason. Already in D `recorded-changes.md`.
2. **Refusals that now have a result** (16 problems from task 4): 15 proven, 1 not checked.
3. **New benchmark cases** with their expected answers, and the grades that move.
4. **Planted counts and pinned work totals** that move with them.

Nothing is re-recorded before the owner approves. The Guide (step 4) goes on meanwhile.

## Step 4: Guide

`src/lib/guide/content/article-new-equation.ts`; existing section ids stay:
- **`systems`:** a system with letters and how to read its cases, with x + y = s, xy = p as the worked example; unknowns that can be exchanged.
- **`parameters`:** conditions written as signs, such as 4a³ + 27b² > 0, and why the letters' names do not matter.
- **`equation-families`:** π, e and √2 beside letters (A = πr², sin(πx) = a), and e read as Euler's number unless it is declared.
- **`answer`:** "whether an expression in the constants alone is zero" among the reasons for no answer.

Then the Guide's control list, source scan and section-id checks, and its browser spec.

## Step 5: after approval, record and replay

1. Replace only the approved entries: `responses.tsv` with its outputs and tally, `planted.tsv`, `grades.tsv`, the pinned work totals, and the slow lane's file only if it changes.
2. **Replays**, all with the same answers and work totals:
   - native, 64-bit and 32-bit digits;
   - both WebAssembly builds, plain and SIMD (`tools/equation-port/wasm-parity.mjs`, `npm run test:equation-benchmark`);
   - the app's loader (`npm run test:equation-engine`).
3. **App:** type check, eslint, vitest on the result format and the Equation page; the four `new-equation*.spec.ts` browser specs, and the freeze test with `CI=1`.
4. **By hand on the page:** the design's §3 problems and three constants problems each show "Verified exactly".
5. **Repository:** memory protocol, file sizes, licence headers, dead code, compartment gate.

**Never run:** the crusher cases, the parked slow runs, Notebook's or Integration's full suites, `npm run test:gate`.

## Step 6: pull request

- `main` has moved since the branch began (it holds newer bigint work). I test the two together in a temporary worktree and push nothing from it. If they conflict, or an answer or work total differs, I bring that to the owner and do not merge `main` into the branch on my own.
- Records closed: the design's status, roadmap row, decisions, current state, journal, evidence.
- The pull request follows `.github/pull_request_template.md`. I then watch its checks and fix what is W3a's.
- `main`'s failing browser job should turn green with it, since the branch carries the freeze test's correction.

## What stops the work and comes to the owner

- An expected answer worked out by hand that differs from the solver's.
- A recorded answer that changes and is not on the approved list.
- A replay that differs between builds.
