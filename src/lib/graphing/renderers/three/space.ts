// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import * as THREE from 'three';
import { Line2 } from 'three/addons/lines/Line2.js';
import { LineGeometry } from 'three/addons/lines/LineGeometry.js';
import { LineMaterial } from 'three/addons/lines/LineMaterial.js';
import type { GraphCameraStateV1, GraphSpaceColorsV1, GraphSpaceV1 } from '../../contracts';
import { GRAPH_HORIZON, GRAPH_SPACES } from '../../spaces';

// The space around a 3D graph (APP-FRAME1 F3b). The sky is a colour for every direction of sight, painted under
// everything, so it can never hide a curve. The ground is the endless plane z = 0: every pixel's line of sight is met
// with it, and only its lines are drawn, so what lies below the ground still shows.

/** Lines at 1, 5, 10, 50, 100 …: each kind lies on the finer one, so a zoom only strengthens or weakens lines. */
const spacingAt = (step: number) => 10 ** Math.floor(step / 2) * (step % 2 === 0 ? 1 : 5);
const LEVELS = 4;
/** How far apart lines are, in pixels at what is looked at, when they begin to show, are fine lines, and are coarse ones. */
const APART = [7, 14, 70] as const;
const rise = (from: number, to: number, value: number) => { const t = Math.min(1, Math.max(0, Math.log(value / from) / Math.log(to / from))); return t * t * (3 - 2 * t); };

export type GroundLines = { readonly minor: boolean; readonly major: boolean };
type GroundLevel = { readonly spacing: number; readonly strength: number };

/** The lines of the ground at a zoom, given in graph units per pixel at what is looked at. */
export function groundLevels(unitsPerPixel: number, look: { readonly minor: number; readonly major: number }, lines: GroundLines): GroundLevel[] {
  const least = unitsPerPixel * APART[0]; let first = 2 * Math.floor(Math.log10(least));
  while (spacingAt(first) <= least) first += 1;
  return Array.from({ length: LEVELS }, (_, at) => {
    const spacing = spacingAt(first + at); const apart = spacing / unitsPerPixel;
    const fine = lines.minor ? look.minor : 0;
    return { spacing, strength: fine * rise(APART[0], APART[1], apart) + (lines.major ? look.major - fine : 0) * rise(APART[1], APART[2], apart) };
  });
}

/** Where a place stands between two lines of the ground; worked out in full precision, so a graph far from 0 has sharp lines too. */
const within = (value: number, spacing: number) => { const rest = value % spacing; return rest < 0 ? rest + spacing : rest; };

const VERTEX = /* glsl */`
  uniform vec3 uAhead, uAcross, uAbove;
  uniform bool uFlat;
  varying vec3 vSight, vFrom;
  void main() {
    vec3 offset = uAcross * position.x + uAbove * position.y;
    vSight = uFlat ? uAhead : uAhead + offset;
    vFrom = uFlat ? offset : vec3(0.0);
    gl_Position = vec4(position.xy, 0.0, 1.0);
  }`;

const SKY = /* glsl */`
  uniform vec3 uZenith, uHigh, uHorizon, uGround;
  uniform float uSkyReach, uGroundReach;
  uniform bool uFlat;
  varying vec3 vSight, vFrom;
  void main() {
    float up = normalize(vSight).z;
    vec3 sky = mix(mix(uHigh, uHorizon, exp(-up / uSkyReach)), uZenith, smoothstep(0.05, 0.85, up));
    vec3 color = uFlat ? uGround : up > 0.0 ? sky : mix(uGround, uHorizon, exp(up / uGroundReach));
    gl_FragColor = vec4(color, 1.0);
    #include <colorspace_fragment>
    // Less than one step of a screen's brightness, so that a slow change of colour shows no bands.
    gl_FragColor.rgb += (fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(0.06711056, 0.00583715)))) - 0.5) / 255.0;
  }`;

