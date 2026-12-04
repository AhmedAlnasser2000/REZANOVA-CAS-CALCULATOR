import { type RefObject, useEffect } from 'react';
import type { MathfieldElement } from 'mathlive';
import { isCalculusMode } from '../../lib/calculus/calculus-identity';
import type { CalculusRouteMeta } from '../../lib/calculus/workspace/navigation';
import type {
  CalculusScreen,
  GuideRouteMeta,
  ModeId,
} from '../../types/calculator';

type InputRef = RefObject<HTMLInputElement | null>;
type MathfieldRef = RefObject<MathfieldElement | null>;
type PanelRef = RefObject<HTMLDivElement | null>;

/**
 * Moves focus to the calculator shell's current route target. Only old Calculus and Guide still use the shell: G1
 * STRIP1 (2026-12-04) removed the other workspaces, and OLD-CODE-REMOVAL removes Calculus with the shell.
 */
type UseShellFocusRuntimeOptions = {
  activeFieldRef: MathfieldRef;
  calculusRouteMeta: CalculusRouteMeta | null;
  calculusScreen: CalculusScreen;
  calculusFiniteLimitFieldRef: MathfieldRef;
  calculusInfiniteLimitFieldRef: MathfieldRef;
  calculusMenuPanelRef: PanelRef;
  currentMode: ModeId;
  firstOrderOdeLhsFieldRef: MathfieldRef;
  guideMenuPanelRef: PanelRef;
  guideRouteMeta: GuideRouteMeta | null;
  guideSearchInputRef: InputRef;
  historyOpen: boolean;
  isLauncherOpen: boolean;
  maclaurinFieldRef: MathfieldRef;
  mainFieldRef: MathfieldRef;
  numericIvpFieldRef: MathfieldRef;
  partialDerivativeFieldRef: MathfieldRef;
  secondOrderA2Ref: InputRef;
  sideSurfaceOverlayOpen: boolean;
  taylorFieldRef: MathfieldRef;
};

const CALCULUS_MAIN_EDITOR_SCREENS: ReadonlySet<CalculusScreen> = new Set<CalculusScreen>([
  'derivative',
  'derivativePoint',
  'implicitDerivative',
  'indefiniteIntegral',
  'definiteIntegral',
  'improperIntegral',
  'limit',
  'laplace',
]);

export function useShellFocusRuntime({
  activeFieldRef,
  calculusRouteMeta,
  calculusScreen,
  calculusFiniteLimitFieldRef,
  calculusInfiniteLimitFieldRef,
  calculusMenuPanelRef,
  currentMode,
  firstOrderOdeLhsFieldRef,
  guideMenuPanelRef,
  guideRouteMeta,
  guideSearchInputRef,
  historyOpen,
  isLauncherOpen,
  maclaurinFieldRef,
  mainFieldRef,
  numericIvpFieldRef,
  partialDerivativeFieldRef,
  secondOrderA2Ref,
  sideSurfaceOverlayOpen,
  taylorFieldRef,
}: UseShellFocusRuntimeOptions) {
  const guideFocusTarget = guideRouteMeta?.focusTarget ?? null;
  const guideFocusRouteKey = guideRouteMeta
    ? `${guideRouteMeta.focusTarget}:${guideRouteMeta.breadcrumb.join('/')}`
    : null;

  useEffect(() => {
    if (isLauncherOpen || historyOpen || sideSurfaceOverlayOpen) {
      return;
    }

    const focusField = (fieldRef: MathfieldRef) => {
      fieldRef.current?.focus?.();
      activeFieldRef.current = fieldRef.current;
    };

    const timer = window.setTimeout(() => {
      if (isCalculusMode(currentMode) && calculusRouteMeta) {
        if (calculusRouteMeta.focusTarget === 'menu') {
          calculusMenuPanelRef.current?.focus();
          return;
        }

        if (CALCULUS_MAIN_EDITOR_SCREENS.has(calculusScreen)) {
          focusField(mainFieldRef);
          return;
        }

        if (calculusScreen === 'finiteLimit') {
          focusField(calculusFiniteLimitFieldRef);
          return;
        }

        if (calculusScreen === 'infiniteLimit') {
          focusField(calculusInfiniteLimitFieldRef);
          return;
        }

        if (calculusScreen === 'maclaurin') {
          focusField(maclaurinFieldRef);
          return;
        }

        if (calculusScreen === 'taylor') {
          focusField(taylorFieldRef);
          return;
        }

        if (calculusScreen === 'partialDerivative') {
          focusField(partialDerivativeFieldRef);
          return;
        }

        if (calculusScreen === 'odeFirstOrder') {
          focusField(firstOrderOdeLhsFieldRef);
          return;
        }

        if (calculusScreen === 'odeSecondOrder') {
          secondOrderA2Ref.current?.focus();
          return;
        }

        if (calculusScreen === 'odeNumericIvp') {
          focusField(numericIvpFieldRef);
        }
        return;
      }

      if (currentMode === 'guide' && guideFocusTarget === 'menu') {
        guideMenuPanelRef.current?.focus();
        return;
      }

      if (currentMode === 'guide' && guideFocusTarget === 'search') {
        guideSearchInputRef.current?.focus();
      }
    }, 0);
    return () => window.clearTimeout(timer);
  }, [
    activeFieldRef,
    calculusRouteMeta,
    calculusScreen,
    calculusFiniteLimitFieldRef,
    calculusInfiniteLimitFieldRef,
    calculusMenuPanelRef,
    currentMode,
    firstOrderOdeLhsFieldRef,
    guideMenuPanelRef,
    guideFocusRouteKey,
    guideFocusTarget,
    guideSearchInputRef,
    historyOpen,
    isLauncherOpen,
    maclaurinFieldRef,
    mainFieldRef,
    numericIvpFieldRef,
    partialDerivativeFieldRef,
    secondOrderA2Ref,
    sideSurfaceOverlayOpen,
    taylorFieldRef,
  ]);
}
