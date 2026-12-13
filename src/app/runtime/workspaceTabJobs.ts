// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type {
  WorkspaceInstance,
  WorkspaceInstanceId,
} from './workspace-instances';
import {
  listActiveOoeJobs,
  requestOoeJobCancellation,
  subscribeToOoeActiveJobChanges,
} from '../../lib/ooe/job-launch/active-job-registry';

export type WorkspaceTabJobSummary = {
  activeJobCount: number;
};

export type WorkspaceTabJobSummaryById = Record<WorkspaceInstanceId, WorkspaceTabJobSummary>;

export const subscribeToWorkspaceTabJobChanges = subscribeToOoeActiveJobChanges;

/** Each open tab's count of running jobs (a job started on an older revision of the tab does not count). */
export function summarizeWorkspaceTabJobs(
  workspaceInstances: readonly WorkspaceInstance[],
): WorkspaceTabJobSummaryById {
  const instancesById = new Map(workspaceInstances.map((instance) => [instance.id, instance]));
  const summaries = Object.fromEntries(
    workspaceInstances.map((instance) => [instance.id, { activeJobCount: 0 }]),
  ) as WorkspaceTabJobSummaryById;

  for (const job of listActiveOoeJobs()) {
    const instance = job.workspaceInstanceId
      ? instancesById.get(job.workspaceInstanceId)
      : null;
    const revision = job.job.workspaceInstanceRevision;
    if (!job.workspaceInstanceId || !instance || (revision != null && revision !== instance.navigationRevision)) {
      continue;
    }
    summaries[job.workspaceInstanceId].activeJobCount += 1;
  }

  return summaries;
}

export function requestWorkspaceTabJobCancellation(
  workspaceInstanceId: WorkspaceInstanceId,
  reason: string,
) {
  const jobs = listActiveOoeJobs().filter((job) =>
    job.workspaceInstanceId === workspaceInstanceId);

  for (const job of jobs) {
    requestOoeJobCancellation(job.registryId, {
      requestedBy: 'user',
      reason,
    });
  }

  return jobs.length;
}
