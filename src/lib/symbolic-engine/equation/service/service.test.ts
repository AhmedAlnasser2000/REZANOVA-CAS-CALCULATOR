import { describe as group, expect, it } from 'vitest';
import type { CanonicalEquationDocument } from '../../../../types/calculator/canonical-result-current';
import { autoTargets, checkRows, parseRow, pickOrder, equationRows } from '../../../new-equation/testing/latex-rows';
import type { BoundProblem } from '../../../input-language/contract';
import { problemRecord } from '../../../new-equation/problem-record';
import { DEFAULT_EQUATION_LIMITS, validEquationRequest, type EquationPreview, type EquationRequest } from '../../../new-equation/types';
import { verificationSummary } from '../../../new-equation/verification';
import { validateCanonicalResultDocument } from '../../../result-contract/current';
import { executeEquation } from './service';

const request = (rows: string[], targets: string[], over: Partial<EquationRequest> = {}): EquationRequest =>
  ({ ...equationRows(rows), targets, domain: 'real', limits: { ...DEFAULT_EQUATION_LIMITS }, digits: 6, ...over });
const solve = (rows: string[], targets?: string[], over: Partial<EquationRequest> = {}) =>
  executeEquation(request(rows, targets ?? autoTargets(rows.map(parseRow)), over));
const shown = (r: ReturnType<typeof solve>, style: 'exact' | 'decimal' | 'both' = 'exact') => r.presentations?.[style]?.plainText;
const v6 = (r: ReturnType<typeof solve>) => r.document as CanonicalEquationDocument;

group('New Equation rows', () => {
  it('reads relations, implicit products, constants and chains', () => {
    const r = parseRow('2x+e^{i\\pi}=1');
    expect(r.kind).toBe('relation');
    if (r.kind === 'relation') { expect(r.symbols).toEqual(['x']); expect(JSON.stringify(r.json)).toContain('ExponentialE'); expect(JSON.stringify(r.json)).toContain('ImaginaryUnit'); }
    const chain = parseRow('1<x<3');
    expect(chain.kind === 'relation' && chain.signs).toEqual(['order']);
    expect(parseRow('').kind).toBe('empty');
    expect(parseRow('\\placeholder{}').kind).toBe('empty');
  });

  it('names unreadable rows', () => {
    expect(parseRow('x=')).toEqual({ kind: 'error', message: 'This row is incomplete.' });
    expect(parseRow('x^2-1')).toEqual({ kind: 'error', message: 'Add a relation sign: =, ≠, <, ≤, > or ≥.' });
    expect(parseRow('x+\\placeholder{}=1').kind).toBe('error');
  });

  it('picks unknowns: x, y, z, t first, one per equation row', () => {
    expect(pickOrder(['b', 't', 'a', 'y', 'x'])).toEqual(['x', 'y', 't', 'a', 'b']);
    expect(autoTargets(['x^2=a', 'a>0'].map(parseRow))).toEqual(['x']);
    expect(autoTargets(['x^2+y^2=5', 'xy=2', 'x\\ne-1'].map(parseRow))).toEqual(['x', 'y']);
    expect(autoTargets(['a+b=1'].map(parseRow))).toEqual(['a']);
    expect(autoTargets(['x>1'].map(parseRow))).toEqual(['x']);
    // No equation: every free name (a region in x and y; x and a for x² < a).
    expect(autoTargets(['x^2+y^2<1', 'y>x'].map(parseRow))).toEqual(['x', 'y']);
    expect(autoTargets(['x^2<a'].map(parseRow))).toEqual(['x', 'a']);
  });

  it('checks before solving: inequalities over ℂ, stray assumptions, missing unknowns', () => {
    const rows = ['x^2=a', 'a>0'].map(parseRow);
    expect(checkRows(rows, ['x'], 'real').rows.map(r => r.kind)).toEqual(['relation', 'assumption']);
    const complex = checkRows(rows, ['x'], 'complex');
    expect(complex.orderOverComplex).toBe(true);
    expect(complex.ready).toBe(false);
    expect(checkRows(['x=1', 'b>0'].map(parseRow), ['x'], 'real').rows[1]).toEqual({ kind: 'error', message: 'b does not appear in the other rows.' });
    expect(checkRows(['x=1'].map(parseRow), ['z'], 'real').missingTargets).toEqual(['z']);
  });

  it('with no unknowns chosen, calls no Math row an assumption and asks for an unknown (PAGE-FIX)', () => {
    // The live-testing case: param k > 0 (a declared guard) beside kx = 1, after the last chip was removed.
    const guard = { ...parseRow('k>0'), declared: true as const };
    const rows = [guard, parseRow('kx=1')];
    const none = checkRows(rows, [], 'real');
    expect(none.rows.map(r => r.kind)).toEqual(['assumption', 'relation']);
    expect(none).toMatchObject({ ready: false, needsTarget: true, missingTargets: [] });
    expect(checkRows(rows, ['x'], 'real')).toMatchObject({ ready: true, needsTarget: false });
    // A closed statement still needs no unknown.
    const closed = checkRows([parseRow('\\forall x: x^2+1>0')], [], 'real');
    expect(closed).toMatchObject({ ready: true, needsTarget: false });
  });
});

