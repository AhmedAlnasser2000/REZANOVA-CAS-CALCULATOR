import type {
  CalculusScreen,
  GuideRoute,
} from '../../types/calculator';

/** Opens the Guide article for old Calculus's current screen; the other workspaces' openers went with G1 STRIP1. */
export function createModeGuideOpeners(deps: {
  calculusScreen: CalculusScreen;
  openGuideRoute: (route: GuideRoute) => void;
  openGuideArticle: (articleId: string) => void;
  openGuidePage?: () => void;
  setMode: (mode: 'guide') => void;
}) {
  function openGuideSurface() {
    if (deps.openGuidePage) {
      deps.openGuidePage();
      return;
    }
    deps.setMode('guide');
  }

  function openCalculusGuideForScreen(screen: CalculusScreen = deps.calculusScreen) {
    if (screen === 'home') {
      deps.openGuideRoute({ screen: 'domain', domainId: 'calculus' });
      openGuideSurface();
      return;
    }

    if (
      screen === 'derivativesHome'
      || screen === 'derivative'
      || screen === 'derivativePoint'
      || screen === 'implicitDerivative'
    ) {
      deps.openGuideArticle('calculus-derivatives');
      return;
    }

    if (screen === 'integralsHome' || screen === 'indefiniteIntegral' || screen === 'definiteIntegral' || screen === 'improperIntegral') {
      deps.openGuideArticle('calculus-integrals');
      return;
    }

    if (screen === 'limitsHome' || screen === 'limit' || screen === 'finiteLimit' || screen === 'infiniteLimit') {
      deps.openGuideArticle('calculus-limits');
      return;
    }

    if (screen === 'seriesHome' || screen === 'maclaurin' || screen === 'taylor') {
      deps.openGuideArticle('calculus-series');
      return;
    }

    if (screen === 'laplace') {
      deps.openGuideArticle('calculus-odes');
      return;
    }

    if (screen === 'partialsHome' || screen === 'partialDerivative') {
      deps.openGuideArticle('calculus-partials');
      return;
    }

    deps.openGuideArticle('calculus-odes');
  }

  return {
    openCalculusGuideForScreen,
  };
}
