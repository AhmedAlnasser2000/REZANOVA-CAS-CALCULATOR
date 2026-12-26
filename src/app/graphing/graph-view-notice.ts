// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { useGraphWorkspaceController } from './useGraphWorkspaceController';

export type Controller = ReturnType<typeof useGraphWorkspaceController>;

/** What the notice of a view that changed by itself says; null while there is none. */
export const graphViewNoticeText = ({ autoViewNotice: notice }: Pick<Controller, 'autoViewNotice'>) => (notice ? notice.to === 'complex' ? 'Opened Complex for z' : 'Back to Real' : null);
