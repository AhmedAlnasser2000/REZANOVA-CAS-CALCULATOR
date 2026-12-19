// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useContext } from 'react';
import { GuideLinkContext } from './guide-link-context';

export function GuideLink({ article, section, label = 'Guide' }: {article:string; section?:string; label?:string}) {
  const open = useContext(GuideLinkContext);
  return open ? <button type="button" className="guide-chip" onClick={() => open(article, section)}>{label}</button> : null;
}
