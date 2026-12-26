// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import * as THREE from 'three';
import { describe, expect, it } from 'vitest';
import type { GraphCameraStateV1 } from '../../contracts';
import { GRAPH_COLOR_TOKENS, defaultGraphItemPresentation, resolveGraphPresentationColor } from '../../presentation';
import { GRAPH_SPACE_NAMES } from '../../spaces';
import { GraphSpaceScene, groundLevels } from './space';
import { spaceColors } from './space-colors.test-support';

const look = { minor: 0.13, major: 0.26 }; const both = { minor: true, major: true };

describe('the lines of the ground', () => {
  it('stand at 1, 5, 10, 50 …, each kind on the finer one, whatever the zoom', () => {
    for (let power = -9; power <= 9; power += 0.173) {
      const units = 10 ** power; const levels = groundLevels(units, look, both); expect(levels).toHaveLength(4);
      levels.forEach(({ spacing, strength }, at) => {
        expect(String(Number(spacing.toPrecision(3)).toExponential())[0]).toMatch(/[15]/u); expect(strength).toBeGreaterThanOrEqual(0); expect(strength).toBeLessThanOrEqual(look.major);
        if (at > 0) { const ratio = spacing / levels[at - 1]!.spacing; expect(Math.abs(ratio - Math.round(ratio))).toBeLessThan(1e-9); expect(strength).toBeGreaterThanOrEqual(levels[at - 1]!.strength); }
      });
      // Never closer than 7 pixels, and the coarsest ones at full strength.
      expect(levels[0]!.spacing / units).toBeGreaterThan(7); expect(levels[3]!.strength).toBeCloseTo(look.major, 12);
    }
  });

  it('come and go gradually: no line jumps while zooming', () => {
    const strengthOf = (units: number, spacing: number) => groundLevels(units, look, both).find((level) => Math.abs(level.spacing / spacing - 1) < 1e-9)?.strength ?? (spacing / units < 8 ? 0 : look.major);
    for (const spacing of [0.5, 1, 5]) for (let units = 0.001; units < 2; units *= 1.01) expect(Math.abs(strengthOf(units * 1.01, spacing) - strengthOf(units, spacing))).toBeLessThan(0.01);
  });
});

describe('the space around a 3D graph', () => {
  const state = (x: number, y: number, away: number): GraphCameraStateV1 => ({ version: 1, projection: 'perspective', orientation: 'free', position: { x, y: y - away, z: away }, target: { x, y, z: 0 }, up: { x: 0, y: 0, z: 1 }, perspectiveFovDegrees: 45, orthographicScale: 1 });
  const uniforms = (saved: GraphCameraStateV1) => {
    const scene = new GraphSpaceScene(); const camera = new THREE.PerspectiveCamera(45, 1.5, 0.01, 1e4); const { position, target } = saved;
    camera.position.set(position.x, position.y, position.z); camera.up.set(0, 0, 1); camera.lookAt(target.x, target.y, target.z); camera.updateMatrixWorld(); scene.setLines(both); scene.look(saved, camera, 1.5, 600, 1);
    let found: THREE.ShaderMaterial['uniforms'] = {}; scene.root.traverse((entry) => { const material = (entry as THREE.Mesh).material as THREE.ShaderMaterial | undefined; if (material?.name === 'graph-ground') found = material.uniforms; }); return found;
  };

  it('keeps the lines exact far from 0, where a graphics card alone would lose them', () => {
    // The camera stands 0.25 past a line, a hundred million units out; what the card gets is that 0.25, not the hundred million.
    const { uEyeX, uSpacing } = uniforms(state(100_000_000.25, 0, 20)); const spacing = (uSpacing!.value as THREE.Vector4).toArray(); const at = (uEyeX!.value as THREE.Vector4).toArray();
    spacing.forEach((step, index) => { expect(at[index]).toBeGreaterThanOrEqual(0); expect(at[index]).toBeLessThan(step); }); expect(at[spacing.indexOf(1)]).toBeCloseTo(0.25, 6);
    const left = uniforms(state(-0.25, 0, 20)); expect((left.uEyeX!.value as THREE.Vector4).toArray()[(left.uSpacing!.value as THREE.Vector4).toArray().indexOf(1)]).toBeCloseTo(0.75, 12);
  });

  it('keeps every curve colour apart from the sky and the ground, at a contrast of 3 or more', () => {
    const light = (color: string) => { const { r, g, b } = new THREE.Color(color); return 0.2126 * r + 0.7152 * g + 0.0722 * b; };
    const contrast = (one: string, other: string) => { const [high, low] = [light(one), light(other)].sort((a, b) => b - a); return (high! + 0.05) / (low! + 0.05); };
    for (const { value: space } of GRAPH_SPACE_NAMES) for (const mode of ['standard', 'color-vision-friendly'] as const) for (const token of GRAPH_COLOR_TOKENS) {
      const { edge, zenith, high, horizon, ground } = spaceColors(space); const { horizon: line } = spaceColors(space, true); expect(line).toMatch(/^#/u); expect(zenith).toMatch(/^#/u); const color = resolveGraphPresentationColor({ ...defaultGraphItemPresentation(0), color: { kind: 'token', token } }, mode);
      for (const beside of edge ? [edge] : [zenith, high, horizon, line, ground]) expect(contrast(color, beside), `${space} ${mode} ${token} on ${beside}`).toBeGreaterThanOrEqual(3);
    }
  });
});
