// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// The mark layer (W0A-5 MATHLIVE1 part 5b; page features plan §1): underlines drawn above a MathLive field, under the
// exact symbols the binder names, in our own layer (MathLive's rendering is never changed). The layer takes no pointer
// events, so typing and clicking go to the field; it redraws after every edit, caret move (the field may scroll),
// resize and font load.
import type { MathfieldElement } from 'mathlive';
import { forgetCachedBounds } from '../adapter';
import { boxesOfRange, placeAtoms, union, type AtomInfo, type PlacedAtom, type Rect } from './positions';

/**
 * A mark's kind sets its shape, so colour is never the only difference:
 * - an error is a wavy underline;
 * - a warning is a solid one;
 * - a hint is dotted;
 * - two meanings of one letter are dashed and double.
 */
export type MarkKind = 'error' | 'warning' | 'hint' | 'meaning-1' | 'meaning-2';

/** A mark: a UTF-16 range of the field's LaTeX, its kind, and its message (shown by the menu and the Problems list: the layer takes no pointer events). */
export interface Mark { readonly start: number; readonly end: number; readonly kind: MarkKind; readonly label: string }

/** The field's LaTeX, every caret offset's element info, and the atoms placed in the LaTeX. */
export interface FieldGeometry {
  readonly latex: string;
  readonly infos: readonly (AtomInfo | undefined)[];
  readonly placed: readonly PlacedAtom[] | undefined;
}

/** Reads a field's geometry through MathLive's public API, with live boxes (the adapter drops MathLive's cache). */
export function readGeometry(field: MathfieldElement): FieldGeometry {
  forgetCachedBounds(field);
  const latex = field.getValue();
  const infos: (AtomInfo | undefined)[] = [];
  for (let k = 0; k <= field.lastOffset; k++) {
    const info = field.getElementInfo(k);
    const b = info?.bounds;
    infos.push(info ? { depth: info.depth, latex: info.latex, bounds: b ? { left: b.left, top: b.top, right: b.right, bottom: b.bottom } : undefined } : undefined);
  }
  return { latex, infos, placed: placeAtoms(latex, infos) };
}

/** The screen rectangle of a LaTeX range in a field, if any of it is visible. */
export function rectOfRange(geometry: FieldGeometry, start: number, end: number): Rect | undefined {
  return geometry.placed ? union(boxesOfRange(geometry.placed, geometry.infos, start, end)) : undefined;
}

/** The LaTeX range of the symbol under a point in a field, if the point is on one. */
export function rangeAtPoint(field: MathfieldElement, geometry: FieldGeometry, x: number, y: number): { start: number; end: number } | undefined {
  if (!geometry.placed) return undefined;
  const offset = field.getOffsetFromPoint(x, y, { bias: 0 });
  for (const o of [offset, offset + 1]) {
    const atom = geometry.placed.find(a => a.offset === o && a.leaf);
    const b = geometry.infos[o]?.bounds;
    if (atom && b && b.left <= x && x <= b.right) return { start: atom.start, end: atom.end };
  }
  return undefined;
}

/** Draws marks under a field. `host` is the field's positioned wrapper; the layer is added to it. */
export class MarkLayer {
  readonly element: HTMLDivElement;
  private marks: readonly Mark[] = [];
  private frame = 0;
  private geometry: FieldGeometry | undefined;
  private readonly stop: (() => void)[] = [];
  private readonly field: MathfieldElement;
  private readonly host: HTMLElement;

  constructor(field: MathfieldElement, host: HTMLElement) {
    this.field = field;
    this.host = host;
    this.element = document.createElement('div');
    this.element.className = 'mle-layer';
    this.element.setAttribute('aria-hidden', 'true');
    host.appendChild(this.element);
    const schedule = () => this.schedule();
    for (const type of ['input', 'selection-change', 'focus', 'blur']) {
      field.addEventListener(type, schedule);
      this.stop.push(() => field.removeEventListener(type, schedule));
    }
    window.addEventListener('resize', schedule);
    this.stop.push(() => window.removeEventListener('resize', schedule));
    if (typeof ResizeObserver !== 'undefined') {
      const observer = new ResizeObserver(schedule);
      observer.observe(field);
      this.stop.push(() => observer.disconnect());
    }
    void document.fonts?.ready.then(schedule);
  }

  /** Replaces the marks; they are drawn on the next frame. */
  set(marks: readonly Mark[]): void {
    this.marks = marks;
    this.schedule();
  }

  /** The geometry of the last drawing (for clicks and menus). */
  get last(): FieldGeometry | undefined { return this.geometry; }

  schedule(): void {
    cancelAnimationFrame(this.frame);
    this.frame = requestAnimationFrame(() => this.draw());
  }

  /** Draws now. When the atoms do not match the LaTeX, nothing is drawn (`data-state="unplaced"`). */
  draw(): void {
    this.geometry = readGeometry(this.field);
    this.element.replaceChildren();
    if (!this.geometry.placed) { this.element.dataset.state = 'unplaced'; return; }
    const origin = this.host.getBoundingClientRect();
    for (const mark of this.marks) {
      const rect = rectOfRange(this.geometry, mark.start, mark.end);
      if (!rect) continue;
      const el = document.createElement('div');
      el.className = `mle-mark mle-mark--${mark.kind}`;
      el.dataset.start = String(mark.start);
      el.dataset.end = String(mark.end);
      el.style.left = `${rect.left - origin.left}px`;
      el.style.top = `${rect.bottom - origin.top + 1}px`;
      el.style.width = `${Math.max(rect.right - rect.left, 6)}px`;
      this.element.appendChild(el);
    }
    this.element.dataset.state = 'drawn';
  }

  destroy(): void {
    cancelAnimationFrame(this.frame);
    for (const stop of this.stop) stop();
    this.element.remove();
  }
}
