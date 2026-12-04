import {
  MATHJSON_ROUTE_REGISTRY,
  type MathJsonRouteId,
} from './mathjson-route-registry';

export type CanonicalResultProducerVersion = 1 | 2 | 3 | 4 | 5 | 6 | 7;

export type CanonicalResultProducerVersionPolicy = {
  defaultVersion: CanonicalResultProducerVersion;
  selectorVersions: Readonly<Record<string, CanonicalResultProducerVersion>>;
};

export const FROZEN_V1_PRODUCER_ROUTE_IDS = [
  'calculus.integrals',
  'calculus.limits',
  'calculus.series-transforms',
  'calculus.partials',
  'calculus.ode-ivp',
] as const satisfies readonly MathJsonRouteId[];

const frozenV1Routes = new Set<string>(FROZEN_V1_PRODUCER_ROUTE_IDS);

// Producer gates may add only the route defaults and selector overrides
// approved by a canonical-result milestone.
export const CANONICAL_RESULT_V2_DEFAULT_PRODUCER_ROUTES = (
  [
    // G1 STRIP1 retired every V2-default route with its workspace.
  ] as const satisfies readonly MathJsonRouteId[]
);

export const CANONICAL_RESULT_V2_PRODUCER_SELECTORS = (
  {
    'calculus.integrals': ['indefiniteIntegral:standard', 'indefiniteIntegral:error', 'newIntegration:standard', 'newIntegration:error'],
  } as const satisfies Partial<Record<MathJsonRouteId, readonly string[]>>
);

export const CANONICAL_RESULT_V3_PRODUCER_SELECTORS = (
  {
  } as const satisfies Partial<Record<MathJsonRouteId, readonly string[]>>
);

export const CANONICAL_RESULT_V4_PRODUCER_SELECTORS = (
  {
    'calculus.integrals': ['indefiniteIntegral:special-function'],
  } as const satisfies Partial<Record<MathJsonRouteId, readonly string[]>>
);

// Temporary migration inventory; removed with historical version dispatch at retirement.
export const CANONICAL_RESULT_CURRENT_PRODUCER_ROUTES = (
  [
    'graphing.analysis',
  ] as const satisfies readonly MathJsonRouteId[]
);
const currentRoutes = new Set<string>(CANONICAL_RESULT_CURRENT_PRODUCER_ROUTES);

const v2DefaultRoutes = new Set<string>(CANONICAL_RESULT_V2_DEFAULT_PRODUCER_ROUTES);
const v2Selectors = CANONICAL_RESULT_V2_PRODUCER_SELECTORS as Partial<
  Record<MathJsonRouteId, readonly string[]>
>;
const v3Selectors = CANONICAL_RESULT_V3_PRODUCER_SELECTORS as Partial<
  Record<MathJsonRouteId, readonly string[]>
>;
const v4Selectors = CANONICAL_RESULT_V4_PRODUCER_SELECTORS as Partial<
  Record<MathJsonRouteId, readonly string[]>
>;

export const CANONICAL_RESULT_PRODUCER_VERSION_REGISTRY = Object.freeze(
  Object.fromEntries(
    (Object.keys(MATHJSON_ROUTE_REGISTRY) as MathJsonRouteId[]).map((routeId) => [
      routeId,
      {
        defaultVersion: currentRoutes.has(routeId) ? 7 : v2DefaultRoutes.has(routeId) || !frozenV1Routes.has(routeId)
          ? 2
          : 1,
        selectorVersions: Object.freeze(Object.fromEntries([
          ...(v2Selectors[routeId] ?? []).map((selector) => [selector, 2] as const),
          ...(v3Selectors[routeId] ?? []).map((selector) => [selector, 3] as const),
          ...(routeId === 'calculus.integrals' ? [['newIntegration:root-log', 5] as const] : []),
          ...(v4Selectors[routeId] ?? []).map((selector) => [selector, 4] as const),
        ])),
      },
    ]),
  ),
) as Readonly<Record<MathJsonRouteId, CanonicalResultProducerVersionPolicy>>;

export function canonicalResultVersionForProducer(input: {
  routeId: MathJsonRouteId;
  selector?: string;
}): CanonicalResultProducerVersion {
  const policy = CANONICAL_RESULT_PRODUCER_VERSION_REGISTRY[input.routeId];
  if (!policy) {
    throw new Error('Unknown canonical result producer route: ' + input.routeId + '.');
  }
  if (currentRoutes.has(input.routeId)) return 7;
  if (input.selector) {
    const selectedVersion = policy.selectorVersions[input.selector];
    if (selectedVersion !== undefined) return selectedVersion;
  }
  return policy.defaultVersion;
}
