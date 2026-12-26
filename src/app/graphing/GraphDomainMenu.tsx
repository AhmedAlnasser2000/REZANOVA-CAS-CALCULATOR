// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useCallback, useState } from 'react';
import { Check, ChevronDown } from 'lucide-react';
import { AnchoredMenu } from '../../components/AnchoredMenu';
import type { GraphComplexDisplayModeV1 } from '../../lib/graphing';

type Domain = 'real' | 'complex' | 'both';
const DOMAINS = [['real', 'Real'], ['complex', 'Complex'], ['both', 'Both']] as const;

/** Real, Complex and Both as one button on a phone, with the way a complex map is drawn in the same list. */
export function GraphDomainMenu({ display, displayModes, domain, onDisplay, onDomain }: {
  display: GraphComplexDisplayModeV1;
  displayModes: readonly { readonly value: GraphComplexDisplayModeV1; readonly label: string }[];
  domain: Domain;
  onDisplay: (display: GraphComplexDisplayModeV1) => void;
  onDomain: (domain: Domain) => void;
}) {
  const [opened, setOpened] = useState<{ button: HTMLElement; fromKeyboard: boolean } | null>(null);
  const close = useCallback(() => setOpened(null), []);
  const entry = (on: boolean, label: string, choose: () => void) => <button aria-checked={on} key={label} onClick={() => { close(); choose(); }} role="menuitemradio" type="button">
    <Check aria-hidden="true" className={on ? 'is-on' : undefined} size={16} /><span>{label}</span></button>;
  return <>
    <button aria-expanded={opened !== null} aria-haspopup="menu" aria-label={`Graph number domain, ${domain}`} className="dropdown graph-domain-menu-button" data-testid="graph-domain-menu"
      onClick={(event) => setOpened(opened ? null : { button: event.currentTarget, fromKeyboard: event.detail === 0 })} type="button">
      <span>{DOMAINS.find(([value]) => value === domain)![1]}</span><ChevronDown aria-hidden="true" size={14} />
    </button>
    {opened ? <AnchoredMenu {...opened} align="end" className="is-choice" label="Numbers to graph" onClose={close}>
      {DOMAINS.map(([value, label]) => entry(domain === value, label, () => onDomain(value)))}
      {domain === 'real' ? null : <><hr /><p aria-hidden="true">Complex map</p>{displayModes.map(({ value, label }) => entry(display === value, label, () => onDisplay(value)))}</>}
    </AnchoredMenu> : null}
  </>;
}
