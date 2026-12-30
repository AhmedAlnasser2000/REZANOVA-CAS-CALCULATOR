// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/**
 * Whether an SVG picture is safe to keep: no scripts, no animation, nothing from outside the file. It reads the file as
 * an XML parser does, one tag after the other, and refuses whatever is not well-formed, because what this check cannot
 * read a browser might. Every step moves forward, so the time grows with the length alone. The desktop app checks a
 * picture again with an XML parser of its own (src-tauri/src/notebook_storage/assets.rs) and has the same limits.
 */
const MAX_BYTES = 10 * 1024 * 1024;
const MAX_ELEMENTS = 100_000;
const MAX_ATTRIBUTES = 500_000;
const MAX_DEPTH = 256;

const FORBIDDEN_ELEMENTS = new Set([
  'script', 'foreignobject', 'animate', 'animatemotion', 'animatetransform', 'set',
  'iframe', 'object', 'embed', 'audio', 'video', 'image',
]);
/** A reference to something in the same picture. */
const INSIDE = /^#[A-Za-z_][\w:.-]*$/u;

const malformed = () => new Error('Notebook SVG root or nesting is invalid.');
const executable = () => new Error('Notebook SVG contains executable or external content.');

/** The text with its numeric character references written out: `u&#114;l(` is `url(` to a browser. */
const withoutReferences = (text: string) => text.replace(/&#(?:x([0-9a-f]{1,6})|(\d{1,7}));/giu, (whole, hex?: string, decimal?: string) => {
  const code = hex ? Number.parseInt(hex, 16) : Number(decimal);
  return code <= 0x10ffff ? String.fromCodePoint(code) : whole;
});

/** A `url(…)` that names anything but a part of the same picture, or never ends. */
function hasOutsideUrl(text: string): boolean {
  for (const { index, 0: opening } of text.matchAll(/url\s*\(/giu)) {
    const end = text.indexOf(')', index + opening.length);
    if (end < 0) return true;
    if (!INSIDE.test(text.slice(index + opening.length, end).trim().replace(/^['"]|['"]$/gu, '').trim())) return true;
  }
  return false;
}

const hasExecutableText = (text: string) => /<!doctype|<!entity|<\?/iu.test(text)
  || /javascript\s*:|data\s*:\s*text\/html|@import|expression\s*\(|behavior\s*:|-moz-binding/iu.test(text)
  || hasOutsideUrl(text);

/** The place after `end`, or an error when the file stops first. */
function after(source: string, end: string, from: number): number {
  const at = source.indexOf(end, from);
  if (at < 0) throw malformed();
  return at + end.length;
}

function checkAttribute(name: string, rawValue: string) {
  const key = name.toLowerCase();
  const value = withoutReferences(rawValue).trim();
  const isReference = key === 'href' || key.endsWith(':href');
  if (key.startsWith('on') || key === 'src' || (isReference && !INSIDE.test(value)) || hasOutsideUrl(value)) {
    throw new Error(`Notebook SVG contains unsafe attribute ${key}.`);
  }
}

/** Reads the picture tag by tag. */
function checkTags(source: string) {
  // XML's own spaces, and names up to anything that could end one.
  const tagName = /[^\s<>/="']+/uy;
  const attribute = /[ \t\r\n]+([^\s<>/="']+)[ \t\r\n]*=[ \t\r\n]*(?:"([^"<]*)"|'([^'<]*)')/uy;
  const tagEnd = /[ \t\r\n]*(\/?)>/uy;
  const open: string[] = [];
  let elements = 0;
  let attributes = 0;
  const read = (pattern: RegExp, from: number) => { pattern.lastIndex = from; return pattern.exec(source); };

  for (let at = source.indexOf('<'); at >= 0; at = source.indexOf('<', at)) {
    if (source.startsWith('<!--', at)) {
      // XML allows no `--` inside, and a web page would end the comment at `<!-->`.
      const end = after(source, '--', at + 4);
      if (source[end] !== '>' || /^-?>/u.test(source.slice(at + 4, at + 6))) throw malformed();
      at = end + 1;
      continue;
    }
    if (source.startsWith('<![CDATA[', at)) {
      if (open.length === 0) throw malformed();
      at = after(source, ']]>', at + 9);
      continue;
    }
    const closing = source[at + 1] === '/';
    const name = read(tagName, at + (closing ? 2 : 1))?.[0];
    if (!name) throw malformed();
    at = tagName.lastIndex;
    if (closing) {
      const end = read(tagEnd, at);
      if (!end || end[1] || open.pop() !== name) throw malformed();
      at = tagEnd.lastIndex;
      continue;
    }

    const localName = name.slice(name.lastIndexOf(':') + 1).toLowerCase();
    if (open.length === 0 && (elements > 0 || localName !== 'svg')) throw malformed();
    elements += 1;
    if (elements > MAX_ELEMENTS) throw new Error('Notebook SVG exceeds the element complexity budget.');
    if (FORBIDDEN_ELEMENTS.has(localName)) throw new Error(`Notebook SVG contains forbidden element ${localName}.`);
    for (let match = read(attribute, at); match; match = read(attribute, at)) {
      at = attribute.lastIndex;
      attributes += 1;
      if (attributes > MAX_ATTRIBUTES) throw new Error('Notebook SVG exceeds the attribute complexity budget.');
      checkAttribute(match[1], match[2] ?? match[3] ?? '');
    }
    const end = read(tagEnd, at);
    if (!end) throw malformed();
    at = tagEnd.lastIndex;
    if (!end[1]) open.push(name);
    if (open.length > MAX_DEPTH) throw new Error('Notebook SVG exceeds the nesting safety limit.');
  }
  if (elements === 0 || open.length > 0) throw malformed();
}

/** Throws, with the reason, unless the picture is safe to keep. */
export function checkSvg(bytes: Uint8Array): void {
  if (bytes.byteLength > MAX_BYTES) throw new Error('Notebook SVG exceeds the 10 MiB safety limit.');
  let source: string;
  try {
    source = new TextDecoder('utf-8', { fatal: true }).decode(bytes);
  } catch {
    throw new Error('Notebook SVG must be valid UTF-8.');
  }
  if (hasExecutableText(source) || hasExecutableText(withoutReferences(source))) throw executable();
  checkTags(source);
}
