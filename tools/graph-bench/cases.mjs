// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// Fixed Graph benchmark cases shared by the Calcwiz and Equation.io runners.
// `calcwiz` is MathLive LaTeX entered into the last expression row;
// `equationIo` is Equation.io row syntax (complex functions use `w`).
// Correctness (false or missing geometry) is judged from the saved
// screenshots against a CPU reference, never from these timings.

export const GRAPH_BENCH_CASES = [
  {
    id: 'polynomial',
    gesture: 'zoom',
    pane: 'real',
    calcwiz: 'y=x^3-2x',
    equationIo: 'y = x^3 - 2x',
  },
  {
    id: 'rational',
    gesture: 'zoom',
    pane: 'real',
    calcwiz: 'y=\\frac{1}{x-1}+\\frac{x}{x^2+1}',
    equationIo: 'y = 1/(x-1) + x/(x^2+1)',
  },
  {
    id: 'log-root',
    gesture: 'zoom',
    pane: 'real',
    calcwiz: 'y=\\ln(x)+\\sqrt{4-x^2}',
    equationIo: 'y = ln(x) + sqrt(4 - x^2)',
  },
  {
    id: 'implicit-circle',
    gesture: 'zoom',
    pane: 'real',
    calcwiz: 'x^2+y^2=9',
    equationIo: 'x^2 + y^2 = 9',
  },
  {
    id: 'implicit-hard-power',
    gesture: 'zoom',
    pane: 'real',
    calcwiz: 'y^{\\sin(x)+x}=y',
    equationIo: 'y^(sin(x)+x) = y',
  },
  {
    id: 'implicit-hard-mixed-power',
    gesture: 'zoom',
    pane: 'real',
    calcwiz: 'xy^{\\sin(x)-\\cos(x)}=y^{3x}',
    equationIo: 'x y^(sin(x)-cos(x)) = y^(3x)',
  },
  {
    id: 'implicit-hard-nested-log',
    gesture: 'zoom',
    pane: 'real',
    calcwiz: '\\sin(\\ln(\\cos(y)+x))=0',
    equationIo: 'sin(ln(cos(y)+x)) = 0',
  },
  {
    id: 'inequality',
    gesture: 'zoom',
    pane: 'real',
    calcwiz: 'y<\\cos(x)+\\frac{x}{3}',
    equationIo: 'y < cos(x) + x/3',
  },
  {
    id: 'complex-quadratic',
    gesture: 'zoom',
    pane: 'complex',
    calcwiz: 'f(z)=z^2+1',
    equationIo: 'domain(w^2+1)',
  },
  {
    id: 'complex-log-pole',
    gesture: 'zoom',
    pane: 'complex',
    calcwiz: 'f(z)=\\log(z)+\\frac{1}{z}',
    equationIo: 'domain(ln(w)+1/w)',
  },
  {
    id: 'surface-paraboloid',
    gesture: 'orbit',
    pane: 'real-3d',
    calcwiz: 'z=x^2+y^2',
    equationIo: 'z = x^2 + y^2',
  },
];