const GROUND = /* glsl */`
  uniform mat4 uProjection;
  uniform vec3 uForward, uEye, uLine, uAxisX, uAxisY;
  uniform vec4 uSpacing, uStrength, uEyeX, uEyeY;
  uniform float uAway, uRatio;
  uniform bool uFlat;
  varying vec3 vSight, vFrom;

  // The share of a pixel that lines cover: the exact mean of the line pattern over the pixel's width, so no line flickers.
  vec2 before(vec2 at, vec2 wide) { return floor(at) * wide + min(fract(at), wide); }
  vec2 covered(vec2 at, vec2 pixel, float width) {
    vec2 wide = min(pixel * width, 1.0); vec2 middle = at + 0.5 * wide;
    return clamp((before(middle + 0.5 * pixel, wide) - before(middle - 0.5 * pixel, wide)) / pixel, 0.0, 1.0);
  }
  float one(float at, float pixel, float width) { return clamp(0.5 * (width + 1.0) - abs(at) / pixel, 0.0, 1.0); }

  void main() {
    vec3 sight = normalize(vSight);
    float along = -(uEye.z + vFrom.z) / sight.z;
    vec2 place = vFrom.xy + sight.xy * along;
    vec2 pixel = max(vec2(length(vec2(dFdx(place.x), dFdy(place.x))), length(vec2(dFdx(place.y), dFdy(place.y)))), 1e-30);
    float slope = abs(sight.z);
    if (!(uFlat || along > 0.0) || slope < 0.004) discard;
    float far = uFlat ? 1.0 : along / uAway;
    float fade = smoothstep(0.006, 0.10, slope);

    float lines = 0.0;
    for (int level = 0; level < ${LEVELS}; level++) {
      vec2 at = (place + vec2(uEyeX[level], uEyeY[level])) / uSpacing[level]; vec2 step = pixel / uSpacing[level];
      vec2 cover = covered(at, step, mix(0.8, 1.1, smoothstep(0.12, 0.3, uStrength[level])) * uRatio) * clamp(1.0 - step * 1.6 * uRatio, 0.0, 1.0);
      lines = max(lines, max(cover.x, cover.y) * uStrength[level]);
    }
    lines *= fade * exp(-0.34 * far);

    // y is 0 along the x axis, and x along the y axis.
    vec2 axis = vec2(one(place.y + uEye.y, pixel.y, 1.6 * uRatio), one(place.x + uEye.x, pixel.x, 1.6 * uRatio)) * 0.95 * fade * exp(-0.84 * max(0.0, far - 0.5));
    float strong = max(axis.x, axis.y);
    float alpha = strong + lines * (1.0 - strong);
    if (alpha < 0.002) discard;
    vec3 color = ((axis.x >= axis.y ? uAxisX : uAxisY) * strong + uLine * lines * (1.0 - strong)) / alpha;

    float z = dot(vFrom + sight * along, uForward);
    float depth = 0.5 * (uFlat ? uProjection[3][2] - uProjection[2][2] * z : uProjection[3][2] / z - uProjection[2][2]) + 0.5;
    // A hair behind, so that a surface lying in the ground is drawn over its lines.
    gl_FragDepth = clamp(uFlat ? depth + 3e-7 : 1.0 - (1.0 - depth) * 0.9998, 0.0, 1.0);
    gl_FragColor = vec4(color, alpha);
    #include <colorspace_fragment>
  }`;

const screen = () => {
  const geometry = new THREE.BufferGeometry();
  geometry.setAttribute('position', new THREE.BufferAttribute(new Float32Array([-1, -1, 0, 3, -1, 0, -1, 3, 0]), 3));
  return geometry;
};

type Uniforms = Record<string, THREE.IUniform>;
const colorOf = (uniforms: Uniforms, name: string) => uniforms[name]!.value as THREE.Color;

