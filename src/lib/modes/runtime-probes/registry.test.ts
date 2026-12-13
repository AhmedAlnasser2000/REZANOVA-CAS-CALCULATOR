// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { beforeEach, describe, expect, it } from 'vitest';
import { DEFAULT_LAUNCHER_CATEGORIES } from '../../../types/calculator';
import {
  clearOoeDiagnostics,
  listOoeDiagnostics,
} from '../../ooe/diagnostics/diagnostics-buffer';
import {
  clearOoeJobRegistry,
  listRecentOoeJobs,
} from '../../ooe/job-launch/active-job-registry';
import { canonicalizeOoeJobSnapshot } from '../../ooe/job-launch/job-contract';
import {
  WORKER_REQUIRED_RUNTIME_PROBES,
  RETIRED_RUNTIME_PROBE_WORKSPACES,
  type RuntimeProbeWorkspaceId,
} from './registry';
import floor from './runtime-probe-floor.json';

type RuntimeProbeFloor = {
  version: number;
  workspaceCount: number;
};

const runtimeProbeFloor: RuntimeProbeFloor = floor;

beforeEach(() => {
  clearOoeJobRegistry();
  clearOoeDiagnostics();
});

describe('workspace runtime probe registry', () => {
  it('covers every computational launcher leaf and honors the committed floor', () => {
    const launcherWorkspaces = DEFAULT_LAUNCHER_CATEGORIES
      .flatMap((category) => category.entries)
      .map((entry) => entry.id)
      .filter((id): id is RuntimeProbeWorkspaceId => id !== 'labs'
        && !(RETIRED_RUNTIME_PROBE_WORKSPACES as readonly string[]).includes(id))
      .sort();
    const registeredWorkspaces = WORKER_REQUIRED_RUNTIME_PROBES.map((entry) => entry.workspace).sort();

    expect(registeredWorkspaces).toEqual(launcherWorkspaces);
    expect(new Set(registeredWorkspaces).size).toBe(registeredWorkspaces.length);
    expect(runtimeProbeFloor).toEqual({ version: 1, workspaceCount: 2 });
    expect(registeredWorkspaces.length).toBe(runtimeProbeFloor.workspaceCount);
  });

  it('keeps capability identities unique and request snapshots explicit', () => {
    const allProbes = WORKER_REQUIRED_RUNTIME_PROBES;
    expect(new Set(allProbes.map((entry) => entry.capabilityId)).size).toBe(allProbes.length);
    for (const probe of WORKER_REQUIRED_RUNTIME_PROBES) {
      expect(Object.keys(probe.request).length).toBeGreaterThan(0);
      expect(canonicalizeOoeJobSnapshot(probe.requestSnapshot)).not.toBe('{}');
    }
  });

  for (const probe of WORKER_REQUIRED_RUNTIME_PROBES) {
    it(`${probe.workspace} preserves worker-only execution and drops stale errors`, async () => {
      const response = await probe.executeUnavailable(false);
      expect(response?.document.outcomeKind).toBe('error');
      expect(response?.document.error).toBe('Worker execution is unavailable.');
      expect(listRecentOoeJobs()[0]).toMatchObject({
        capabilityId: probe.capabilityId,
        hostId: probe.primaryHostId,
        workspaceInstanceId: probe.requestSnapshot.instanceId,
        status: 'completed',
      });
      const diagnostic = listOoeDiagnostics().find(record => record.job.hostId === probe.primaryHostId);
      expect(diagnostic?.commitAssessment?.commitDecision).toBe('committed');
      expect(await probe.executeUnavailable(true)).toBeNull();
      expect(listOoeDiagnostics().some(record => record.commitAssessment?.commitDecision === 'staleDropped')).toBe(true);
    });
  }

});
