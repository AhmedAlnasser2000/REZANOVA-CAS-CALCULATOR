import type { ModeId } from '../../types/calculator';
import { MODE_LABELS } from '../../lib/navigation/menu';
import type { CompartmentId } from '../../lib/compartments/manifest';

export type WorkspaceCompartmentSurface = {
  compartmentId: CompartmentId;
  compartmentLabel: string;
  surfaceLabel: string;
};

/**
 * The compartment that owns the calculator shell's current surface. Guide and old Calculus keep their own; every mode
 * whose workspace G1 STRIP1 removed (2026-12-04), including the hidden 'calculate' mode the shell holds while pages are
 * open, resolves to the App Shell.
 */
export function resolveWorkspaceCompartment(
  currentMode: ModeId,
  isLauncherOpen: boolean,
): WorkspaceCompartmentSurface {
  if (isLauncherOpen) {
    return {
      compartmentId: 'app-shell',
      compartmentLabel: 'App Shell',
      surfaceLabel: 'Launcher workspace',
    };
  }

  if (currentMode === 'guide' || currentMode === 'calculus') {
    return {
      compartmentId: currentMode,
      compartmentLabel: MODE_LABELS[currentMode],
      surfaceLabel: `${MODE_LABELS[currentMode]} workspace`,
    };
  }

  return {
    compartmentId: 'app-shell',
    compartmentLabel: 'App Shell',
    surfaceLabel: `${MODE_LABELS[currentMode]} workspace`,
  };
}
