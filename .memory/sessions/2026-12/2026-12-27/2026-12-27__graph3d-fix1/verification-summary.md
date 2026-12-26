# Verification summary — GRAPH3D-FIX1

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

## Before and after (Safari's engine at phone size, eight formulas typed in 3D)

| | Before | After |
| --- | --- | --- |
| Graphics contexts made | 21 | 1 |
| "Too many active WebGL contexts" | from the sixth formula on | never |
| Memory of the browser | 518 to 949 MB, growing | 587 to 635 MB, level |
| Longest standstills after the first formula | 100 to 680 ms | under 100 ms |

With the processor slowed six times and the real graphics card, turning by finger stays at 60 pictures a second.

## Checks (`ui`)

| Check | Result |
| --- | --- |
| Unit tests of the renderers, the graph page, the Guide, the settings and the registries | pass (505) |
| Interface tests of the graph page and the settings page | pass |
| New browser tests: one 3D canvas for all formulas and 2D/3D changes; Complex opens when the row is finished; the horizon with and without the line, kept over a restart | pass |
| Browser tests of 3D controls, spaces, surfaces, panels, frame, phone, complex maps, the Guide's examples, security | pass in Chromium |
| Timed graph tests | pass (5) |
| A press on an axis ball right after opening the Guide's example, processor slowed 3 to 8 times | arrives 12 of 12 times; on `main` 3 of 40 were lost |
| Planted faults | 13 of 13 caught, one after its test was extended |
| Pictures of the real app in all four spaces, with and without the line, on a computer and a phone | shown to the owner |

One expectation changed with the owner's choice: the evening sky at the top of the picture is purple, no longer orange (`e2e/graphing-spaces.spec.ts`).

The full set was not run on this computer: the owner asked for the targeted tests only (2026-12-27), since the pull request's checks run everything and the release work reads them.
