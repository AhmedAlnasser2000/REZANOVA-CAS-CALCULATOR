// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { CanonicalEquationSet } from '../../types/calculator/canonical-result-equation';
import type { CanonicalEquationDocument } from '../../types/calculator/canonical-result-current';

import type { EquationCheck } from './types';

/**
 * The status line of an answer (EQUATION-CHECK1, docs/architecture/equation/check1-spec.md §3): "Verified exactly" when
 * the check proved it, "Tested, not proven" when it passed every test and at least one part has no proof. The sentence
 * says what the check does for that kind of answer (§11), chosen from the typed Equation outcome and never from printed
 * text. Non-answers have nothing to verify and get no line. The per-check report is a later gate
 * (EQUATION-VERIFICATION-REPORT1).
 */
export interface VerificationSummary { readonly status: 'verified' | 'tested'; readonly headline: string; readonly detail: string }

export const VERIFIED = 'Verified exactly', CERTIFIED = 'Certified', TESTED = 'Tested, not proven';

type Kind = CanonicalEquationSet['kind'];
const PROVEN: Readonly<Record<Kind, string>> = {
  finite: 'Each solution was put back into the original rows exactly, and the engine proved there are no others.',
  cofinite: 'The values left out were checked exactly, and every other value was proved to satisfy the rows.',
  intervals: 'The rows were proved to hold everywhere inside the intervals and nowhere outside them, and each end was checked exactly.',
  union: 'Each part of the answer was proved exactly, and nothing else satisfies the rows.',
  'case-tree': 'Each case was proved for all of its parameter values, not only for some of them, and the cases cover every parameter value.',
  'periodic-set': 'One full period was proved exactly, and the rows were shown to repeat with it.',
  'interval-family': 'The intervals were proved exactly for every value of the integer.',
  'root-set': 'The rows were proved to hold at the roots of this polynomial and nowhere else.',
  periodic: 'Each family of solutions was proved for every value of its integer, and there are no other solutions.',
  parametric: 'The solutions were proved for every value of the free unknowns, and there are no others.',
  'reduced-form': 'Each rewriting step was proved to keep the same solutions.',
  cylindrical: 'The ends of every cell were proved to be exactly where the rows change, so one exact test decides each whole cell.',
  truth: 'The statement was decided exactly for every value, and a second decomposition agrees.',
};
const TRIED: Readonly<Record<Kind, string>> = {
  finite: 'Each solution was put back into the original rows.',
  cofinite: 'The values left out, and values between them, were put into the original rows.',
  intervals: 'The ends, and values inside and outside the intervals, were put into the original rows.',
  union: 'Solutions from each part of the answer were put back into the original rows.',
  'case-tree': 'The cases were tested at exact parameter values.',
  'periodic-set': 'One period was tested against the original rows.',
  'interval-family': 'The intervals were tested for a few values of the integer.',
  'root-set': 'The roots of this polynomial were tested against the original rows.',
  periodic: 'The solutions for a few values of the integers were put back into the original rows.',
  parametric: 'The solutions were put back into the original rows for some values of the free unknowns.',
  'reduced-form': 'The rewriting steps were tested.',
  cylindrical: 'Every cell was tested at an exact point inside it.',
  truth: 'The statement was tested.',
};
const NO_PROOF = 'It passed every test, but the engine has no proof that it is complete and right for every value.';

export function verificationSummary(doc: CanonicalEquationDocument): VerificationSummary | undefined {
  const p = doc.primary, o = p.outcome, how = p.provenance.verification;
  if (how === 'not-applicable' || (o.kind !== 'solved' && o.kind !== 'empty')) return undefined;
  const assumed = p.assumptions?.length ? ' Cases the assumptions rule out were left out.' : '';
  const boxed = p.roots.some(b => b.kind === 'isolated-real-point'), isolated = p.roots.some(b => b.kind === 'isolated-real-root');
  if (how === 'tested') {
    const detail = o.kind === 'empty' ? 'The engine found no value that satisfies every row, but it has no proof that none was missed.'
      // Every isolated root and point carries its own certificate; what is open is whether there are others.
      : boxed ? 'Each solution was proven to be the only one in its box, and the digits shown are correct. The engine has no proof that there are no others.'
        : isolated ? 'Each root was proven to be the only one in its interval, and the digits shown are correct. The engine has no proof that there are no other solutions.'
          : `${TRIED[o.set.kind]} ${NO_PROOF}`;
    return { status: 'tested', headline: TESTED, detail: `${detail}${assumed}` };
  }
  const verified = (headline: string, detail: string): VerificationSummary => ({ status: 'verified', headline, detail: `${detail}${assumed}` });
  if (o.kind === 'empty') return verified(VERIFIED, 'The engine proved that no value satisfies every row.');
  // Certified numerics (EQUATION-CERTIFIED-NUMERICS1): solutions of systems, each proven alone in its box (PR B).
  if (boxed) return verified(CERTIFIED, 'Each solution was proven to be the only one in its box (an interval Newton test, the Krawczyk test, checked exactly), the digits shown are correct, and no other solutions exist.');
  // Roots without closed forms, each proven in its interval.
  if (isolated) return verified(CERTIFIED, 'Each root was proven to be the only one in its interval (the expression changes sign there and is strictly monotone), the digits shown are correct, and no other solutions exist.');
  return verified(VERIFIED, PROVEN[o.set.kind]);
}

/**
 * The check's verdict on an answer it did not accept, as the text after its status. A failure without values comes from
 * a certificate that does not hold: the answer may be wrong, or the check may be.
 */
export function checkMessage(check: EquationCheck): string {
  const reason = `${check.reason.charAt(0).toUpperCase()}${check.reason.slice(1)}.`;
  if (check.status === 'not-checked') return reason;
  return check.at ? `At ${check.at}: ${check.reason}.` : `${reason} The check found no values that show it, so the fault may also be in the check itself.`;
}
