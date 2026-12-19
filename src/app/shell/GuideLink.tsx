// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useContext } from 'react';
import { GuideLinkContext } from './guide-link-context';

export function GuideLink({ article, section, label = 'Guide', className = 'guide-chip' }: {article:string; section?:string; label?:string; className?:string}) {
  const open = useContext(GuideLinkContext);
  return open ? <button type="button" className={className} onClick={() => open(article, section)}>{label}</button> : null;
}