group('New Equation service', () => {
  it('refuses the imaginary unit in Real mode in plain words, with no gate ID (PAGE-FIX)', () => {
    const r = solve(['x+iy=1'], ['x', 'y']);
    const outcome = v6(r).primary.outcome;
    expect(outcome).toMatchObject({ kind: 'unsupported' });
    const reason = (outcome as { reason: string }).reason;
    expect(reason).toBe('in Real mode, an equation with the imaginary unit is solved only for one unknown without parameters');
    expect(shown(r)).toBe('Not supported: in Real mode, an equation with the imaginary unit is solved only for one unknown without parameters');
    expect(shown(r)).not.toMatch(/[A-Z]{3,}-[A-Z0-9-]+\d/);
  });

  it('solves a quadratic exactly, with every style', () => {
    const r = solve(['x^2-5x+6=0']);
    expect(v6(r).primary.outcome.kind).toBe('solved');
    expect(shown(r)).toBe('x = 2\nx = 3');
    expect(r.rowNotes).toEqual([{ kind: 'relation' }]);
  });

  it('keeps decimals in the input exact', () => {
    expect(shown(solve(['0.5x=1.25']))).toBe('x = 5/2');
  });

  it('solves a system with an excluded point', () => {
    expect(shown(solve(['x^2+y^2=5', 'xy=2', 'x\\ne-1']))).toBe('(x, y) = (-2, -1)\n(x, y) = (1, 2)\n(x, y) = (2, 1)');
  });

  it('applies assumptions, and solves every case without them', () => {
    const assumed = solve(['x^2=a', 'a>0']);
    expect(shown(assumed)).toBe('Assuming a > 0\nx = √a\nx = -√a');
    expect(v6(assumed).primary.assumptions?.length).toBe(1);
    expect(assumed.rowNotes).toEqual([{ kind: 'relation' }, { kind: 'assumption' }]);
    // Two complementary cases read "If … / Otherwise" (TIDY1 step 4), the one with solutions first.
    expect(shown(solve(['x^2=a']))).toBe('If a ≥ 0:\n  x = √a\n  x = -√a\nOtherwise:\n  No solution');
    expect(shown(solve(['ax+1=0', 'a\\ne0']))).toBe('Assuming a ≠ 0\nx = -1/a');
  });

  it('refuses contradictory assumptions', () => {
    const r = solve(['x^2=a', 'a>1', 'a<0']);
    expect(r.document.outcomeKind).toBe('error');
    expect(r.document.error).toBe('These assumptions cannot all hold.');
  });

  it('shows the domain the engine applies', () => {
    expect(solve(['\\ln(x)+\\sqrt{x-1}=0']).domainConditions.map(c => c.text)).toEqual(expect.arrayContaining(['x > 0', 'x ≥ 1']));
  });

  it('reports non-answers and row errors plainly', () => {
    expect(v6(solve(['e^x+\\sin x=0'])).primary.outcome.kind).toMatch(/incomplete|undecided/);
    // Rows the page cannot read never reach the solver (the binder and the bridge refuse them); a row the solver
    // refuses names itself.
    const bad = solve(['x^2=1', 'b>0']);
    expect(bad.document.outcomeKind).toBe('error');
    expect(bad.rowNotes[1]).toEqual({ kind: 'error', message: 'b does not appear in the other rows.' });
    expect(solve(['x>1'], ['x'], { domain: 'complex' }).document.error).toBe('Inequalities need real numbers.');
  });

  it('stops on the work limit with a typed stop', () => {
    const r = solve(['x^5-x-1=0'], ['x'], { limits: { work: 2_000, allocation: DEFAULT_EQUATION_LIMITS.allocation } });
    const kind = r.document.primary?.kind === 'equation-outcome' ? v6(r).primary.outcome.kind : r.document.title;
    expect(['stopped', 'Stopped']).toContain(kind);
  });

  it('presents roots as decimals with their definition', () => {
    const r = solve(['x^5-x-1=0']);
    expect(shown(r, 'decimal')).toBe("x ≈ 1.167304\n  the real root of x^5 - x - 1 = 0");
  });

  it('words the verification line from the typed outcome', () => {
    expect(verificationSummary(v6(solve(['x^2=4'])))?.detail).toMatch(/^Each solution was substituted back/);
    expect(verificationSummary(v6(solve(['x^2=-1'])))?.detail).toMatch(/no value satisfies every row/);
    expect(verificationSummary(v6(solve(['x^2=a', 'a>-1'])))?.detail).toMatch(/Each case .* ruled out by the assumptions/);
    expect(verificationSummary(v6(solve(['x^2<1'])))?.detail).toMatch(/endpoint/);
    expect(verificationSummary(v6(solve(['e^x+\\sin x=0'])))).toBeUndefined();
  });

  it('gives certified numeric roots (cos x = x, a range row) and refuses infinitely many of them', () => {
    const cos = solve(['\\cos x=x']);
    expect(shown(cos, 'decimal')).toBe('x ≈ 0.739085\n  the root of x - cos(x) = 0 between 1/2 and 3/4');
    expect(verificationSummary(v6(cos))?.headline).toBe('Certified');
    expect(v6(cos).primary.roots.map(b => b.kind)).toEqual(['isolated-real-root']);
    const ranged = solve(['e^x+\\sin x=0', '-10\\le x\\le0']);
    expect(shown(ranged, 'decimal')?.split('\n').filter(l => l.startsWith('x ≈'))).toEqual(['x ≈ -9.424697', 'x ≈ -6.285049', 'x ≈ -3.096364', 'x ≈ -0.588533']);
    const open = v6(solve(['e^x+\\sin x=0'])).primary.outcome;
    expect(open).toMatchObject({ kind: 'incomplete', owner: 'EQUATION-CERTIFIED-NUMERICS1' });
    expect(open.kind === 'incomplete' && open.reason).toMatch(/infinitely many roots.*range row/);
  }, 60_000);

  it('gives certified solutions of square systems, one definition per point (PR B)', () => {
    const r = solve(['\\sin(x+y)=x', '\\cos(x-y)=y'], ['x', 'y']);
    expect(shown(r, 'decimal')).toBe('(x, y) ≈ (0.935082, 0.998020)\n  the solution of y = cos(x - y), sin(y + x) = x with 5/6 ≤ x ≤ 1, 7/8 ≤ y ≤ 10/9');
    expect(verificationSummary(v6(r))?.headline).toBe('Certified');
    expect(v6(r).primary.roots.map(b => b.kind)).toEqual(['isolated-real-point']);
    // The contract checks the binder's shape: a box side with lo ≥ hi, or a missing equation, is invalid.
    const flipped = structuredClone(v6(r)), point = flipped.primary.roots[0] as Extract<CanonicalEquationDocument['primary']['roots'][number], { kind: 'isolated-real-point' }>;
    point.box[0] = { lo: point.box[0].hi, hi: point.box[0].lo };
    expect(validateCanonicalResultDocument(flipped).ok).toBe(false);
    const short = structuredClone(v6(r));
    (short.primary.roots[0] as typeof point).equations.pop();
    expect(validateCanonicalResultDocument(short).ok).toBe(false);
    const open = v6(solve(['e^x+\\sin y=1', 'e^y+\\sin x=1'], ['x', 'y'])).primary.outcome;
    expect(open).toMatchObject({ kind: 'incomplete', owner: 'EQUATION-CERTIFIED-NUMERICS1' });
    expect(open.kind === 'incomplete' && open.reason).toMatch(/add range rows for x and y/);
  }, 60_000);

  it('hands over the decided answer before verification, laid out as the verified one', () => {
    const order: string[] = [];
    let preview: EquationPreview | undefined;
    const rows = ['x^2+y^2=5', 'xy=2', 'x\\ne-1'];
    const r = executeEquation(request(rows, ['x', 'y']), p => { order.push('preview'); preview = p; });
    order.push('final');
    expect(order).toEqual(['preview', 'final']);
    expect(preview?.presentations.exact?.plainText).toBe(shown(r));
    expect(preview?.presentations.decimal?.plainText).toBe(shown(r, 'decimal'));
    expect(preview?.rowNotes).toEqual(r.rowNotes);
    // Non-answers have nothing to preview.
    const none: EquationPreview[] = [];
    executeEquation(request(['e^x+\\sin x=0'], ['x']), p => none.push(p));
    executeEquation(request(['x^2=1', 'b>0'], ['x']), p => none.push(p));
    expect(none).toEqual([]);
  });
});

