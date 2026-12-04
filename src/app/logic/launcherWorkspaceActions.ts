import type { LauncherAppEntry } from '../../types/calculator';

type LauncherWorkspaceLaunchDeps = {
  openNewIntegration?: () => void;
  openNewEquation?: () => void;
};

/**
 * Opens the page a launcher leaf names. Only the rebuilt pages open: every calculator-shell leaf stays listed, greyed,
 * with the "being rebuilt" sign, and launching it does nothing (EQUATION-RECONSTRUCTION-CLOSEOUT1 PR B; G1 STRIP1
 * removed the workspaces behind those leaves on 2026-12-04).
 */
export function launchWorkspaceEntryFromLauncher(
  entry: LauncherAppEntry,
  deps: LauncherWorkspaceLaunchDeps,
) {
  if (entry.launch.mode === 'calculus' && entry.launch.workspace === 'new-integration') {
    deps.openNewIntegration?.();
    return;
  }
  if (entry.launch.mode === 'equation' && entry.launch.workspace === 'new-equation') {
    deps.openNewEquation?.();
  }
}
