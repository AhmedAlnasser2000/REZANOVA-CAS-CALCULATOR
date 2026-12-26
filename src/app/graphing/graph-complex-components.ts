// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { GraphComplexDomainTileRuntimeV1 } from '../../lib/graphing';

// The colours of the 2×2 component pictures, where a complex map can be infinite. A value v takes the share
// |v| / (|v| + s) of the colour range, s being the typical size of f in the view: the global operator of Reinhard, Stark,
// Shirley and Ferwerda (Photographic Tone Reproduction for Digital Images, 2002, equations 2 and 3). Their typical value
// is a logarithmic average, which needs a small constant wherever f is zero; the median needs none, and no pole can move
// it while the view holds more ordinary points than points near poles. Re f, Im f and |f| share s, so a colour is the
// same number in all three. The graphics card has the same rule (`renderers/gpu/complex-shading.ts`).

/** The typical size of f: the median of |f| over the samples where it is finite and not zero. */
export function complexTypicalSize(values: GraphComplexDomainTileRuntimeV1['values']) {
  const sizes = new Float32Array(values.length / 4); let count = 0;
  for (let offset = 2; offset < values.length; offset += 4) {
    const size = values[offset]!; if (size > 0 && size < Infinity) sizes[count++] = size;
  }
  return count === 0 ? 1 : sizes.subarray(0, count).sort()[count >> 1]!;
}

/** The place of a value in the colour range, from −1 to 1; an infinite value has the end of it. */
export const complexComponentShare = (value: number, typical: number) => Math.sign(value) * (1 - typical / (Math.abs(value) + typical));

/** Blue below zero, dark at zero, yellow above it; undefined points have the background's colour. */
export function complexComponentColor(value: number, typical: number): readonly [number, number, number, number] {
  if (Number.isNaN(value)) return [8, 17, 20, 255];
  const share = complexComponentShare(value, typical);
  return share >= 0
    ? [Math.round(40 + share * 215), Math.round(70 + share * 120), Math.round(110 - share * 70), 255]
    : [Math.round(40 - share * 50), Math.round(70 - share * 100), Math.round(110 - share * 145), 255];
}
