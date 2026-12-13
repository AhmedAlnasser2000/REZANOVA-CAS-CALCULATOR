// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/** Sidecar proof ownership. Native differential fields and generator order are preserved. */
import { demand, type ExecutionContext } from './execution';
import { assertDifferentialFieldOwner, checkDifferentialBounds, type DifferentialField, type DifferentialElement as E, type DifferentialBounds } from './differential-field';
import { copyAdmission, verifyAdmission, type FunctionAdmission } from './differential-admission';
import { verifyRecursiveAdmissionEvidenceWithin, recursiveConstructionIsHyper, type RecursiveAdmissionEvidence } from './recursive-differential-admission';
import { ScopedProof } from './scoped-proof';
import {differentialProofBounds as proofBounds} from './differential-proof-bounds';
import {retainImmutableExactEvidence} from './owned-validation';
import { verifyStructuredAdmissionEvidenceWithin, requireImmutableStructuredAdmission, type StructuredAdmissionEvidence } from './structured-differential-admission';

const key = Symbol('certified tower view'), views = new WeakSet<object>();
const towerProofs = new ScopedProof();
export class CertifiedTowerView {
  readonly owner: DifferentialField;
  readonly parent: CertifiedTowerView | null;
  readonly monomial: 'variable' | 'primitive' | 'hyperexponential';
  readonly rate: E | null;
  readonly proof: Readonly<{kind: 'base'} | {kind: 'first-level'; admission: FunctionAdmission} | {kind: 'recursive'; admission: RecursiveAdmissionEvidence}
    | {kind: 'structured'; admission: StructuredAdmissionEvidence}>;
  private constructor(token: symbol, owner: DifferentialField, parent: CertifiedTowerView | null,
    monomial: CertifiedTowerView['monomial'], rate: E | null, proof: CertifiedTowerView['proof']) {
    demand(token === key, 'domain-mismatch', 'private certified tower constructor');
    this.owner = owner; this.parent = parent; this.monomial = monomial; this.rate = rate; this.proof = proof;
    views.add(this); Object.freeze(this);
  }
  static rationalFunctions(ctx: ExecutionContext, owner: DifferentialField, bounds: DifferentialBounds): CertifiedTowerView {
    return ctx.operation(() => {
      base(ctx, owner, bounds); ctx.allocate(6);
      return new CertifiedTowerView(key, owner, null, 'variable', null, Object.freeze({kind: 'base'}));
    });
  }
  /** Complete immutable evidence is rechecked; a caller-supplied flag has no authority. */
  static recursive(ctx: ExecutionContext, evidence: RecursiveAdmissionEvidence, bounds: DifferentialBounds): CertifiedTowerView {
    verifyRecursiveAdmissionEvidenceWithin(ctx, evidence.parent, evidence.owner, evidence.construction, evidence, bounds);
    demand(evidence.outcome === 'admitted', 'verification-failed', 'dependent extension cannot be admitted');
    // Existing callers may still supply mutable record containers. Immutable
    // native evidence needs no transport reconstruction to retain its owners.
    const retained = retainImmutableExactEvidence(ctx, evidence);
    verifyRecursiveAdmissionEvidenceWithin(ctx, evidence.parent, evidence.owner, evidence.construction, retained, bounds); ctx.allocate(7);
    return new CertifiedTowerView(key, evidence.owner, evidence.parent, recursiveConstructionIsHyper(evidence.construction) ? 'hyperexponential' : 'primitive', retained.rate,
      Object.freeze({kind: 'recursive', admission: retained}));
  }
  /** New certificate type: complete checks and immutable retention, without a codec copy. */
  static structured(ctx: ExecutionContext, evidence: StructuredAdmissionEvidence, bounds: DifferentialBounds): CertifiedTowerView {
    return ctx.operation(() => CertifiedTowerView.structuredWithin(ctx, evidence, bounds));
  }
  static structuredWithin(ctx: ExecutionContext, evidence: StructuredAdmissionEvidence, bounds: DifferentialBounds): CertifiedTowerView {
    verifyStructuredAdmissionEvidenceWithin(ctx, evidence.parent, evidence.owner, evidence.construction, evidence, bounds);
    demand(evidence.outcome === 'admitted', 'verification-failed', 'dependent structured extension cannot be admitted');
    requireImmutableStructuredAdmission(ctx, evidence); ctx.allocate(7);
    return new CertifiedTowerView(key, evidence.owner, evidence.parent, evidence.construction.kind === 'exponential' ? 'hyperexponential' : 'primitive',
      evidence.rate, Object.freeze({kind: 'structured', admission: evidence}));
  }
  /** Wrap existing admission evidence while retaining the supplied native owner. */
  static firstLevel(ctx: ExecutionContext, parent: CertifiedTowerView, owner: DifferentialField, admission: FunctionAdmission, bounds: DifferentialBounds): CertifiedTowerView {
    return ctx.operation(() => {
      verifyCertifiedTowerWithin(ctx, parent, bounds); assertDifferentialFieldOwner(ctx, owner);
      demand(parent.monomial === 'variable' && owner.parent === parent.owner, 'domain-mismatch', 'first-level view parent');
      const evidence = copyAdmission(ctx, admission); verifyAdmission(ctx, owner, evidence);
      if (owner.admission) {
        demand(owner.admission.kind === evidence.kind && parent.owner.equal(ctx, owner.admission.argument, evidence.argument),
          'verification-failed', 'supplied owner original construction');
        verifyAdmission(ctx, owner, owner.admission);
      }
      const hyper = evidence.kind === 'exponential', rate = hyper ? evidence.derivative.derivative
        : parent.owner.exactDivide(ctx, evidence.derivative.derivative, evidence.argument);
      ctx.allocate(7); return new CertifiedTowerView(key, owner, parent, hyper ? 'hyperexponential' : 'primitive', rate,
        Object.freeze({kind: 'first-level', admission: evidence}));
    });
  }
}
function base(ctx: ExecutionContext, owner: DifferentialField, bounds: DifferentialBounds): void {
  checkDifferentialBounds(ctx, bounds); assertDifferentialFieldOwner(ctx, owner);
  demand(owner.kind === 'variable' && owner.parent?.kind === 'rational' && owner.height === 1 && owner.rule !== undefined,
    'domain-mismatch', 'certified tower base Q(x)');
  assertDifferentialFieldOwner(ctx, owner.parent);
  demand(owner.fractions!.ring.equal(ctx, owner.rule, owner.fractions!.ring.constant(ctx, owner.parent.fromInteger(ctx, 1n))),
    'verification-failed', 'certified base D(x)=1');

}
export function assertCertifiedTower(ctx: ExecutionContext, view: unknown): asserts view is CertifiedTowerView {
  ctx.tick(); demand(view instanceof CertifiedTowerView && views.has(view), 'domain-mismatch', 'owned certified tower view');
}
export function verifyCertifiedTowerWithin(ctx: ExecutionContext, view: CertifiedTowerView, bounds: DifferentialBounds): void {
  if (!ctx.operationToken) return ctx.operation(() => verifyCertifiedTowerWithin(ctx, view, bounds));
  assertCertifiedTower(ctx, view);
  // Registered sidecars retain only checked immutable evidence. The exact view
  // identity covers its complete construction, owners and proof; bounds remain
  // part of the key. Success is scoped to this operation, including stricter calls.
  checkDifferentialBounds(ctx, bounds);
  const boundKey = proofBounds(ctx, bounds), keys = (value: CertifiedTowerView) => {ctx.allocate(2); return [value, boundKey];};
  towerProofs.check(ctx, keys(view), () => {
    ctx.allocate(2); const pending: CertifiedTowerView[] = [], seen = new Set<object>();
    for (let current: CertifiedTowerView | null = view; current; current = current.parent) {
      assertCertifiedTower(ctx, current); demand(!seen.has(current), 'domain-mismatch', 'cyclic certified tower');
      ctx.allocate(2); seen.add(current); pending.push(current);
    }
    while (pending.length) {
      ctx.tick(); const current = pending.pop()!;
      if (current === view) verifyTowerEvidence(ctx, current, bounds);
      else towerProofs.check(ctx, keys(current), () => verifyTowerEvidence(ctx, current, bounds), [current]);
    }
  }, [view]);
}
function verifyTowerEvidence(ctx: ExecutionContext, view: CertifiedTowerView, bounds: DifferentialBounds): void {
  assertCertifiedTower(ctx, view); checkDifferentialBounds(ctx, bounds); assertDifferentialFieldOwner(ctx, view.owner);

  if (view.proof.kind === 'base') {
    demand(view.parent === null && view.rate === null && view.monomial === 'variable', 'verification-failed', 'certified base view'); base(ctx, view.owner, bounds); return;
  }
  if (view.proof.kind === 'recursive') {
    const e = view.proof.admission;
    demand(view.parent !== null && e.outcome === 'admitted' && e.owner === view.owner && e.parent === view.parent && view.rate !== null,
      'verification-failed', 'recursive certified view coverage');
    verifyRecursiveAdmissionEvidenceWithin(ctx, view.parent, view.owner, e.construction, e, bounds);
    demand(view.monomial === (recursiveConstructionIsHyper(e.construction) ? 'hyperexponential' : 'primitive') && view.parent.owner.equal(ctx, view.rate, e.rate),
      'verification-failed', 'recursive certified monomial rate'); return;
  }
  if (view.proof.kind === 'structured') {
    const e = view.proof.admission;
    demand(view.parent !== null && e.outcome === 'admitted' && e.parent === view.parent && e.owner === view.owner && view.rate !== null,
      'verification-failed', 'structured certified view coverage');
    verifyStructuredAdmissionEvidenceWithin(ctx, view.parent, view.owner, e.construction, e, bounds);
    demand(view.monomial === (e.construction.kind === 'exponential' ? 'hyperexponential' : 'primitive')
      && view.parent.owner.equal(ctx, view.rate, e.rate), 'verification-failed', 'structured certified monomial rate'); return;
  }
  demand(view.parent !== null && view.owner.parent === view.parent.owner && view.parent.monomial === 'variable', 'verification-failed', 'certified first-level view coverage');
  verifyCertifiedTowerWithin(ctx, view.parent, bounds); verifyAdmission(ctx, view.owner, view.proof.admission);
  const a = view.proof.admission, hyper = a.kind === 'exponential';
  demand(view.monomial === (hyper ? 'hyperexponential' : 'primitive') && view.rate !== null && view.parent.owner.equal(ctx, view.rate,
    hyper ? a.derivative.derivative : view.parent.owner.exactDivide(ctx, a.derivative.derivative, a.argument)), 'verification-failed', 'certified monomial rate');
  if (view.owner.admission) {
    demand(view.owner.admission.kind === a.kind && view.parent.owner.equal(ctx, view.owner.admission.argument, a.argument), 'verification-failed', 'certified original construction');
    verifyAdmission(ctx, view.owner, view.owner.admission);
  }
}
export function verifyCertifiedTower(ctx: ExecutionContext, view: CertifiedTowerView, bounds: DifferentialBounds): void {
  ctx.operation(() => verifyCertifiedTowerWithin(ctx, view, bounds));
}
