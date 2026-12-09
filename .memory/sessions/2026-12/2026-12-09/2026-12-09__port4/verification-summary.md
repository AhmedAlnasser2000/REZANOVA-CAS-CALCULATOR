# Verification summary — Integration PORT4

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-5
- verified_by_agent_family: opus-5.5
- attribution_basis: live

## G0

- **Read-only:** neither run touched a tracked file; the capture wrapped the kernel's functions in memory as the tests loaded them (a Vite plugin in the scratch config), so no kernel file was edited or reverted. The scripts, coverage data and captured cases stay in `.task_tmp/port4-g0/`.
- **The measurement run:** 216 test files (the three slow cases never run), 211 pass and the five `*-measurements` files are skipped unless asked for; 1,787 tests, 45 minutes.
- **The capture run:** the same 216 files once more, 211 pass and the five measurement files skipped, 1,787 tests, 15 minutes; 17,446 distinct cases kept (47 problems), counted by gate in the spec's G0 section; `git status` afterwards lists only the records.
- **Records:** `npm run test:memory-protocol` and `npm run test:file-sizes` pass.