export class GraphSpaceScene {
  readonly root = new THREE.Group();
  private readonly shared: Uniforms = {
    uAhead: { value: new THREE.Vector3() }, uAcross: { value: new THREE.Vector3() }, uAbove: { value: new THREE.Vector3() }, uFlat: { value: false },
  };
  private readonly sky: Uniforms = { ...this.shared, uSkyReach: { value: 1 }, uGroundReach: { value: 1 },
    uZenith: { value: new THREE.Color() }, uHigh: { value: new THREE.Color() }, uHorizon: { value: new THREE.Color() }, uGround: { value: new THREE.Color() } };
  private readonly ground: Uniforms = { ...this.shared, uProjection: { value: new THREE.Matrix4() }, uForward: { value: new THREE.Vector3() },
    uEye: { value: new THREE.Vector3() }, uSpacing: { value: new THREE.Vector4() }, uStrength: { value: new THREE.Vector4() },
    uEyeX: { value: new THREE.Vector4() }, uEyeY: { value: new THREE.Vector4() }, uAway: { value: 1 }, uRatio: { value: 1 },
    uLine: { value: new THREE.Color() }, uAxisX: { value: new THREE.Color() }, uAxisY: { value: new THREE.Color() } };
  private readonly around = new THREE.HemisphereLight();
  private readonly sun = new THREE.DirectionalLight();
  private readonly backdrop: THREE.Mesh;
  private readonly floor: THREE.Mesh;
  private readonly axis: Line2;
  private reach: readonly [number, number] = [0, 0];
  private space: GraphSpaceV1 = 'dark';
  private lines: GroundLines | null = null;

  constructor() {
    this.root.name = 'graph-space';
    this.backdrop = new THREE.Mesh(screen(), new THREE.ShaderMaterial({ name: 'graph-sky', vertexShader: VERTEX, fragmentShader: SKY,
      uniforms: this.sky, depthTest: false, depthWrite: false }));
    // Drawn after the surfaces, which hide it, and before the curves that lie in it. It blends although it is sorted with what is solid.
    this.floor = new THREE.Mesh(screen(), new THREE.ShaderMaterial({ name: 'graph-ground', vertexShader: VERTEX, fragmentShader: GROUND,
      uniforms: this.ground, depthWrite: false, blending: THREE.CustomBlending, blendSrc: THREE.SrcAlphaFactor, blendDst: THREE.OneMinusSrcAlphaFactor }));
    this.axis = new Line2(new LineGeometry(), new LineMaterial({ linewidth: 1.6 }));
    this.backdrop.renderOrder = -1; this.floor.renderOrder = 1;
    for (const object of [this.backdrop, this.floor, this.axis]) object.frustumCulled = false;
    // The sky is above: z is up here, and Three's own default is y.
    this.around.position.set(0, 0, 1); this.sun.position.set(5, -4, 8);
    this.root.add(this.backdrop, this.floor, this.axis, this.around, this.sun);
    this.setSpace('dark', null); this.setLines(null);
  }

  setSpace(space: GraphSpaceV1, colors: GraphSpaceColorsV1 | null) {
    const { around, sunlight } = GRAPH_SPACES[space]; const horizon = GRAPH_HORIZON[colors?.horizonLine ? 'line' : 'plain']; this.space = space;
    this.sky.uSkyReach!.value = horizon.sky; this.sky.uGroundReach!.value = horizon.ground; this.around.intensity = around; this.sun.intensity = sunlight; if (!colors) return;
    colorOf(this.sky, 'uZenith').set(colors.zenith); colorOf(this.sky, 'uHigh').set(colors.high);
    colorOf(this.sky, 'uHorizon').set(colors.horizon); colorOf(this.sky, 'uGround').set(colors.ground);
    colorOf(this.ground, 'uLine').set(colors.line); colorOf(this.ground, 'uAxisX').set(colors.axes[0]); colorOf(this.ground, 'uAxisY').set(colors.axes[1]);
    this.axis.material.color.set(colors.axes[2]);
    this.around.color.set(colors.skyLight); this.around.groundColor.set(colors.groundLight); this.sun.color.set(colors.sun);
  }

