// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import type { CanonicalRuntimeOutcome } from '../../types/calculator';
import type { OoeEventEnvelope } from '../ooe/events/event-outbox';
import {
  canonicalDocumentFixture,
  fixtureMath,
} from '../../test-utils/canonical-result-current-fixture';
import {
  SURFACE_CONTRACT_CURRENT_RESULT_FIXTURE,
  SURFACE_CONTRACT_FAILURE_FIXTURE,
  SURFACE_CONTRACT_FIXTURES,
  SURFACE_CONTRACT_LIFECYCLE_EVENT_FIXTURE,
  SURFACE_CONTRACT_MANIFEST_FIXTURE,
  SURFACE_CONTRACT_SAFE_SETTINGS_FIXTURE,
} from './fixtures';
import {
  buildSurfaceCapabilityManifest,
  getSurfaceFieldPolicy,
  mapOoeEventToSurfaceLifecycleEvent,
  querySurfaceSnapshot,
  surfaceFailure,
} from './index';

const resultFixtureOutcome: CanonicalRuntimeOutcome = {
  kind: 'success',
  canonicalResult: canonicalDocumentFixture({
    outcomeKind: 'success',
    title: 'Equation Result',
    primary: { kind: 'math', value: fixtureMath('x=2') },
    approximations: { primary: 'x ≈ 2' },
    supplements: [{ role: 'condition', presentationLatex: 'x\\ne0', math: fixtureMath('x\\ne0') }],
    summaries: { solve: [[{ kind: 'text', text: 'Solved exactly.' }]] },
    branchReadback: {
      target: fixtureMath('x'),
      relation: '=',
      branches: [fixtureMath('2')],
      countLabel: 'roots',
    },
    warnings: ['Check denominator exclusions.'],
    metadata: {
      answerDomain: 'real',
      solutionKind: 'exact-symbolic',
      rejectedCandidateCount: 1,
    },
  }),
};

describe('Surface Protocol contract fixtures', () => {
  it('keeps contract fixtures JSON-serializable', () => {
    for (const fixture of SURFACE_CONTRACT_FIXTURES) {
      expect(JSON.parse(JSON.stringify(fixture))).toEqual(fixture);
    }
  });

  it('matches the live capability manifest helper', () => {
    expect(buildSurfaceCapabilityManifest()).toEqual(SURFACE_CONTRACT_MANIFEST_FIXTURE);
  });

  it('matches the live current-result query helper', () => {
    expect(querySurfaceSnapshot({
      protocolVersion: 1,
      workspaceKind: 'equation',
      queryKind: 'currentResult',
      displayOutcome: resultFixtureOutcome,
    })).toEqual(SURFACE_CONTRACT_CURRENT_RESULT_FIXTURE);
  });

  it('matches the live safe-settings query helper', () => {
    expect(querySurfaceSnapshot({
      protocolVersion: 1,
      workspaceKind: 'calculate',
      queryKind: 'safeSettings',
      settings: { angleUnit: 'rad' },
    })).toEqual(SURFACE_CONTRACT_SAFE_SETTINGS_FIXTURE);
  });

  it('matches the live lifecycle event mapper', () => {
    expect(mapOoeEventToSurfaceLifecycleEvent({
      type: 'ooe.result.committed',
      severity: 'info',
      sequence: 7,
      timestamp: 1234567890,
      workspaceId: 'equation',
      jobId: 'job.equation.1',
    } as OoeEventEnvelope)).toEqual(SURFACE_CONTRACT_LIFECYCLE_EVENT_FIXTURE);
  });

  it('matches the live structured failure helper', () => {
    expect(surfaceFailure('unsupported-query', 'Unsupported query.', 'queryKind')).toEqual(
      SURFACE_CONTRACT_FAILURE_FIXTURE,
    );
  });

  it('keeps fixture field families covered by the policy registry', () => {
    for (const fieldId of [
      'capability-manifest.protocolVersion',
      'current-result.summary',
      'safe-settings.angleUnit',
      'lifecycle-event.type',
      'failure.code',
    ]) {
      expect(getSurfaceFieldPolicy(fieldId)).toBeDefined();
    }
  });
});
