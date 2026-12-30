// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/** The notice's width on the page, in CSS pixels. It fits the narrowest screen the app supports (320). */
export const NOTICE_WIDTH = 304;
const PADDING = 20;

export interface NoticeWords { readonly title: string; readonly body: string }
export interface NoticeColors { readonly surface: string; readonly border: string; readonly ink: string; readonly mutedInk: string }
type Pen = Pick<CanvasRenderingContext2D,
  'setTransform' | 'beginPath' | 'roundRect' | 'fill' | 'stroke' | 'fillText' | 'measureText' | 'fillStyle' | 'strokeStyle' | 'lineWidth' | 'font' | 'textBaseline'>;

/** The words of `text` in lines no wider than `width`. */
export function linesOf(text: string, width: number, widthOf: (line: string) => number): string[] {
  const lines: string[] = [];
  for (const word of text.split(' ')) {
    const longer = lines.length > 0 ? `${lines.at(-1)} ${word}` : word;
    if (lines.length > 0 && widthOf(longer) <= width) lines[lines.length - 1] = longer;
    else lines.push(word);
  }
  return lines;
}

const FAMILY = "'Fira Sans Condensed', system-ui, sans-serif";
const TITLE_FONT = `600 19px ${FAMILY}`;
const BODY_FONT = `400 16px ${FAMILY}`;
export const NOTICE_FONTS = [TITLE_FONT, BODY_FONT];

/** What to write where, and how high the notice has to be for it. */
export function layOutNotice(pen: Pen, words: NoticeWords) {
  const lines: { text: string; title: boolean; y: number }[] = [];
  let y = PADDING;
  for (const [text, font, step, title] of [[words.title, TITLE_FONT, 25, true], [words.body, BODY_FONT, 21, false]] as const) {
    pen.font = font;
    for (const line of linesOf(text, NOTICE_WIDTH - 2 * PADDING, (part) => pen.measureText(part).width)) { lines.push({ text: line, title, y }); y += step; }
    y += title ? 7 : 0;
  }
  return { lines, height: y + PADDING - 4 };
}

/** Draws the notice, once, while the page is well. */
export function drawNotice(pen: Pen, scale: number, { lines, height }: ReturnType<typeof layOutNotice>, colors: NoticeColors): void {
  pen.setTransform(scale, 0, 0, scale, 0, 0);
  pen.beginPath();
  pen.roundRect(0.5, 0.5, NOTICE_WIDTH - 1, height - 1, 12);
  pen.fillStyle = colors.surface;
  // The surface lets a little of the page through; twice, and the words stand alone.
  pen.fill(); pen.fill();
  pen.strokeStyle = colors.border; pen.lineWidth = 1; pen.stroke();
  pen.textBaseline = 'top';
  for (const { text, title, y } of lines) {
    pen.font = title ? TITLE_FONT : BODY_FONT;
    pen.fillStyle = title ? colors.ink : colors.mutedInk;
    pen.fillText(text, PADDING, y);
  }
}
