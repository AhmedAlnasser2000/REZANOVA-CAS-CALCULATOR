// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// The CSS features G2 THEME1's engine probe checks (docs/architecture/app-shell/theme-token-contract.md §5). Each
// check is a JavaScript expression run in a blank page of the engine; `caniuse` names the caniuse-lite feature that
// says whether the web build's browserslist target supports it, where caniuse-lite has one; `g2` marks what G2 uses.

export const FEATURES = [
  { id: 'custom-properties', g2: true, label: 'Custom properties and var()', caniuse: 'css-variables', check: `CSS.supports('--x', '1') && CSS.supports('color', 'var(--x)')` },
  { id: 'color-mix', g2: true, label: 'color-mix() in srgb', check: `CSS.supports('color', 'color-mix(in srgb, red 50%, blue)')` },
  { id: 'color-mix-var', g2: true, label: 'color-mix() with var(), computed', check: `computedColor('--a: rgb(255, 0, 0); color: color-mix(in srgb, var(--a) 50%, rgb(0, 0, 255))')` },
  { id: 'color-mix-transparent', g2: true, label: 'color-mix() with transparent, computed', check: `computedColor('--a: rgb(255, 0, 0); color: color-mix(in srgb, var(--a) 20%, transparent)')` },
  { id: 'color-mix-oklab', label: 'color-mix() in oklab', check: `CSS.supports('color', 'color-mix(in oklab, red, blue)')` },
  { id: 'oklch', label: 'oklch()', caniuse: 'css-lch-lab', check: `CSS.supports('color', 'oklch(60% 0.1 120)')` },
  { id: 'relative-color', label: 'Relative colour (rgb(from …))', caniuse: 'css-relative-colors', check: `CSS.supports('color', 'rgb(from red r g b / 50%)')` },
  { id: 'light-dark', label: 'light-dark()', check: `CSS.supports('color', 'light-dark(red, blue)')` },
  { id: 'contrast-color', label: 'contrast-color()', check: `CSS.supports('color', 'contrast-color(red)')` },
  { id: 'layer', label: '@layer', caniuse: 'css-cascade-layers', check: `ruleType('@layer a { .x { color: red } }') === 'CSSLayerBlockRule'` },
  { id: 'nesting', label: 'Nesting (&)', caniuse: 'css-nesting', check: `nested('.p { color: red; & .c { color: blue } }')` },
  { id: 'scope', label: '@scope', caniuse: 'css-cascade-scope', check: `ruleType('@scope (.a) { .b { color: red } }') === 'CSSScopeRule'` },
  { id: 'property', label: '@property', check: `ruleType('@property --p { syntax: "<color>"; inherits: false; initial-value: red }') === 'CSSPropertyRule'` },
  { id: 'has', label: ':has()', caniuse: 'css-has', check: `CSS.supports('selector(:has(a))')` },
  { id: 'container', label: '@container (size)', caniuse: 'css-container-queries', check: `CSS.supports('container-type', 'inline-size') && ruleType('@container (min-width: 1px) { .x { color: red } }') === 'CSSContainerRule'` },
  { id: 'starting-style', label: '@starting-style', check: `ruleType('@starting-style { .x { opacity: 0 } }') === 'CSSStartingStyleRule'` },
  { id: 'text-wrap-balance', label: 'text-wrap: balance', caniuse: 'css-text-wrap-balance', check: `CSS.supports('text-wrap', 'balance')` },
  { id: 'text-wrap-pretty', label: 'text-wrap: pretty', check: `CSS.supports('text-wrap', 'pretty')` },
  { id: 'field-sizing', label: 'field-sizing: content', check: `CSS.supports('field-sizing', 'content')` },
  { id: 'anchor', label: 'Anchor positioning', caniuse: 'css-anchor-positioning', check: `CSS.supports('anchor-name', '--a') && CSS.supports('position-anchor', '--a')` },
  { id: 'mask-image', label: 'mask-image (unprefixed)', caniuse: 'css-masks', check: `CSS.supports('mask-image', 'linear-gradient(red, blue)')` },
  { id: 'webkit-mask-image', g2: true, label: '-webkit-mask-image', check: `CSS.supports('-webkit-mask-image', 'linear-gradient(red, blue)')` },
  { id: 'backdrop-filter', label: 'backdrop-filter (unprefixed)', caniuse: 'css-backdrop-filter', check: `CSS.supports('backdrop-filter', 'blur(2px)')` },
  { id: 'scrollbar-width', label: 'scrollbar-width / scrollbar-color', caniuse: 'css-scrollbar', check: `CSS.supports('scrollbar-width', 'thin') && CSS.supports('scrollbar-color', 'red blue')` },
  { id: 'prefers-contrast', label: '@media (prefers-contrast)', check: `matchMedia('(prefers-contrast: more)').media !== 'not all'` },
  { id: 'prefers-reduced-transparency', label: '@media (prefers-reduced-transparency)', check: `matchMedia('(prefers-reduced-transparency: reduce)').media !== 'not all'` },
  { id: 'forced-colors', label: '@media (forced-colors)', check: `matchMedia('(forced-colors: active)').media !== 'not all'` },
];

/** The page script: helpers, then every check, returned as a JSON array in FEATURES order (no ids in the code). */
export function probeScript() {
  const checks = FEATURES.map((f) => `  out.push(attempt(() => ${f.check}));`).join('\n');
  return `
const sheet = (css) => { const s = document.createElement('style'); s.textContent = css; document.head.appendChild(s); const r = s.sheet; return [s, r]; };
function ruleType(css) { const [s, r] = sheet(css); const t = r.cssRules.length ? r.cssRules[0].constructor.name : 'none'; s.remove(); return t; }
function nested(css) { const [s, r] = sheet(css); const rule = r.cssRules[0]; const ok = !!(rule && rule.cssRules && rule.cssRules.length === 1); s.remove(); return ok; }
function computedColor(style) { const d = document.createElement('div'); d.setAttribute('style', style); document.body.appendChild(d); const c = getComputedStyle(d).color; d.remove(); return c === 'rgb(0, 0, 0)' || c === '' ? false : c; }
function attempt(f) { try { return f(); } catch (e) { return false; } }
const out = [];
${checks}
return JSON.stringify(out);
`;
}

/** The page script's array, keyed by feature id. */
export function keyResults(list) {
  if (!Array.isArray(list) || list.length !== FEATURES.length) throw new Error('the probe returned an unexpected result');
  return Object.fromEntries(FEATURES.map((f, i) => [f.id, list[i]]));
}
