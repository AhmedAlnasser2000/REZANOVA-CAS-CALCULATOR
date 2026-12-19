// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/**
 * TRUSTED-TYPES1 (docs/architecture/app-shell/trusted-types1-spec.md §4.1): what makes a piece of HTML able to
 * run or load something, found by walking a parsed tree. The attack it stops: text from storage, an import, the
 * clipboard or a dependency being written into the page as script-bearing HTML.
 *
 * It never matches patterns in the text. A formula such as "once = 2" is not an attribute, and an attribute
 * value holding ">" cannot hide the attribute after it, because the parser has already said what is what.
 */

/** Elements that run, load or redirect: no markup of ours or of MathLive needs one. */
export const FORBIDDEN_ELEMENTS = ['script', 'iframe', 'object', 'embed', 'base', 'meta', 'link'];

/**
 * Elements whose content is read differently depending on where the HTML lands. The guard reads a string in one
 * place (a template, scripting off); the page may put the same string inside `<svg>`, or where scripting is on,
 * and there the text inside one of these can become elements, or end early and let what follows become markup.
 * A guard that judged one reading would pass the other, so none of them may pass. No markup of ours or of
 * MathLive uses one (measured: the enforced-policy test cleans nothing while every workspace runs).
 */
export const RAW_TEXT_ELEMENTS = ['style', 'noscript', 'textarea', 'title', 'xmp', 'noembed', 'noframes', 'plaintext'];

const REFUSED_ELEMENTS = new Set([...FORBIDDEN_ELEMENTS, ...RAW_TEXT_ELEMENTS]);

const ADDRESS_ATTRIBUTES = ['href', 'xlink:href', 'src', 'action', 'formaction'];

/**
 * The scheme that makes an address unsafe on this element, or null. Browsers drop tabs, line breaks and leading
 * spaces before they read the scheme, so they are dropped here first.
 *
 * - `javascript:` and `vbscript:` run the address as script.
 * - `data:` is a whole document carried in the address: a link or a form may open it, and SVG's `use` builds live
 *   elements out of it. Only a picture that is merely drawn passes (`data:image/…` on anything but `use`), which is
 *   what the policy's `img-src` allows.
 */
function unsafeScheme(address: string, element: string): string | null {
  let bare = '';
  for (const character of address) {
    if (character.charCodeAt(0) > 0x20) bare += character;
  }
  bare = bare.toLowerCase();
  if (bare.startsWith('javascript:')) return 'javascript:';
  if (bare.startsWith('vbscript:')) return 'vbscript:';
  if (bare.startsWith('data:') && (element === 'use' || !bare.startsWith('data:image/'))) return 'data:';
  return null;
}

/** Why an attribute is unsafe on this element, or null. */
function unsafeAttribute(attribute: Attr, element: string): string | null {
  const name = attribute.name.toLowerCase();
  if (name.startsWith('on')) return `the ${name} attribute`;
  if (name === 'srcdoc') return 'the srcdoc attribute';
  if (ADDRESS_ATTRIBUTES.includes(name)) {
    const scheme = unsafeScheme(attribute.value, element);
    if (scheme) return `a ${scheme} address in ${name}`;
  }
  return null;
}

/**
 * Walks every element under `root`, a template's own content included, and hands each find to `report`.
 * With `remove`, a forbidden element is taken out whole and an unsafe attribute is dropped.
 */
function walk(root: ParentNode, report: (what: string) => void, remove: boolean): void {
  for (const element of Array.from(root.children)) {
    const name = element.localName.toLowerCase();
    if (REFUSED_ELEMENTS.has(name)) {
      report(`<${name}>`);
      if (remove) element.remove();
      continue;
    }
    for (const attribute of Array.from(element.attributes)) {
      const why = unsafeAttribute(attribute, name);
      if (!why) continue;
      report(`${why} on <${name}>`);
      if (remove) element.removeAttributeNode(attribute);
    }
    walk(element, report, remove);
    if (name === 'template' && 'content' in element) walk((element as HTMLTemplateElement).content, report, remove);
  }
}

/** Everything unsafe in an already parsed fragment, in document order; empty when there is nothing. */
export function unsafeIn(fragment: DocumentFragment): string[] {
  const found: string[] = [];
  walk(fragment, (what) => found.push(what), false);
  return found;
}

/** Everything unsafe in a piece of HTML. `parse` must be inert: it may not run or load what it parses. */
export function findUnsafe(html: string, parse: (html: string) => DocumentFragment): string[] {
  return unsafeIn(parse(html));
}

/** The fragment as HTML with its unsafe parts removed. The fragment itself is left as it was. */
export function cleaned(fragment: DocumentFragment): string {
  const copy = fragment.cloneNode(true) as DocumentFragment;
  walk(copy, () => {}, true);
  const holder = (fragment.ownerDocument ?? document).createElement('div');
  holder.appendChild(copy);
  return holder.innerHTML;
}
