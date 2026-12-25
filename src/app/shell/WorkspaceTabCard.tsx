// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useRef } from 'react';
import { createPortal } from 'react-dom';
import { useAnchoredLayer } from '../../components/anchored-layer';
import { MathStatic } from '../../components/MathStatic';
import { useLanguage } from '../../lib/language/language-context';

const FORMULAS_SHOWN = 3;

/** The small card at a tab: its whole name and the first formulas it holds, so tabs of one kind can be told apart. */
export function WorkspaceTabCard({ element, formulas, title }: { element: HTMLElement; formulas: readonly string[]; title: string }) {
  const text = useLanguage().strings.shell.workspaceTabs; const layerRef = useRef<HTMLDivElement | null>(null);
  useAnchoredLayer({ findButton: () => element, layerRef });
  const more = formulas.length - FORMULAS_SHOWN;
  return createPortal(<div className="anchored-layer workspace-tab-card" data-testid="workspace-tab-card" ref={layerRef} role="tooltip" style={{ left: 0, top: 0, visibility: 'hidden' }}>
    <strong>{title}</strong>
    {formulas.slice(0, FORMULAS_SHOWN).map((latex, index) => <MathStatic key={index} latex={latex} normalizeDisplay={false} />)}
    {formulas.length === 0 ? <small>{text.emptyTab}</small> : more > 0 ? <small>{text.moreFormulas(more)}</small> : null}
  </div>, document.body);
}
