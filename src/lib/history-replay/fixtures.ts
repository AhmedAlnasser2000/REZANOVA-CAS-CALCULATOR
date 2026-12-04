import calculus from './fixtures/v1/calculus.json';
import type { HistoryReplayFixtureFile } from './fixture-contract';

export const HISTORY_REPLAY_FIXTURE_FILES = [
  calculus,
] as unknown as readonly HistoryReplayFixtureFile[];

export const HISTORY_REPLAY_FIXTURES = HISTORY_REPLAY_FIXTURE_FILES.flatMap(
  (file) => file.fixtures.map((fixture) => ({
    ...fixture,
    latexComparison: fixture.latexComparison ?? file.latexComparison ?? 'report-only',
  })),
);
