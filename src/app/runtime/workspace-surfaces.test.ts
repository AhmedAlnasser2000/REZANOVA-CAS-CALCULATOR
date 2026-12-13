// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';

import {
  SINGLETON_PAGE_SURFACE_POLICIES,
  resolveWorkspaceSurfaceDescriptor,
} from './workspace-surfaces';

describe('workspace surface descriptors', () => {
  it('classifies Settings, History, and Guide as live protected singleton page surfaces', () => {
    expect(SINGLETON_PAGE_SURFACE_POLICIES).toEqual([
      {
        pageKind: 'settings',
        singleton: true,
      },
      {
        pageKind: 'history',
        singleton: true,
      },
      {
        pageKind: 'guide-page',
        singleton: true,
      },
    ]);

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

  it('classifies Notebook as a protected document page surface, not a singleton', () => {
    expect(SINGLETON_PAGE_SURFACE_POLICIES.map((policy) => policy.pageKind))
      .not.toContain('notebook');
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

  it('classifies Graphing as a non-singleton governed page with only truthful actions', () => {
    expect(SINGLETON_PAGE_SURFACE_POLICIES.map((policy) => policy.pageKind))
      .not.toContain('graphing');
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
