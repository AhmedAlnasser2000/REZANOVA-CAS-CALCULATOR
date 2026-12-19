// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/**
 * TRUSTED-TYPES1 (docs/architecture/app-shell/trusted-types1-spec.md §4.3): CSS the app makes while running
 * (a print page size, Notebook's page layout) goes into a stylesheet made by script, not a `<style>` element.
 *
 * **Why:** the policy's `style-src-elem 'self'` allows only our own stylesheet files to create style elements,
 * so markup that reaches the page, from an import or a dependency, cannot bring a `<style>` of its own to cover
 * or restyle the app. A stylesheet made by script (`new CSSStyleSheet()`) is not markup and is not governed by
 * that rule (measured in Chromium 158 and WebKitGTK 2.52: it applies with no report, a `<style>` element is
 * refused).
 *
 * Every browser the app supports has such stylesheets (Safari from 16.4). Where they are missing (the test
 * environment) a `<style>` element is used, as before.
 */
export type AdoptedSheet = {
  /** Replaces every rule with this text. Ignored after `remove()`. */
  replace(css: string): void;
  /** Takes the stylesheet away. Safe to call twice. */
  remove(): void;
};

type Adopting = { adoptedStyleSheets?: CSSStyleSheet[] };

export function adoptSheet(target: Document | ShadowRoot, css = '', media?: string): AdoptedSheet {
  const adopting = target as unknown as Adopting;
  if (Array.isArray(adopting.adoptedStyleSheets) && typeof CSSStyleSheet === 'function') {
    let sheet: CSSStyleSheet | null = new CSSStyleSheet(media ? { media } : undefined);
    sheet.replaceSync(css);
    adopting.adoptedStyleSheets = [...adopting.adoptedStyleSheets, sheet];
    return {
      replace: (next) => sheet?.replaceSync(next),
      remove: () => {
        adopting.adoptedStyleSheets = (adopting.adoptedStyleSheets ?? []).filter((adopted) => adopted !== sheet);
        sheet = null;
      },
    };
  }

  const owner = 'head' in target ? target : target.ownerDocument;
  let element: HTMLStyleElement | null = owner.createElement('style');
  if (media) element.media = media;
  element.textContent = css;
  ('head' in target ? target.head : target).append(element);
  return {
    replace: (next) => {
      if (element) element.textContent = next;
    },
    remove: () => {
      element?.remove();
      element = null;
    },
  };
}
