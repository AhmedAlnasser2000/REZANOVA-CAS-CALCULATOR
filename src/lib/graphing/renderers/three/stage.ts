// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import * as THREE from 'three';

// The canvas and graphics context that a 3D graph is drawn with, kept for the next one (GRAPH3D-FIX1).
//
// A page may hold few contexts, and Three never lets go of one: every renderer that has drawn a lit surface stays
// registered with the lighting table that all of them share. So a context per opened view fills the memory of a phone
// until the browser closes the page. A closed view hands its context back here instead, and the next view draws on it.

export type GraphThreeStage = { readonly canvas: HTMLCanvasElement; readonly renderer: THREE.WebGLRenderer };

let kept: GraphThreeStage | null = null;

const isLost = ({ renderer }: GraphThreeStage) => renderer.getContext().isContextLost();
function release({ canvas, renderer }: GraphThreeStage) {
  renderer.dispose(); if (!renderer.getContext().isContextLost()) renderer.forceContextLoss(); canvas.width = canvas.height = 1;
}

function createStage(page: Document): GraphThreeStage {
  const canvas = page.createElement('canvas');
  canvas.className = 'graph-three-canvas'; canvas.setAttribute('aria-hidden', 'true');
  const context = canvas.getContext('webgl2', { antialias: true, powerPreference: 'high-performance' });
  if (!context) throw new Error('WebGL2 is unavailable.');
  const renderer = new THREE.WebGLRenderer({ canvas, context, antialias: true, powerPreference: 'high-performance' });
  renderer.outputColorSpace = THREE.SRGBColorSpace;
  renderer.shadowMap.enabled = false;
  return { canvas, renderer };
}

/** The context of the 3D view that was closed last, or a new one. */
export function takeGraphThreeStage(page: Document, create: (page: Document) => GraphThreeStage = createStage): GraphThreeStage {
  const stage = kept; kept = null;
  if (stage && !isLost(stage) && stage.canvas.ownerDocument === page) return stage;
  if (stage) release(stage);
  return create(page);
}

/** Takes a context back, without its picture: a canvas of one pixel holds no memory. */
export function returnGraphThreeStage(stage: GraphThreeStage) {
  const { canvas, renderer } = stage; canvas.remove(); delete canvas.dataset.gpuSurfaceResolution;
  if (kept || isLost(stage)) { release(stage); return; }
  renderer.renderLists.dispose(); renderer.setDrawingBufferSize(1, 1, 1); renderer.clear(); kept = stage;
}
