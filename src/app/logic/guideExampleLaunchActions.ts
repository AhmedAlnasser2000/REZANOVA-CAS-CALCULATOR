import { isCalculusMode } from '../../lib/calculus/calculus-identity';
import type {
  CalculusScreen,
  GuideExample,
  ModeId,
} from '../../types/calculator';

type GuideExampleLaunchDeps = {
  applyCalculusSeed: (screen: CalculusScreen, seed: GuideExample['launch']['calculusSeed']) => void;
  clearDisplayOutcome: () => void;
  closeHistoryPanel: () => void;
  closeLauncher: () => void;
  openCalculusScreen: (screen: CalculusScreen) => void;
  /** Returns false when the mode is refused; a workspace being rebuilt shows its "being rebuilt" notice. */
  routeToModeDestination: (mode: ModeId, applyDestination: () => void) => boolean;
  setClipboardNotice: (notice: string | null) => void;
};

/**
 * Sends a Guide example to its tool. The examples stay listed, but every tool they name is a calculator-shell
 * workspace being rebuilt, so routing refuses them with the "being rebuilt" notice. Old Calculus keeps its
 * screen-and-seed route until OLD-CODE-REMOVAL; it is locked too. G1 STRIP1 (2026-12-04) removed the routes into
 * Calculate, the old Equation, Trigonometry, Statistics, Geometry, Table, Matrix and Vector.
 */
export function launchGuideExampleDestination(
  example: GuideExample | undefined,
  deps: GuideExampleLaunchDeps,
) {
  if (!example) {
    return;
  }

  deps.closeLauncher();
  deps.closeHistoryPanel();

  const launch = example.launch;
  const loadsExpression = launch.kind === 'load-expression';
  if (loadsExpression && !launch.latex.trim()) {
    return;
  }

  if (isCalculusMode(launch.targetMode)) {
    const screen = launch.calculusScreen ?? 'home';
    const opened = deps.routeToModeDestination('calculus', () => {
      deps.openCalculusScreen(screen);
      deps.applyCalculusSeed(screen, launch.calculusSeed);
      deps.clearDisplayOutcome();
    });
    if (opened) {
      deps.setClipboardNotice(launch.label ?? (loadsExpression ? 'Example loaded' : 'Opened in tool'));
    }
    return;
  }

  deps.routeToModeDestination(launch.targetMode, deps.clearDisplayOutcome);
}
