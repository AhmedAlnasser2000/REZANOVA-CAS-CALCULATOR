// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { graphViewNoticeText, type Controller } from './graph-view-notice';

/** Says that the view changed by itself, with the way back: in the toolbar, or in the top line of a phone's sheet. */
export function GraphViewNotice({ controller }: { controller: Controller }) {
  const notice = controller.autoViewNotice; if (!notice) return null;
  return <span className="graph-view-notice" data-testid="graph-view-notice" role="status"
    title={notice.to === 'complex'
      ? 'This expression uses z, the complex variable, so the Complex view opened.'
      : 'No complex map is left, so the view returned to Real.'}>
    {graphViewNoticeText(controller)}
    <button onClick={() => controller.updateViewPolicy(notice.from)} type="button">Undo</button>
  </span>;
}
