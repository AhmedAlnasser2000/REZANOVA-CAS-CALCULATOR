# GUIDE-LINKS1 · verification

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

| Check | Result |
| --- | --- |
| Tests this change selects | 103 unit and 170 page tests passed, and 91 Guide tests. Notebook's and Integration's full suites are left to CI; their tests that name a link passed |
| Browser, Chromium | 116 tests: every Guide spec, all four Equation specs, security policy, offline use, canaries, History |
| Control census | at 1280 pixels and on a 360 px touch phone: every drawn control is listed, and every listed one is drawn |
| Pictures of the built pages | Equation, Graphing, Integration, History, Settings and Notebook's File view at 1280 and 390 pixels; nothing runs off the page |
| Type check, lint, 16 static checks | clean |
| A planted Guide button in Graphing | caught twice: by the source scan and by the census |
| A planted change of an explained message | caught by the new test |

Not verified here: CI on GitHub (runs on the pull request), WebKit, the desktop app, a physical phone.
