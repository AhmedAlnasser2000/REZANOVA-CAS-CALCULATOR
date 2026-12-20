// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';

import {
  resolveWorkspaceSurfaceDescriptor,
} from './workspace-surfaces';

describe('workspace surface descriptors', () => {
  it('classifies Settings, History, and Guide as protected page surfaces', () => {
    for (const pageKind of ['settings', 'history', 'guide-page'] as const) {
      expect(resolveWorkspaceSurfaceDescriptor(pageKind)).toEqual({
      pageKind,
      surfaceKind: 'page',
      tabActionPolicy: {
        canClose: true,
        canCloseOthers: true,
        canRename: false,
        canStopJobs: false,
      },
    });
    }
  });

  it('classifies Notebook as a protected document page surface', () => {
    expect(resolveWorkspaceSurfaceDescriptor('notebook')).toEqual({
      pageKind: 'notebook',
      surfaceKind: 'page',
      tabActionPolicy: {
        canClose: true,
        canCloseOthers: true,
        canRename: false,
        canStopJobs: false,
      },
    });
  });

  it('classifies Graphing as a governed page with only truthful actions', () => {
    expect(resolveWorkspaceSurfaceDescriptor('graphing')).toEqual({
      pageKind: 'graphing',
      surfaceKind: 'page',
      tabActionPolicy: {
        canClose: true,
        canCloseOthers: true,
        canRename: true,
        canStopJobs: true,
      },
    });
  });
});
