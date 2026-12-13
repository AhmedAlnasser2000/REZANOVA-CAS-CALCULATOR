// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// The colours-and-paint ratchet (G2 THEME1; theme token contract §2 rule 1 and §5): raw colours, gradients, shadows
// and blurs belong in the theme files only (src/styles/themes/). Every other source file has a count of each that may
// only go down (tools/colour-literal-baseline.json); a file not in the baseline must have none. Theme tokens used
// with a contract prefix must be defined, and every theme file must define the same tokens.
//
// No TypeScript compiler API: stylesheets are read with PostCSS, scripts by a small scanner that keeps only the
// contents of string literals.
import { existsSync, readdirSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import postcss from 'postcss';

export const BASELINE_REPO_PATH = 'tools/colour-literal-baseline.json';
export const THEME_DIR = 'src/styles/themes/';
export const TOKEN_PREFIXES = ['surface-', 'ink-', 'role-', 'diag-', 'status-', 'btn-', 'border-', 'shadow-', 'backdrop-',
  'radius-', 'focus-', 'field-', 'tab-', 'accent-', 'paint-', 'chip-'];

const NAMED = new Set(('aliceblue antiquewhite aqua aquamarine azure beige bisque black blanchedalmond blue blueviolet brown '
  + 'burlywood cadetblue chartreuse chocolate coral cornflowerblue cornsilk crimson cyan darkblue darkcyan darkgoldenrod darkgray '
  + 'darkgreen darkgrey darkkhaki darkmagenta darkolivegreen darkorange darkorchid darkred darksalmon darkseagreen darkslateblue '
  + 'darkslategray darkslategrey darkturquoise darkviolet deeppink deepskyblue dimgray dimgrey dodgerblue firebrick floralwhite '
  + 'forestgreen fuchsia gainsboro ghostwhite gold goldenrod gray green greenyellow grey honeydew hotpink indianred indigo ivory '
  + 'khaki lavender lavenderblush lawngreen lemonchiffon lightblue lightcoral lightcyan lightgoldenrodyellow lightgray lightgreen '
  + 'lightgrey lightpink lightsalmon lightseagreen lightskyblue lightslategray lightslategrey lightsteelblue lightyellow lime '
  + 'limegreen linen magenta maroon mediumaquamarine mediumblue mediumorchid mediumpurple mediumseagreen mediumslateblue '
  + 'mediumspringgreen mediumturquoise mediumvioletred midnightblue mintcream mistyrose moccasin navajowhite navy oldlace olive '
  + 'olivedrab orange orangered orchid palegoldenrod palegreen paleturquoise palevioletred papayawhip peachpuff peru pink plum '
  + 'powderblue purple rebeccapurple red rosybrown royalblue saddlebrown salmon sandybrown seagreen seashell sienna silver skyblue '
  + 'slateblue slategray slategrey snow springgreen steelblue tan teal thistle tomato turquoise violet wheat white whitesmoke '
  + 'yellow yellowgreen').split(' '));

const HEX = /#(?:[0-9a-fA-F]{8}|[0-9a-fA-F]{6}|[0-9a-fA-F]{3,4})(?![0-9a-zA-Z_-])/g;
const URL_HEX = /%23(?:[0-9a-fA-F]{8}|[0-9a-fA-F]{6}|[0-9a-fA-F]{3,4})(?![0-9a-zA-Z])/g;
const COLOUR_FN = /(?<![\w-])(?:rgba?|hsla?|hwb|lab|lch|oklab|oklch|color)\(/gi;
const GRADIENT = /(?<![\w-])(?:repeating-)?(?:linear|radial|conic)-gradient\(/gi;
const COLOUR_PROPERTY = /color|background|border|outline|shadow|fill|stroke|column-rule|text-decoration|filter|mask|^--/i;

const count = (text, re) => (text.match(re) ?? []).length;
const onlyVar = (value) => /^(?:var\(--[\w-]+(?:,[^()]*)?\)|none|inherit|initial|unset|revert)$/i.test(value.trim());

/** Raw colours in one CSS value (hex, %23hex in data URIs, colour functions and named colours where a colour fits). */
export function countValueColours(value, property = '--') {
  let n = count(value, HEX) + count(value, URL_HEX) + count(value, COLOUR_FN);
  if (COLOUR_PROPERTY.test(property)) {
    const bare = value.replace(/url\([^)]*\)|"[^"]*"|'[^']*'|var\(--[\w-]+/g, ' ');
    for (const word of bare.match(/(?<![\w-])[a-zA-Z]+(?![\w-])/g) ?? []) if (NAMED.has(word.toLowerCase())) n++;
  }
  return n;
}

/** Gradients, shadows and blurs in one CSS declaration that are not just a token. */
export function countValuePaint(value, property) {
  let n = count(value, GRADIENT);
  const prop = property.toLowerCase();
  if ((prop === 'box-shadow' || prop === 'text-shadow') && !onlyVar(value)) n++;
  else if ((prop === 'filter' || prop === 'backdrop-filter' || prop === '-webkit-backdrop-filter') && /(?:blur|drop-shadow)\(/i.test(value) && !onlyVar(value)) n++;
  return n;
}

/** Colour and paint counts of a stylesheet. */
export function scanCss(text) {
  const out = { colours: 0, paint: 0 };
  postcss.parse(text).walkDecls((decl) => {
    out.colours += countValueColours(decl.value, decl.prop);
    out.paint += countValuePaint(decl.value, decl.prop);
  });
  return out;
}

/** The contents of the string and template literals of a script, comments dropped (enough for colour literals). */
export function scriptStrings(text) {
  const parts = [];
  let i = 0;
  while (i < text.length) {
    const c = text[i];
    const next = text[i + 1];
    if (c === '/' && next === '/') {
      i = text.indexOf('\n', i);
      if (i < 0) break;
    } else if (c === '/' && next === '*') {
      i = text.indexOf('*/', i + 2);
      if (i < 0) break;
      i += 2;
    } else if (c === '"' || c === "'" || c === '`') {
      let j = i + 1;
      let s = '';
      while (j < text.length && text[j] !== c) {
        if (text[j] === '\\') {
          s += text[j + 1] ?? '';
          j += 2;
          continue;
        }
        if (c === '`' && text[j] === '$' && text[j + 1] === '{') {
          let depth = 1;
          j += 2;
          while (j < text.length && depth > 0) {
            if (text[j] === '{') depth++;
            else if (text[j] === '}') depth--;
            j++;
          }
          s += ' ';
          continue;
        }
        if (c !== '`' && text[j] === '\n') break;
        s += text[j];
        j++;
      }
      parts.push(s);
      i = j + 1;
    } else {
      i++;
    }
  }
  return parts;
}

/** Colour and paint counts of a script: hex values, colour functions and gradients inside strings. */
export function scanScript(text) {
  const out = { colours: 0, paint: 0 };
  for (const s of scriptStrings(text)) {
    out.colours += count(s, HEX) + count(s, URL_HEX) + count(s, COLOUR_FN);
    out.paint += count(s, GRADIENT);
  }
  return out;
}

const isScript = (p) => /\.(?:ts|tsx)$/.test(p) && !/\.d\.ts$/.test(p) && !/\.(?:test|spec)\.[tj]sx?$/.test(p) && !p.includes('/__golden__/');
const isStylesheet = (p) => p.endsWith('.css');
export const isThemeFile = (p) => p.startsWith(THEME_DIR) && p.endsWith('.css');

/** Every scanned source file under src/, as repository paths. */
export function listFiles(rootDir) {
  const out = [];
  const walk = (dir) => {
    for (const name of readdirSync(path.join(rootDir, dir))) {
      const rel = `${dir}/${name}`;
      if (statSync(path.join(rootDir, rel)).isDirectory()) walk(rel);
      else if (isScript(rel) || isStylesheet(rel)) out.push(rel);
    }
  };
  if (existsSync(path.join(rootDir, 'src'))) walk('src');
  return out.sort();
}

/** Counts per file, theme files left out. */
export function measure(rootDir) {
  const counts = {};
  for (const file of listFiles(rootDir)) {
    if (isThemeFile(file)) continue;
    const text = readFileSync(path.join(rootDir, file), 'utf8');
    counts[file] = isStylesheet(file) ? scanCss(text) : scanScript(text);
  }
  return counts;
}

export function loadBaseline(rootDir) {
  const file = path.join(rootDir, BASELINE_REPO_PATH);
  if (!existsSync(file)) return {};
  const parsed = JSON.parse(readFileSync(file, 'utf8'));
  if (parsed.schemaVersion !== 1 || typeof parsed.files !== 'object') throw new Error(`${BASELINE_REPO_PATH} must have schemaVersion 1 and files`);
  return parsed.files;
}

/** Custom properties a stylesheet defines, and the ones it reads with var(). */
function properties(text) {
  const defined = new Set();
  const read = new Set();
  postcss.parse(text).walkDecls((decl) => {
    if (decl.prop.startsWith('--')) defined.add(decl.prop.slice(2));
    for (const m of decl.value.matchAll(/var\(--([\w-]+)/g)) read.add(m[1]);
  });
  return { defined, read };
}

// Contract-prefixed variables that frozen files read although nothing defines them, so the declaration is dropped
// (graphing.css's two color-mix() borders never draw). Defining them would change those screens; each entry goes when
// its file converts, and an entry whose read is gone fails.
export const KNOWN_UNDEFINED = { 'src/styles/app/graphing.css': ['border-subtle'] };

/** Token errors: themes that disagree, and contract-prefixed tokens read but defined nowhere. */
export function checkTokens(rootDir, known = KNOWN_UNDEFINED) {
  const errors = [];
  const files = listFiles(rootDir);
  const themes = files.filter(isThemeFile);
  if (!themes.length) return errors;
  const sets = themes.map((f) => [f, properties(readFileSync(path.join(rootDir, f), 'utf8')).defined]);
  const all = new Set(sets.flatMap(([, s]) => [...s]));
  for (const [file, set] of sets) {
    const missing = [...all].filter((t) => !set.has(t));
    if (missing.length) errors.push(`${file} does not define ${missing.slice(0, 8).map((t) => `--${t}`).join(', ')}${missing.length > 8 ? ` and ${missing.length - 8} more` : ''}; every theme file must define the same tokens`);
  }
  // A variable another stylesheet defines exists too (the shell's own variables, until it converts).
  const sheets = files.filter((f) => isStylesheet(f) && !isThemeFile(f))
    .map((f) => [f, properties(readFileSync(path.join(rootDir, f), 'utf8'))]);
  const defined = new Set([...all, ...sheets.flatMap(([, p]) => [...p.defined])]);
  for (const [file, { read }] of sheets) {
    for (const name of read) {
      if (TOKEN_PREFIXES.some((p) => name.startsWith(p)) && !defined.has(name) && !known[file]?.includes(name)) {
        errors.push(`${file} reads --${name}, which no theme file defines`);
      }
    }
  }
  for (const [file, names] of Object.entries(known)) {
    const read = sheets.find(([f]) => f === file)?.[1].read ?? new Set();
    for (const name of names) {
      if (!read.has(name) || defined.has(name)) errors.push(`KNOWN_UNDEFINED lists --${name} in ${file}, which no longer reads it undefined; remove the entry`);
    }
  }
  return errors;
}

/** Checks the counts against the baseline; returns { ok, errors, counts }. */
export function validate({ rootDir, baseline = loadBaseline(rootDir), known = KNOWN_UNDEFINED }) {
  const counts = measure(rootDir);
  const errors = [];
  for (const [file, entry] of Object.entries(baseline)) {
    if (!(file in counts)) {
      errors.push(`${BASELINE_REPO_PATH} lists "${file}" but that file is gone (or is a theme file); remove the entry with npm run update:colour-literals`);
      continue;
    }
    const now = counts[file];
    for (const kind of ['colours', 'paint']) {
      if (now[kind] > entry[kind]) {
        errors.push(`${file} has ${now[kind]} raw ${kind === 'colours' ? 'colours' : 'gradients, shadows or blurs'}, more than its ${entry[kind]}; use theme tokens (var(--…), defined in ${THEME_DIR})`);
      }
    }
    if (now.colours < entry.colours || now.paint < entry.paint) {
      errors.push(`${file} is down to ${now.colours} colours and ${now.paint} paint (baseline ${entry.colours}, ${entry.paint}); lower its entry with npm run update:colour-literals`);
    }
  }
  for (const [file, now] of Object.entries(counts)) {
    if (!(file in baseline) && (now.colours || now.paint)) {
      errors.push(`${file} has ${now.colours} raw colours and ${now.paint} gradients, shadows or blurs; outside ${THEME_DIR} use theme tokens (var(--…)) instead`);
    }
  }
  errors.push(...checkTokens(rootDir, known));
  return { ok: errors.length === 0, errors, counts };
}

/** Lowers or removes entries to today's counts; never raises one or adds a file. Returns the new baseline. */
export function lowerBaseline({ rootDir, baseline = loadBaseline(rootDir), write = true }) {
  const counts = measure(rootDir);
  const next = {};
  for (const file of Object.keys(baseline).sort()) {
    const now = counts[file];
    if (!now) continue;
    const entry = { colours: Math.min(now.colours, baseline[file].colours), paint: Math.min(now.paint, baseline[file].paint) };
    if (entry.colours || entry.paint) next[file] = entry;
  }
  if (write) writeBaseline(rootDir, next);
  return next;
}

/** Writes a baseline (sorted). */
export function writeBaseline(rootDir, files) {
  const sorted = Object.fromEntries(Object.keys(files).sort().map((f) => [f, files[f]]));
  writeFileSync(path.join(rootDir, BASELINE_REPO_PATH), `${JSON.stringify({ schemaVersion: 1, files: sorted }, null, 2)}\n`);
}

/** Records today's counts as the first baseline (only when none exists). */
export function createBaseline(rootDir) {
  if (existsSync(path.join(rootDir, BASELINE_REPO_PATH))) throw new Error(`${BASELINE_REPO_PATH} exists; it may only be lowered`);
  const counts = measure(rootDir);
  writeBaseline(rootDir, Object.fromEntries(Object.entries(counts).filter(([, c]) => c.colours || c.paint)));
}

export function summarize(counts) {
  const files = Object.values(counts);
  return {
    files: files.length,
    withColours: files.filter((c) => c.colours).length,
    colours: files.reduce((a, c) => a + c.colours, 0),
    paint: files.reduce((a, c) => a + c.paint, 0),
  };
}
