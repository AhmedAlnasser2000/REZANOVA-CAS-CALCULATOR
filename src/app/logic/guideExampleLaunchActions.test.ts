import { describe, expect, it, vi } from 'vitest';
import { getGuideArticle } from '../../lib/guide/content';
import type { GuideExample } from '../../types/calculator';
import { launchGuideExampleDestination } from './guideExampleLaunchActions';

type LaunchDeps = Parameters<typeof launchGuideExampleDestination>[1];

function guideExample(articleId: string, exampleId: string): GuideExample {
  const article = getGuideArticle(articleId);
  const example = article?.examples.find((candidate) => candidate.id === exampleId);

  if (!example) {
    throw new Error(`Missing Guide example ${articleId}/${exampleId}`);
  }

  return example;
}

function createDeps(routeResult = true): LaunchDeps {
  return {
    applyCalculusSeed: vi.fn(),
    clearDisplayOutcome: vi.fn(),
    closeHistoryPanel: vi.fn(),
    closeLauncher: vi.fn(),
    openCalculusScreen: vi.fn(),
    routeToModeDestination: vi.fn((_mode, applyDestination) => {
      if (routeResult) {
        applyDestination();
      }
      return routeResult;
    }),
    setClipboardNotice: vi.fn(),
  };
}

function expectCommonLaunchPrep(deps: LaunchDeps) {
  expect(deps.closeLauncher).toHaveBeenCalledTimes(1);
  expect(deps.closeHistoryPanel).toHaveBeenCalledTimes(1);
}

describe('launchGuideExampleDestination', () => {
  it('routes Calculus Guide examples into the requested Calculus screen and seed', () => {
    const deps = createDeps();
    const example = guideExample('calculus-derivatives', 'calc-derivative-function-power');

    launchGuideExampleDestination(example, deps);

    expectCommonLaunchPrep(deps);
    expect(deps.routeToModeDestination).toHaveBeenCalledWith('calculus', expect.any(Function));
    expect(deps.openCalculusScreen).toHaveBeenCalledWith('derivative');
    expect(deps.applyCalculusSeed).toHaveBeenCalledWith(
      'derivative',
      expect.objectContaining({
        bodyLatex: expect.stringContaining('\\sin^2'),
      }),
    );
    expect(deps.clearDisplayOutcome).toHaveBeenCalledTimes(1);
  });

  it('announces nothing when routing refuses a locked Calculus example', () => {
    const deps = createDeps(false);

    launchGuideExampleDestination(guideExample('calculus-derivatives', 'calc-derivative-function-power'), deps);

    expect(deps.openCalculusScreen).not.toHaveBeenCalled();
    expect(deps.setClipboardNotice).not.toHaveBeenCalled();
  });

  it.each([
    ['basics-keyboard', 'basics-fraction', 'calculate'],
    ['trig-period-phase', 'trig-period-phase-sine', 'trigonometry'],
    ['statistics-inference', 'statistics-inference-mean', 'statistics'],
    ['geometry-coordinate', 'geometry-distance', 'geometry'],
    ['linear-algebra-matrix-vector', 'linear-open-matrix', 'matrix'],
    ['linear-algebra-matrix-vector', 'linear-open-vector', 'vector'],
  ])('hands %s/%s to routing, which refuses the removed %s workspace', (articleId, exampleId, mode) => {
    const deps = createDeps(false);

    launchGuideExampleDestination(guideExample(articleId, exampleId), deps);

    expectCommonLaunchPrep(deps);
    expect(deps.routeToModeDestination).toHaveBeenCalledWith(mode, deps.clearDisplayOutcome);
    expect(deps.openCalculusScreen).not.toHaveBeenCalled();
    expect(deps.setClipboardNotice).not.toHaveBeenCalled();
  });
});
