import { describe, expect, it, vi } from 'vitest';
import { executePrimaryActionWithDeps } from './primaryActionRouter';

function createDeps(): Parameters<typeof executePrimaryActionWithDeps>[0] {
  return {
    isLauncherOpen: false,
    currentMode: 'calculus',
    guideRouteScreen: 'home' as const,
    isCalculusMenuOpen: false,
    openSelectedLauncherEntry: vi.fn(),
    launchGuideExample: vi.fn(),
    openSelectedGuideEntry: vi.fn(),
    openSelectedCalculusMenuEntry: vi.fn(),
    runCalculusAction: vi.fn(),
  };
}

describe('primaryActionRouter', () => {
  it('runs the Calculus action, or opens its menu entry while the menu is open', () => {
    const deps = createDeps();
    executePrimaryActionWithDeps(deps);
    expect(deps.runCalculusAction).toHaveBeenCalledTimes(1);

    deps.isCalculusMenuOpen = true;
    executePrimaryActionWithDeps(deps);
    expect(deps.openSelectedCalculusMenuEntry).toHaveBeenCalledTimes(1);
  });

  it('opens the launcher selection first, then Guide entries or examples', () => {
    const deps = createDeps();
    deps.isLauncherOpen = true;
    executePrimaryActionWithDeps(deps);
    expect(deps.openSelectedLauncherEntry).toHaveBeenCalledTimes(1);

    deps.isLauncherOpen = false;
    deps.currentMode = 'guide';
    executePrimaryActionWithDeps(deps);
    expect(deps.openSelectedGuideEntry).toHaveBeenCalledTimes(1);

    deps.guideRouteScreen = 'article';
    executePrimaryActionWithDeps(deps);
    expect(deps.launchGuideExample).toHaveBeenCalledTimes(1);
  });

  it.each(['calculate', 'equation', 'trigonometry', 'statistics', 'geometry', 'table', 'matrix', 'vector'] as const)(
    'does nothing in the removed %s mode',
    (mode) => {
      const deps = createDeps();
      deps.currentMode = mode;
      executePrimaryActionWithDeps(deps);
      expect(deps.runCalculusAction).not.toHaveBeenCalled();
      expect(deps.openSelectedGuideEntry).not.toHaveBeenCalled();
    },
  );
});
