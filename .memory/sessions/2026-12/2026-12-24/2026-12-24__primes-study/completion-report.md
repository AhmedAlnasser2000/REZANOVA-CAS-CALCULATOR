# Completion report — PRIMES-STUDY (records only)

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- contributors: five read-only source-study subagents of the same session (claude, same model)
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-5
- verified_by_agent_family: opus-5.5
- attribution_basis: live

## What was done (2026-12-24)

1. **Tools built and run live** in the cloud session: PARI/GP 2.19.1, YAFU 3.1.9, FLINT development head `63e7638`, GMP-ECM 7.0.5, primecount 9.1 and primesieve 13.0. The owner chose the last four, and set a 10-minute cap per run. The owner later ruled that runs which cannot finish are stopped, so the later parts used a 2-minute cap.
2. **Sources read** by five read-only subagents (PARI primality, PARI factoring and arithmetic, YAFU, FLINT, GMP-ECM with primesieve and primecount). Their notes are in our own words with file and line references. Every claim the findings rely on was checked by the lead session, live or at the source (findings §8).
3. **Benchmarks:** one input per size from a fixed seed, one thread per run. Two errors in the driver were found and fixed, and the affected rows rerun: a 64-bit input file of 21-digit numbers, and a looping discriminant search.
4. **Literature search** (2015–2026), with refereed and unrefereed work separated.
5. **Owner decisions** in two rounds (before and after the outside review): `decisions.md`, 2026-12-24, PRIMES-STUDY.
6. **The outside review:** the review file (`gemini-review-handoff.md`) went to Gemini, and its reply was checked point by point (`gemini-review-check.md`).
7. **The findings note** (`.memory/research/architecture/primes-findings-2026-12.md`) and **the roadmap** (`docs/architecture/primes/primes-roadmap.md`).

## Handoff note

- **2026-12-24:** the primes session continues with gate P0's plan, with the owner. There is no cross-agent handoff in this task.
- The bigint agent's handoff of the same day is in `2026-12-24__shared-primes-exception/`. It is unchanged, but this study adds expected requests by gate (roadmap §5).

## Durable memory files updated

- `AGENTS.md` (**Sharing**: the number-theory crate's decisions).
- `.memory/decisions.md` (2026-12-24, PRIMES-STUDY).
- `.memory/open-questions.md` (the primes items marked answered; the PARI forgery report added).
- `.memory/current-state.md`, `.memory/journal/2026-12/2026-12-24.md`, `.memory/research/INDEX.md`.
- `.memory/research/architecture/primes-findings-2026-12.md` and `docs/architecture/primes/primes-roadmap.md` (new).
- This dossier.

## Material not in git

- The owner holds `primes-study.tar.gz`: the five source studies, the verification log, the literature notes, Gemini's reply, and the benchmark driver with its raw results.
- The tool builds are not kept.
