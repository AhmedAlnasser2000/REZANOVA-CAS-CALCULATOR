import { describe, expect, it } from 'vitest';
import { HISTORY_REPLAY_WORKSPACES } from './fixture-contract';
import { HISTORY_REPLAY_FIXTURE_FILES, HISTORY_REPLAY_FIXTURES } from './fixtures';
import { runHistoryReplayHarness } from './replay-harness';

// G1 STRIP1 (2026-12-04) removed the seven other workspaces' fixtures with their workspaces; old Calculus's 20 stay
// until OLD-CODE-REMOVAL.
const expectedCounts = {
  calculus: 20,
} as const;

describe('History replay ratchet', () => {
  it('keeps 20 unique versioned sanitized fixtures at the approved distribution', () => {
    expect(HISTORY_REPLAY_FIXTURE_FILES).toHaveLength(1);
    expect(HISTORY_REPLAY_FIXTURES).toHaveLength(20);
    expect(new Set(HISTORY_REPLAY_FIXTURES.map((fixture) => fixture.id)).size).toBe(20);

    for (const workspace of HISTORY_REPLAY_WORKSPACES) {
      const fixtures = HISTORY_REPLAY_FIXTURES.filter((fixture) => fixture.workspace === workspace);
      expect(fixtures).toHaveLength(expectedCounts[workspace]);
      expect(fixtures.every((fixture) => fixture.snapshot.version === 1)).toBe(true);
    }
  });

  it('hard-compares migrated workspace LaTeX while retaining report-only families', async () => {
    const report = await runHistoryReplayHarness();
    expect(report.fixtureCount).toBe(20);
    expect(report.hardLatexFixtureCount).toBe(20);
    expect(report.reportOnlyLatexFixtureCount).toBe(0);
    expect(report.hardFailures).toEqual([]);
    expect(Array.isArray(report.latexDifferences)).toBe(true);
  }, 60_000);
});
