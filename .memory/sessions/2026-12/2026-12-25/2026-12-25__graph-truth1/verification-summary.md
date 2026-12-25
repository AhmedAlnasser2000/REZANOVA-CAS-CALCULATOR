# Verification summary — GRAPH-TRUTH1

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

## T1 (`ui`)

| Check | Result |
| --- | --- |
| Unit tests of Graphing (app, points, analysis, contracts, parser, evaluator, scene, headless) and the Guide page | 417 pass |
| Interface tests of Graphing and the Guide page | 68 pass |
| Fifteen browser specs on the production build | 112 of 113 pass; the other (`graphing-minimum-visible`, the editor's selection colour) fails on `main` too |
| Graphics and speed specs | 26 of 27 pass; the throttled speed contract fails on this machine on `main` too |
| Speed, four alternated runs of each build | longest task 53, 54, 63 and 66 ms, `main` 61, 53, 65 and 50 ms; editor feedback 59, 58, 61 and 66 ms, `main` 61, 64, 60 and 59 ms: no difference beyond the noise |
| Planted faults, one at a time in separate copies | 35 of 35 caught |
| Type check, eslint, stylelint, dead code, file sizes, license headers, graph contracts with the boundary ratchet, memory protocol, whitespace | pass |
| `src/lib/guide` | 86 of 91 pass; the five others are Equation examples and fail on `main` in the same place, with engine files copied from an older build |
| The same clicks in both builds, side by side | six scenes compared by eye |

## T2 (`ui`)

| Check | Result |
| --- | --- |
| Unit tests of Graphing, the settings' data and the feature probes | 718 pass |
| Interface tests of Graphing, Settings, the shared parts and the main window | 308 pass, 4 skipped |
| Guide tests | 93 of 93 pass. The five Equation examples that failed at T1 only needed the Equation module built from today's source |
| The desktop app's Rust tests | 84 pass; `cargo fmt` clean |
| Twenty-two browser specs on the production build, the new `graphing-three-controls` among them | 159 of 160 pass; the other (`graphing-minimum-visible`, the editor's selection colour) fails on `main` too. One Guide test expected an old sentence; its words were changed and the spec ran again |
| Every control of Graphing and Settings is in the Guide's list | nothing missing, nothing listed that is not there |
| Contrast on the light background, ten states of the page | 0 of 203 words and controls below 4.5:1 |
| The tester's independent readings of picked points | 290 on ten surfaces and 54 on crossing surfaces, all right to the digits shown |
| The reviewer's check of proved numbers against 60-digit arithmetic | 8,000, none wrong |
| Phones: 390 × 780, 360 × 640, 780 × 390, 640 × 360, with and without the arrow buttons | nothing covers anything else, nothing leaves the picture |
| Speed, turning, four alternated runs of each build | script 115 ms in 120 steps, `main` 266 ms |
| Speed, slider moves from the same camera, alternated runs | the app's own work is equal: script 205 ms in 120 steps, `main` 204 ms; layout 38 and 38 ms. Waiting for the software renderer: 1,953 and 1,905 ms |
| Planted faults, one at a time in separate copies | 109 of 109 caught |
| Type check, eslint, stylelint, dead code, file sizes, license headers, colour literals, graph contracts with the boundary ratchet, memory protocol, whitespace, and the pull request's other static checks | pass |
| The same steps in both builds, side by side | four scenes compared by eye, on a computer, a phone and the light background |

`test:golden` was not finished here (stopped at 110 seconds); the pull request runs it.
