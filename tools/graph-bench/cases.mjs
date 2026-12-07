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

// Slider scenarios (GRAPH-E0). Each has a slider `a` (in Calcwiz: from -3 to 3
// in steps of 0.1, starting at 1) that is dragged across its range and then
// played. `calcwizRows` are entered in order, the slider row first, as the
// examples gallery does. `probe: 'level'` marks the one scenario whose picture
// shows the slider's value (the line y = a), so the delay from a value to its
// picture can be measured. `select` clicks the curve at that point first, so
// its proved points show while the slider moves.
export const GRAPH_BENCH_SLIDER_SCENARIOS = [
  { id: 'level', pane: 'real', probe: 'level', calcwizRows: ['a=1', 'y=a'] },
  { id: 'sine', pane: 'real', calcwizRows: ['a=1', 'y=\\sin(ax)'] },
  { id: 'family', pane: 'real', calcwizRows: ['a=1', 'b=0', 'y=ax^2+b'] },
  { id: 'roots', pane: 'real', select: [0, -1], calcwizRows: ['a=1', 'y=x^2-a'] },
  { id: 'piecewise', pane: 'real', calcwizRows: ['a=1', 'y=\\begin{cases}x^2&x<a\\\\3-x&x\\ge a\\end{cases}'] },
  { id: 'parametric', pane: 'real', calcwizRows: ['a=1', '(\\sin(at),\\cos(2t))'] },
  { id: 'polar', pane: 'real', calcwizRows: ['a=1', 'r=2\\cos(a\\theta)'] },
  { id: 'circle', pane: 'real', calcwizRows: ['a=1', 'x^2+y^2=a^2+1'] },
  { id: 'implicit-nested-log', pane: 'real', calcwizRows: ['a=1', '\\sin(\\ln(\\cos(y)+x))=\\frac{a}{4}'] },
  { id: 'inequality', pane: 'real', calcwizRows: ['a=1', 'y<\\sin(ax)'] },
  { id: 'complex', pane: 'complex', calcwizRows: ['a=1', 'f(z)=\\frac{z^3}{z^2+a}'] },
];

export const GRAPH_BENCH_SLIDER_CASES = GRAPH_BENCH_SLIDER_SCENARIOS.flatMap((scenario) => (
  ['slider-drag', 'slider-play'].map((gesture) => ({
    ...scenario, id: `slider-${scenario.id}-${gesture === 'slider-drag' ? 'drag' : 'play'}`, scenario: scenario.id, gesture, slider: 'a',
  }))));

const SUITES = {
  gestures: GRAPH_BENCH_CASES,
  sliders: GRAPH_BENCH_SLIDER_CASES,
  all: [...GRAPH_BENCH_CASES, ...GRAPH_BENCH_SLIDER_CASES],
};

/** The cases of a suite (`gestures` when none is named), or the named cases from any suite. */
export function selectGraphBenchCases(ids, suite = 'gestures') {
  if (!(suite in SUITES)) throw new Error(`Unknown graph bench suite ${suite}`);
  if (!ids || ids.length === 0) return SUITES[suite];
  const unknown = ids.filter((id) => !SUITES.all.some((entry) => entry.id === id));
  if (unknown.length > 0) throw new Error(`Unknown graph bench case(s): ${unknown.join(', ')}`);
  return SUITES.all.filter((entry) => ids.includes(entry.id));
}
