// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

export type WorkspaceInstanceId = string;

export type WorkspaceInstanceRuntimeContext = {
  workspaceInstanceId: WorkspaceInstanceId;
  workspaceInstanceLabel: string;
  workspaceInstanceRevision?: number;
  workspaceKind?: string;
  compartmentId?: string;
  compartmentLabel?: string;
};