// Slider scenarios (GRAPH-E0). Each has a slider `a` from -3 to 3, starting at
// 1, that is dragged across its range and then played.
// - `calcwizRows` are entered in order, the slider row first, as the examples
//   gallery does (Calcwiz's slider moves in steps of 0.1).
// - `equationIoRows` are Equation.io rows. It has no play button: motion comes
//   from its time variable `t`, so `equationIoPlay` replaces the slider row
//   for the play case. Its parametric curves use `u` in (0, 1). The polar
//   curve is written as an equation in x and y: the form through definitions
//   of r and theta, `(r, theta) = (2cos(2pi a u), 2pi u)`, drew a curve that
//   did not change with `a` when tried on 2026-12-07 (60 draws a second, one
//   unchanging picture).
// - `geogebraRows` are GeoGebra commands, entered after `a = Slider(-3, 3, 0.1)`
//   (the same range and step as Calcwiz). GeoGebra's Graphing app has no
//   domain colouring, so the complex scenario has none.
// - `graphest` is the scenario as a Graphest relation with a = 1. Graphest has
//   no sliders, so it is measured for the time to a finished picture of the
//   still graph, against the `static-…` cases of Calcwiz. It plots relations
//   and has no domain colouring. Its natural logarithm is written `log`.
// - `probe: 'level'` marks the one scenario whose picture shows the slider's
//   value (the line y = a), so the delay from a value to its picture can be
//   measured where the page exposes the drawn geometry.
// - `select` clicks the curve at that point first (Calcwiz), so its proved
//   points show while the slider moves.
const EQUATION_IO_SLIDER = 'a = clamp(1, -3, 3)';
const EQUATION_IO_PLAY = 'a = 3sin(t)';
export const GRAPH_BENCH_SLIDER_SCENARIOS = [
  { id: 'level', pane: 'real', probe: 'level', calcwizRows: ['a=1', 'y=a'], equationIoRows: ['y = a'], geogebraRows: ['f(x) = a'], graphest: 'y = 1' },
  { id: 'sine', pane: 'real', calcwizRows: ['a=1', 'y=\\sin(ax)'], equationIoRows: ['y = sin(a x)'], geogebraRows: ['f(x) = sin(a x)'],
    graphest: 'y = sin(x)' },
  { id: 'family', pane: 'real', calcwizRows: ['a=1', 'b=0', 'y=ax^2+b'], equationIoRows: ['b = 0', 'y = a x^2 + b'],
    geogebraRows: ['b = 0', 'f(x) = a x^2 + b'], graphest: 'y = x^2' },
  { id: 'roots', pane: 'real', select: [0, -1], calcwizRows: ['a=1', 'y=x^2-a'], equationIoRows: ['y = x^2 - a'],
    geogebraRows: ['f(x) = x^2 - a'], graphest: 'y = x^2 - 1' },
  { id: 'piecewise', pane: 'real', calcwizRows: ['a=1', 'y=\\begin{cases}x^2&x<a\\\\3-x&x\\ge a\\end{cases}'],
    equationIoRows: ['y = {x < a: x^2, x >= a: 3 - x}'], geogebraRows: ['f(x) = If(x < a, x^2, 3 - x)'],
    graphest: 'y = if(x < 1, x^2, 3 - x)' },
  { id: 'parametric', pane: 'real', calcwizRows: ['a=1', '(\\sin(at),\\cos(2t))'], equationIoRows: ['(sin(2pi a u), cos(4pi u))'],
    geogebraRows: ['Curve(sin(a t), cos(2 t), t, 0, 2 pi)'], graphest: 'x = sin(t) ∧ y = cos(2t) ∧ 0 ≤ t < 2π' },
  { id: 'polar', pane: 'real', calcwizRows: ['a=1', 'r=2\\cos(a\\theta)'],
    equationIoRows: ['sqrt(x^2+y^2) = 2cos(a atan2(y,x))'], geogebraRows: ['Curve(2 cos(a t) cos(t), 2 cos(a t) sin(t), t, 0, 2 pi)'],
    graphest: 'r = 2cos(θ)' },
  { id: 'circle', pane: 'real', calcwizRows: ['a=1', 'x^2+y^2=a^2+1'], equationIoRows: ['x^2 + y^2 = a^2 + 1'],
    geogebraRows: ['x^2 + y^2 = a^2 + 1'], graphest: 'x^2 + y^2 = 2' },
  { id: 'implicit-nested-log', pane: 'real', calcwizRows: ['a=1', '\\sin(\\ln(\\cos(y)+x))=\\frac{a}{4}'],
    equationIoRows: ['sin(ln(cos(y)+x)) = a/4'], geogebraRows: ['sin(ln(cos(y) + x)) = a / 4'],
    graphest: 'sin(log(cos(y) + x)) = 1/4' },
  { id: 'inequality', pane: 'real', calcwizRows: ['a=1', 'y<\\sin(ax)'], equationIoRows: ['y < sin(a x)'],
    geogebraRows: ['y < sin(a x)'], graphest: 'y < sin(x)' },
  { id: 'complex', pane: 'complex', calcwizRows: ['a=1', 'f(z)=\\frac{z^3}{z^2+a}'], equationIoRows: ['domain(w^3/(w^2+a))'],
    geogebraRows: null, graphest: null },
].map((scenario) => ({
  ...scenario,
  equationIoRows: [EQUATION_IO_SLIDER, ...scenario.equationIoRows],
  equationIoPlay: [EQUATION_IO_PLAY, ...scenario.equationIoRows],
}));

export const GRAPH_BENCH_SLIDER_CASES = GRAPH_BENCH_SLIDER_SCENARIOS.flatMap((scenario) => (
  ['slider-drag', 'slider-play'].map((gesture) => ({
    ...scenario, id: `slider-${scenario.id}-${gesture === 'slider-drag' ? 'drag' : 'play'}`, scenario: scenario.id, gesture, slider: 'a',
  }))));

// The same scenarios as still graphs (a = 1): the time from entering the graph to its finished picture.
export const GRAPH_BENCH_STATIC_CASES = GRAPH_BENCH_SLIDER_SCENARIOS.map((scenario) => ({
  ...scenario, id: `static-${scenario.id}`, scenario: scenario.id, gesture: 'static', slider: 'a',
}));

// The same scenarios with the view in motion (a = 1): a steady three-second pan by drag, and a steady
// three-second wheel zoom, in for the first half and out for the second.
export const GRAPH_BENCH_VIEW_CASES = GRAPH_BENCH_SLIDER_SCENARIOS.flatMap((scenario) => (
  ['view-pan', 'view-zoom'].map((gesture) => ({
    ...scenario, id: `view-${scenario.id}-${gesture === 'view-pan' ? 'pan' : 'zoom'}`, scenario: scenario.id, gesture, slider: 'a',
  }))));

const SUITES = {
  gestures: GRAPH_BENCH_CASES,
  sliders: GRAPH_BENCH_SLIDER_CASES,
  static: GRAPH_BENCH_STATIC_CASES,
  view: GRAPH_BENCH_VIEW_CASES,
  all: [...GRAPH_BENCH_CASES, ...GRAPH_BENCH_SLIDER_CASES, ...GRAPH_BENCH_STATIC_CASES, ...GRAPH_BENCH_VIEW_CASES],
};

/** The cases of a suite (`gestures` when none is named), or the named cases from any suite. */
export function selectGraphBenchCases(ids, suite = 'gestures') {
  if (!(suite in SUITES)) throw new Error(`Unknown graph bench suite ${suite}`);
  if (!ids || ids.length === 0) return SUITES[suite];
  const unknown = ids.filter((id) => !SUITES.all.some((entry) => entry.id === id));
  if (unknown.length > 0) throw new Error(`Unknown graph bench case(s): ${unknown.join(', ')}`);
  return SUITES.all.filter((entry) => ids.includes(entry.id));
}
