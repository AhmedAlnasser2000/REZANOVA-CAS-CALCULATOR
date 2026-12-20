# DISCOVERY2 — 2026-12-20

## Attribution

- primary_agent: codex
- primary_agent_model: gpt-6
- primary_agent_family: sol
- recorded_by_agent: codex
- recorded_by_agent_model: gpt-6
- recorded_by_agent_family: sol
- verified_by_agent: codex
- verified_by_agent_model: gpt-6
- verified_by_agent_family: sol
- attribution_basis: live

## Production baseline (backend)

- 2026-12-20 UTC. Cloudflare Workers Builds for rezanova-cas-calculator at 8be0295844fddbc9eeeb96b361da0912f8fdcae6 ran 06:15:48 to 06:23:28 and succeeded. Before completion the crawler URLs returned the old HTML shell.
- HTTPS GET on rezanova-cas.com at 06:24:18 (MISS) and 06:24:37 (HIT). All four responses returned 200. The root HTML has canonical https://rezanova-cas.com/ and JSON-LD identity https://rezanova-cas.com/#software. No X-Robots-Tag or robots meta restriction seen.
- robots.txt and llms.txt returned text/plain. sitemap.xml returned application/xml with one location, https://rezanova-cas.com/. All three bodies matched the merged public files exactly. The wildcard group allows / and points to that sitemap. Actual bot access depends on edge rules.
- The owner confirmed Google domain ownership through Cloudflare and successful import into Bing Webmaster Tools. Google Public DNS returned the verification TXT record. Keep that record in place.
- Search visibility and performance metrics have not been measured. A successful fetch or submission alone does not establish indexing.

- 2026-12-20. The owner's Google Search Console detail view shows successful processing of https://rezanova-cas.com/sitemap.xml, last read December 20, one page discovered. The list screenshot shows a conflicting fetch error and zero pages. The aggregate Page indexing report is processing. Do not count a discovered URL as indexed.
- Bing Webmaster Tools sitemap details provided by the owner show successful processing on December 20 and one URL discovered. Bing URL Inspection shows the homepage was discovered July 23, 2026 but has not been crawled or indexed. The report does not identify a cause.
- Google URL Inspection for https://rezanova-cas.com/ shows the page is indexed and served over HTTPS. The screenshot does not establish the date of the indexed copy or whether Google has recrawled the updated metadata.
- Cloudflare dashboard screenshot shows Search, Training and Agents set to Allow (do not block) with Bot Preference Sync off. No policy change made. This does not establish an actual OAI-SearchBot fetch or exclude a challenge elsewhere.
- The owner’s Bing Live URL test at 09:35 reports that the homepage can be indexed. Bing flags a short title and missing H1. The initial HTML uses the exact title enforced by tools/check-app-identity.test.mjs and the H1 is inside noscript. No indexing request or inclusion is confirmed by this test.

## Browser identity and initial heading (ui)

- The incoming page now contains the heading outside noscript. React replaces the introduction with Equation on a fresh session. The Tauri host restores the short title. The fallback gained margins and a theme-aware link.
- Local production Vite build and service worker generation with existing Wasm artifacts. Four focused Chromium checks passed on isolated port 48739 (web title and single heading, simulated Tauri title, no JavaScript, crawler files under the worker). Inspected 360 and 1280 px views with scripting enabled and disabled. One H1 each, no horizontal overflow. Evidence in .task_tmp/discovery2/.
- Incremental app and e2e TypeScript, focused ESLint and Stylelint, app identity, offline plan, colour literals, file sizes, memory and diff checks passed. No packaged desktop run. Production deployment and Bing reassessment are outstanding.
