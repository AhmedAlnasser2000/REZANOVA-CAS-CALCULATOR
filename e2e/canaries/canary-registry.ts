import type {
  LauncherLeafId,
  OutputStyle,
} from '../../src/types/calculator';

export type ComputationalWorkspaceId = Exclude<LauncherLeafId, 'labs'>;

/**
 * Launcher leaves without browser canaries, each with its reason. New Integration is owned by the Integration program
 * and covered by its own specs (user decision, 2026-10-15).
 */
export const CANARY_EXEMPT_WORKSPACES: Partial<Record<ComputationalWorkspaceId, string>> = {
  'new-integration': 'Covered by e2e/new-integration.spec.ts and e2e/new-integration-exponential.spec.ts.',
};

/** The angle unit left the settings with G1 STRIP1 (2026-12-04); output style is the one setting a canary pins. */
export type CanarySettings = {
  outputStyle: OutputStyle;
};

export type CanaryExpectation =
  | {
      surface: 'answer';
      rawLatexIncludes: readonly string[];
      visibleTextIncludes?: readonly string[];
    }
  | {
      /** New Equation: the outcome kind, the verified flag, and the plain text that Copy text writes. */
      surface: 'new-equation';
      outcome: 'solved' | 'empty';
      copyText: string;
    };

/**
 * G1 STRIP1 (2026-12-04) removed the Calculate, Trigonometry, Geometry, Statistics, Matrix, Vector and Table workspaces,
 * so their canaries and drivers left with them (see canary-floor.json's retired section). Old Calculus's cases stay,
 * unrun while it is locked, until OLD-CODE-REMOVAL.
 */
export type CanaryDriver =
  | { kind: 'new-equation'; inputLatex: string }
  | { kind: 'calculus'; tool: 'Derivative' | 'Integral'; inputLatex: string };

export type CanaryCase = {
  id: string;
  settings: CanarySettings;
  driver: CanaryDriver;
  expectation: CanaryExpectation;
};

export type WorkspaceCanary = {
  workspace: ComputationalWorkspaceId;
  label: string;
  cases: readonly CanaryCase[];
};

const EXACT: CanarySettings = { outputStyle: 'exact' };

export const WORKSPACE_CANARIES = [
  {
    workspace: 'new-equation',
    label: 'Equation',
    cases: [
      {
        id: 'new-equation-quadratic-two-roots',
        settings: EXACT,
        driver: { kind: 'new-equation', inputLatex: 'x^2-5x+6=0' },
        expectation: { surface: 'new-equation', outcome: 'solved', copyText: 'x = 2\nx = 3' },
      },
      {
        id: 'new-equation-linear-root',
        settings: EXACT,
        driver: { kind: 'new-equation', inputLatex: '3x+5=20' },
        expectation: { surface: 'new-equation', outcome: 'solved', copyText: 'x = 5' },
      },
    ],
  },
  {
    workspace: 'calculus',
    label: 'Calculus',
    cases: [
      {
        id: 'calculus-derivative-polynomial',
        settings: EXACT,
        driver: { kind: 'calculus', tool: 'Derivative', inputLatex: 'd/dx(x^2)' },
        expectation: { surface: 'answer', rawLatexIncludes: ['2x'] },
      },
      {
        id: 'calculus-integral-linear',
        settings: EXACT,
        driver: { kind: 'calculus', tool: 'Integral', inputLatex: 'x' },
        expectation: { surface: 'answer', rawLatexIncludes: ['\\frac{x^{2}}{2}+C'] },
      },
    ],
  },
] as const satisfies readonly WorkspaceCanary[];