  /** The lines of the ground, or none: then the axes go too. */
  setLines(lines: GroundLines | null) { this.lines = lines; this.floor.visible = this.axis.visible = lines !== null; }

  /** How far the z axis goes down and up. */
  setReach(low: number, high: number) {
    if (this.reach[0] === low && this.reach[1] === high) return;
    this.reach = [low, high]; this.axis.geometry.dispose();
    this.axis.geometry = new LineGeometry(); this.axis.geometry.setPositions([0, 0, low, 0, 0, high]);
  }

  /** Follows the camera; `height` is the picture's in CSS pixels. */
  look(state: GraphCameraStateV1, camera: THREE.Camera, aspect: number, height: number, pixelRatio: number) {
    const flat = state.projection === 'orthographic'; const eye = camera.position;
    const [across, above, back] = [new THREE.Vector3(), new THREE.Vector3(), new THREE.Vector3()]; camera.matrixWorld.extractBasis(across, above, back);
    const away = eye.distanceTo(new THREE.Vector3(state.target.x, state.target.y, state.target.z));
    // Half the picture's height: in graph units without perspective, and at distance 1 with it.
    const half = flat ? state.orthographicScale / 2 : Math.tan(state.perspectiveFovDegrees * Math.PI / 360);
    const ahead = back.negate(); this.shared.uFlat!.value = flat;
    (this.shared.uAhead!.value as THREE.Vector3).copy(ahead); (this.ground.uForward!.value as THREE.Vector3).copy(ahead);
    (this.shared.uAcross!.value as THREE.Vector3).copy(across).multiplyScalar(half * aspect); (this.shared.uAbove!.value as THREE.Vector3).copy(above).multiplyScalar(half);
    (this.ground.uProjection!.value as THREE.Matrix4).copy(camera.projectionMatrix); (this.ground.uEye!.value as THREE.Vector3).copy(eye);
    this.ground.uAway!.value = away; this.ground.uRatio!.value = pixelRatio;
    const levels = groundLevels(2 * half * (flat ? 1 : away) / height, GRAPH_SPACES[this.space], this.lines ?? { minor: false, major: false });
    const put = (name: string, value: (level: GroundLevel) => number) => (this.ground[name]!.value as THREE.Vector4).fromArray(levels.map(value));
    put('uSpacing', ({ spacing }) => spacing); put('uStrength', ({ strength }) => strength);
    put('uEyeX', ({ spacing }) => within(eye.x, spacing)); put('uEyeY', ({ spacing }) => within(eye.y, spacing));
  }

  dispose() {
    for (const { geometry, material } of [this.backdrop, this.floor, this.axis]) { geometry.dispose(); (material as THREE.Material).dispose(); }
    this.root.removeFromParent();
  }
}

/** How much wider an edge makes a line or a point on each side, in CSS pixels. */
export const EDGE_PIXELS = 1.25;
export type PointEdge = { readonly color: { value: THREE.Color }; readonly share: { value: number } };

/** Makes points round, with an edge of another colour inside their size: `share` is the part of the width that keeps the point's own colour. */
export function withPointEdge(material: THREE.PointsMaterial): PointEdge {
  const edge = { color: { value: new THREE.Color() }, share: { value: 1 } };
  material.onBeforeCompile = (shader) => {
    Object.assign(shader.uniforms, { uEdge: edge.color, uShare: edge.share });
    shader.fragmentShader = shader.fragmentShader.replace('void main() {', 'uniform vec3 uEdge; uniform float uShare;\nvoid main() {')
      .replace('#include <color_fragment>', `#include <color_fragment>
        float reach = 2.0 * length(gl_PointCoord - 0.5); if (reach > 1.0) discard;
        if (uShare < 1.0) { float soft = fwidth(reach); diffuseColor.rgb = mix(diffuseColor.rgb, uEdge, smoothstep(uShare - 0.5 * soft, uShare + 0.5 * soft, reach)); }`);
  };
  material.customProgramCacheKey = () => 'graph-point';
  return edge;
}
