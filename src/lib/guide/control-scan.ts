// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// GUIDE7 source scan (design 5.4): the control labels written in the pages' code. The census reads what the browser
// draws; this reads what the code can draw, so a label in a state the census never opens is still checked.

const TAG = /<([A-Za-z][\w.]*)\b/gu;
const ATTRIBUTE = /\b(?:aria-label|title)=(?:"([^"]+)"|'([^']+)')/gu;
const CONTROL_TAGS = new Set(['button', 'a', 'input', 'select', 'textarea', 'option', 'summary']);
const CONTROL_ROLE = /\brole="(?:button|link|menuitem|menuitemcheckbox|menuitemradio|tab|checkbox|radio|switch|slider|spinbutton|combobox|textbox|searchbox)"/u;
const TEXT_TAGS = new Set(['button', 'a', 'option']);
/** An entry of the app's own Dropdown, written out: { value: 'thin', label: 'Thin' }. */
const DROPDOWN_OPTION = /\{\s*value:\s*[^,{}]+,\s*label:\s*(?:'([^']+)'|"([^"]+)")\s*\}/gu;

/** The end of a JSX opening tag that starts at `from`, skipping braces and quotes; -1 when it is not found. */
function tagEnd(source: string, from: number): number {
  let depth = 0;
  let quote: string | null = null;
  for (let i = from; i < source.length; i += 1) {
    const c = source[i];
    if (quote) { if (c === quote) quote = null; continue; }
    if (c === '"' || c === '\'' || c === '`') quote = c;
    else if (c === '{') depth += 1;
    else if (c === '}') depth -= 1;
    else if (c === '>' && depth === 0) return i;
  }
  return -1;
}

/** Attribute text with every {…} expression removed, so a label inside an expression is not read as written. */
function literalAttributes(attributes: string): string {
  let out = '';
  let depth = 0;
  for (const c of attributes) {
    if (c === '{') depth += 1;
    else if (c === '}') depth -= 1;
    else if (depth === 0) out += c;
  }
  return out;
}

/**
 * Labels written as plain text on controls in JSX: the aria-label and title of a button, link, field, component or
 * element with a control role, the text of a button, link or option whose content is only words, and the entries of a
 * Dropdown. A label built
 * at run time is not read here; the census sees those as drawn. Labels of regions and tooltips on text are not
 * controls and are left out.
 */
export function scanLabels(source: string): string[] {
  const labels = new Set<string>();
  for (const match of source.matchAll(TAG)) {
    const tag = match[1];
    const end = tagEnd(source, match.index + match[0].length);
    if (end < 0) continue;
    const attributes = literalAttributes(source.slice(match.index + match[0].length, end));
    const native = CONTROL_TAGS.has(tag) || CONTROL_ROLE.test(attributes);
    const component = /^[A-Z]/u.test(tag);
    // A component's `title` is usually a heading it draws; only its aria-label names a control.
    for (const attribute of attributes.matchAll(ATTRIBUTE)) {
      const isAriaLabel = attribute[0].startsWith('aria-label');
      if (native || (component && isAriaLabel)) labels.add((attribute[1] ?? attribute[2]).trim());
    }
    if (!TEXT_TAGS.has(tag) || source[end - 1] === '/') continue;
    const close = source.indexOf(`</${tag}>`, end);
    if (close < 0) continue;
    const text = source.slice(end + 1, close);
    if (/[<{}]/u.test(text)) continue;
    const label = text.replace(/\s+/gu, ' ').trim();
    if (label.length >= 2 && /\p{L}/u.test(label)) labels.add(label);
  }
  if (source.includes('<Dropdown')) for (const option of source.matchAll(DROPDOWN_OPTION)) labels.add(option[1] ?? option[2]);
  return [...labels];
}