// TIDY1 (docs/architecture/equation/tidy1-spec.md): tidier answers, each the same value.
group('tidier answers', () => {
  it('builds the inverse of a kernel without a double negative (step 1a)', () => {
    expect(shown(solve(['I=c(e^{V}-1)'], ['V']))).toContain('V = ln((c + I)/c)');
    expect(shown(solve(['I=c(e^{V}-1)'], ['V']))).not.toContain('-(-');
  });

  it('prints −(1 − z)/2 as (z − 1)/2, and an all-negative condition flipped (steps 1b, 1c)', () => {
    expect(shown(solve(['2x-z+1=0'], ['x']))).toBe('x = (z - 1)/2');
    expect(shown(solve(['ax+b=c', 'a>0', 'b>0'], ['x']))).toContain('x = (c - b)/a');
    expect(shown(solve(['I=c(e^{V}-1)'], ['V']))).toContain('c ≠ 0 and c^2 + cI ≤ 0');
  });

  it('reads the diode under its assumptions: a name for the condition, and Otherwise (steps 2–4)', () => {
    expect(shown(solve(['I=c(e^{V}-1)', 'c>0'], ['V']))).toBe('Assuming c > 0\nIf I > -c:\n  V = ln((c + I)/c)\nOtherwise:\n  No solution');
    expect(shown(solve(['I=I_s(e^{qV/(kT)}-1)', 'q>0', 'k>0', 'I_s>0', 'T>0'], ['V']))).toBe(
      'Assuming q > 0 and k > 0 and I_s > 0 and T > 0\nIf I > -I_s:\n  V = kTln((I + I_s)/I_s)/q\nOtherwise:\n  No solution');
    expect(shown(solve(['y=ae^{x}', 'a<0'], ['x']))).toBe('Assuming a < 0\nIf y < 0:\n  x = ln(y/a)\nOtherwise:\n  No solution');
  });
});

