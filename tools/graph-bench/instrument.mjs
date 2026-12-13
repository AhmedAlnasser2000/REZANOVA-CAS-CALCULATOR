// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// Browser-side instrumentation injected before any page script runs. It is
// renderer-agnostic so the same metrics stay meaningful before and after the
// GPU moves: SVG geometry rewrites, new complex tiles (`data-tile-bounds`),
// 2D-canvas image draws, WebGL draws, WebGL
// shader compiles, rAF frame intervals, and long tasks.
// Serialized with Function.prototype.toString; keep it free of module scope.

export function installGraphBenchInstrumentation() {
  const state = {
    svgGeometryWrites: [],
    complexTileUpdates: [],
    canvasImageDraws: [],
    webglDraws: [],
    shaderCompiles: 0,
    longTasks: [],
    frames: null,
    sliderInputs: [],
    sliderValues: [],
    probe: false,
    probeSamples: [],
    countStrokes: false,
    canvasStrokes: [],
    samplingJobs: [],
  };
  window.__graphBench = state;

  // Our grapher's sampling worker: how long a job takes from the page's request to its result, and how much
  // of that the worker spent computing (from its own 'started' message). Other tools have no such worker.
  const NativeWorker = window.Worker;
  if (typeof NativeWorker === 'function') {
    window.Worker = class extends NativeWorker {
      constructor(...args) {
        super(...args);
        if (!String(args[0]).includes('graph-sampling')) return;
        const open = new Map();
        const post = this.postMessage.bind(this);
        this.postMessage = (message, ...rest) => {
          if (message?.kind === 'run') open.set(message.requestId, { posted: performance.now(), started: null, quality: message.request?.quality ?? null });
          return post(message, ...rest);
        };
        this.addEventListener('message', (event) => {
          const job = open.get(event.data?.requestId);
          if (!job) return;
          const now = performance.now();
          if (event.data.kind === 'started') { job.started = now; return; }
          open.delete(event.data.requestId);
          if (event.data.kind !== 'completed') return;
          state.samplingJobs.push({ time: now, quality: job.quality, status: event.data.result?.status ?? null,
            roundTripMs: now - job.posted, computeMs: job.started === null ? null : now - job.started });
        });
      }
    };
  }

  const originalDrawImage = CanvasRenderingContext2D.prototype.drawImage;
  CanvasRenderingContext2D.prototype.drawImage = function drawImage(...args) {
    if (this.canvas.isConnected) state.canvasImageDraws.push(performance.now());
    return originalDrawImage.apply(this, args);
  };
  // Curves stroked on a large 2D canvas (GeoGebra's drawing surface); counted only when a runner asks for it.
  const originalStroke = CanvasRenderingContext2D.prototype.stroke;
  CanvasRenderingContext2D.prototype.stroke = function stroke(...args) {
    if (state.countStrokes && this.canvas.isConnected && this.canvas.width >= 400) state.canvasStrokes.push(performance.now());
    return originalStroke.apply(this, args);
  };
  for (const Context of [globalThis.WebGLRenderingContext, globalThis.WebGL2RenderingContext]) {
    if (!Context) continue;
    for (const method of ['drawArrays', 'drawElements', 'drawArraysInstanced', 'drawElementsInstanced']) {
      const original = Context.prototype[method];
      if (!original) continue;
      Context.prototype[method] = function patchedDraw(...args) {
        state.webglDraws.push(performance.now());
        return original.apply(this, args);
      };
    }
    const originalCompile = Context.prototype.compileShader;
    Context.prototype.compileShader = function compileShader(...args) {
      state.shaderCompiles += 1;
      return originalCompile.apply(this, args);
    };
  }
  const observeGeometry = () => {
    new MutationObserver((records) => {
      const now = performance.now();
      for (const record of records) {
        // Only sampled Graph geometry counts; grid/tick redraws happen every
        // gesture frame and are not a resampled result.
        if (record.attributeName === 'data-tile-bounds') {
          state.complexTileUpdates.push(now);
          continue;
        }
        const target = record.target instanceof Element ? record.target : record.target.parentElement;
        if (!target?.closest('.graph-svg-sampled-geometry, .graph-svg-gesture-paths')) continue;
        if (record.attributeName === 'd' || record.type === 'childList') {
          state.svgGeometryWrites.push(now);
          if (state.probe) {
            // The first drawn curve's first point: for the line y = a its row shows which value was drawn.
            // A live picture (a moving view or slider) is drawn over the saved one, so it is read first.
            const path = document.querySelector('.graph-svg-gesture-paths path[d]')
              ?? document.querySelector('.graph-svg-sampled-geometry .graph-svg-paths path[d]');
            const start = /^M\s*(-?[\d.]+)[ ,]\s*(-?[\d.]+)/.exec(path?.getAttribute('d') ?? '');
            state.probeSamples.push({ time: now, y: start ? Number(start[2]) : null });
          }
          break;
        }
      }
    }).observe(document.documentElement, { subtree: true, childList: true, attributes: true, attributeFilter: ['d', 'data-tile-bounds'] });
  };
  if (document.documentElement) observeGeometry();
  else document.addEventListener('DOMContentLoaded', observeGeometry, { once: true });
  try {
    new PerformanceObserver((list) => {
      for (const entry of list.getEntries()) state.longTasks.push({ time: entry.startTime, duration: entry.duration });
    }).observe({ entryTypes: ['longtask'] });
  } catch { /* longtask unsupported (WebKit) */ }

  // Slider marks (GRAPH-E0): when the user's hand moved the slider, and when the page showed a new value.
  document.addEventListener('input', (event) => {
    const input = event.target;
    if (input instanceof HTMLInputElement && input.type === 'range') state.sliderInputs.push({ time: event.timeStamp, value: input.valueAsNumber });
  }, true);
  window.__graphBenchWatchSlider = (symbol, probe) => {
    const output = document.querySelector(`output[aria-label="${symbol} value"]`);
    if (!output) return false;
    state.probe = probe === true;
    const read = () => state.sliderValues.push({ time: performance.now(), value: Number(output.textContent) });
    read();
    new MutationObserver(read).observe(output, { childList: true, characterData: true, subtree: true });
    return true;
  };
  window.__graphBenchSliderData = (mark) => ({
    svgGeometryWrites: state.svgGeometryWrites.slice(mark.svgGeometryWrites),
    complexTileUpdates: state.complexTileUpdates.slice(mark.complexTileUpdates),
    canvasImageDraws: state.canvasImageDraws.slice(mark.canvasImageDraws),
    webglDraws: state.webglDraws.slice(mark.webglDraws),
    canvasStrokes: state.canvasStrokes.filter((time) => time >= mark.time),
    sliderInputs: state.sliderInputs.filter((entry) => entry.time >= mark.time),
    sliderValues: state.sliderValues.filter((entry) => entry.time >= mark.time),
    probeSamples: state.probeSamples.filter((entry) => entry.time >= mark.time),
    samplingJobs: state.samplingJobs.filter((entry) => entry.time >= mark.time),
  });

  window.__graphBenchStartFrames = () => {
    const record = { active: true, frames: [] };
    state.frames = record;
    const tick = (time) => {
      if (!record.active) return;
      record.frames.push(time);
      requestAnimationFrame(tick);
    };
    requestAnimationFrame(tick);
  };
  window.__graphBenchStopFrames = () => {
    if (state.frames) state.frames.active = false;
    return state.frames?.frames ?? [];
  };
  window.__graphBenchMark = () => ({
    time: performance.now(),
    svgGeometryWrites: state.svgGeometryWrites.length,
    complexTileUpdates: state.complexTileUpdates.length,
    canvasImageDraws: state.canvasImageDraws.length,
    webglDraws: state.webglDraws.length,
    shaderCompiles: state.shaderCompiles,
    longTasks: state.longTasks.length,
  });
  window.__graphBenchSince = (mark, inputEnd) => {
    const channel = (values, from) => {
      const times = values.slice(from);
      return {
        count: times.length,
        duringInput: times.filter((time) => time <= inputEnd).length,
        firstMs: times.length ? Number((times[0] - mark.time).toFixed(1)) : null,
        lastAfterInputMs: times.length ? Number((times.at(-1) - inputEnd).toFixed(1)) : null,
      };
    };
    const longTasks = state.longTasks.slice(mark.longTasks);
    return {
      svgGeometry: channel(state.svgGeometryWrites, mark.svgGeometryWrites),
      complexTiles: channel(state.complexTileUpdates, mark.complexTileUpdates),
      canvasImage: channel(state.canvasImageDraws, mark.canvasImageDraws),
      webgl: channel(state.webglDraws, mark.webglDraws),
      shaderCompiles: state.shaderCompiles - mark.shaderCompiles,
      longTaskCount: longTasks.length,
      longestTaskMs: Math.round(Math.max(0, ...longTasks.map((task) => task.duration))),
    };
  };
}
