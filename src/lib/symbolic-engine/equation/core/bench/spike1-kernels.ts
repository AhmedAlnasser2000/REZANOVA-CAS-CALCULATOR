// W0A-2 SPIKE1: the three timed kernels on today's TypeScript engine (benchmark code; no production caller).
// A case is prepared once (inputs parsed into engine values) and then run with a fresh metered context each time,
// so per-context caches never carry over between timed runs. Outputs are canonical JSON text that the Rust port
// (crates/rezanova-equation) must reproduce exactly.
import { ExecutionContext } from '../execution';
import { ZZ } from '../algebra/domain';
import { factorZ } from '../algebra/factor';
import { PolynomialRing } from '../algebra/polynomial';
import type { Rational } from '../algebra/rational';
import { rational } from '../algebra/rational';
import { realRoots, isRationalRoot, type RealRootOf } from '../algebraic/root-of';
import { derivativeIn, fromTerms, resultant, type RPoly } from '../cad/recursive';
import { signAtPoint } from '../cad/sign';
import { groebner, normalize, type Poly } from '../systems/groebner';
import type { ExactValue } from '../representation/evaluate';

export interface SpikeTerm { readonly e: readonly number[]; readonly c: string }
export type SpikeCase =
  | { readonly id: string; readonly kernel: 'factor'; readonly size: string; readonly coefficients: readonly string[] }
  | {
    readonly id: string; readonly kernel: 'cad'; readonly size: string; readonly n: number;
    readonly f: readonly SpikeTerm[]; readonly g: readonly SpikeTerm[]; readonly h: readonly SpikeTerm[];
    /** Univariate polynomials (ascending) whose first real root gives coordinates 2..n. */
    readonly coordinates: readonly (readonly string[])[];
  }
  | { readonly id: string; readonly kernel: 'groebner'; readonly size: string; readonly vars: number; readonly polys: readonly (readonly SpikeTerm[])[] };

/** A budget far above any spike case: the meter runs exactly as in production, it just never stops a case. */
const SPIKE_RESOURCES = { work: Number.MAX_SAFE_INTEGER, allocation: Number.MAX_SAFE_INTEGER };
export const freshContext = () => new ExecutionContext(SPIKE_RESOURCES);

const ratText = (q: Rational) => `${q.numerator}/${q.denominator}`;
const tree = (a: RPoly): unknown => (typeof a === 'bigint' ? a.toString() : a.map(tree));

function parseRational(ctx: ExecutionContext, s: string): Rational {
  const [n, d] = s.split('/');
  return rational(ctx, BigInt(n), BigInt(d ?? '1'));
}

export interface PreparedCase { readonly id: string; run(): string }

export function prepareSpikeCase(c: SpikeCase): PreparedCase {
  const setup = freshContext();
  if (c.kernel === 'factor') {
    const coefficients = c.coefficients.map(BigInt);
    return {
      id: c.id,
      run() {
        const ctx = freshContext();
        const z = new PolynomialRing(ZZ, 'x');
        const r = factorZ(ctx, z, z.make(ctx, coefficients));
        return JSON.stringify({
          unit: ratText(r.unit),
          factors: r.factors.map(f => ({ c: f.factor.coefficients.map(String), m: f.multiplicity })),
        });
      },
    };
  }
  if (c.kernel === 'cad') {
    const terms = (list: readonly SpikeTerm[]) => list.map(t => ({ exps: [...t.e], c: BigInt(t.c) }));
    const f = fromTerms(setup, terms(c.f), c.n), g = fromTerms(setup, terms(c.g), c.n), h = fromTerms(setup, terms(c.h), c.n);
    const coordinates = c.coordinates.map(p => p.map(BigInt));
    return {
      id: c.id,
      run() {
        const ctx = freshContext();
        const z = new PolynomialRing(ZZ, 'x');
        // Projection: the resultant in xₙ, then (for three variables) the discriminant-type resultant in x₂.
        const chain: RPoly[] = [resultant(ctx, f, g, c.n)];
        if (c.n === 3) chain.push(resultant(ctx, chain[0], derivativeIn(ctx, chain[0], 2, 2), 2));
        const base = chain[chain.length - 1] as readonly bigint[];
        const roots = realRoots(ctx, z.make(ctx, [...base])).map(r => r.root);
        const others = coordinates.map(p => realRoots(ctx, z.make(ctx, p))[0].root);
        const value = (r: RealRootOf): ExactValue => (isRationalRoot(r) ? { kind: 'rational', value: r.lo } : { kind: 'algebraic', root: r });
        const signs = roots.map(a => signAtPoint(ctx, h, c.n, [value(a), ...others.map(value)]));
        return JSON.stringify({
          chain: chain.map(tree),
          roots: roots.map(r => ({ p: r.poly.coefficients.map(String), lo: ratText(r.lo), hi: ratText(r.hi) })),
          signs,
        });
      },
    };
  }
  const polys: Poly[] = c.polys.map(p => normalize(setup, 'grevlex', p.map(t => ({ e: [...t.e], c: parseRational(setup, t.c) }))));
  return {
    id: c.id,
    run() {
      const ctx = freshContext();
      const basis = groebner(ctx, 'grevlex', polys);
      return JSON.stringify({ basis: basis.map(b => b.p.map(t => ({ e: [...t.e], c: ratText(t.c) }))) });
    },
  };
}