group('the stored problem (W0B-2 CONTRACT1)', () => {
  // The record of the request's own rows (the solver copies it, so a hand-made reading of them is enough here).
  const stored = (r: EquationRequest, limits = r.limits): EquationRequest => ({
    ...r, problem: problemRecord({ symbols: [], readings: [] } as unknown as BoundProblem, r.input, null, limits, 'rezanova-input 0.1.0 fnv1a64:0123456789abcdef'),
  });
  const kept = (r: EquationRequest) => {
    const response = executeEquation(r);
    const primary = response.document.primary;
    return primary?.kind === 'equation-outcome' ? primary : undefined;
  };

  it('copies the record into the answer unchanged: an answer, an empty set, an incomplete one and a stop', () => {
    const cases: [EquationRequest, RegExp][] = [
      [stored(request(['x^2=4'], ['x'])), /solved/],
      [stored(request(['x^2=-1'], ['x'])), /empty/],
      [stored(request(['e^x+\\sin x=0'], ['x'])), /incomplete|undecided/],
      [stored(request(['x^5-x-1=0'], ['x'], { limits: { work: 2_000, allocation: DEFAULT_EQUATION_LIMITS.allocation } })), /stopped/],
    ];
    for (const [r, kind] of cases) {
      const primary = kept(r);
      expect(primary?.outcome.kind).toMatch(kind);
      expect(primary?.problem).toEqual(r.problem);
    }
  });

  it('refuses a record that does not store the request rows', () => {
    const r = stored(request(['x^2=4'], ['x']));
    const other = { ...r, problem: { ...r.problem!, rows: [{ math: 'x^2=9' }] } };
    expect(executeEquation(other).document.outcomeKind).toBe('error');
    expect(validEquationRequest(r)).toBe(true);
    expect(validEquationRequest(other)).toBe(false);
  });

  it('stores nothing without a record (requests made before W0B-2, and the tests above)', () => {
    expect(kept(request(['x^2=4'], ['x']))?.problem).toBeUndefined();
  });
});
