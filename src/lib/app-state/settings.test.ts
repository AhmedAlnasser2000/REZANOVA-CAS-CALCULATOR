// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import { appBootstrapSchema, settingsSchema } from './schemas';
import { DEFAULT_SETTINGS } from '../../types/calculator';
import { DEFAULT_LANGUAGE_CODE } from '../language';

describe('settings schema', () => {
  it('applies defaults for new SX1 fields when parsing an older payload', () => {
    const parsed = settingsSchema.parse({
      angleUnit: 'deg',
      outputStyle: 'both',
      historyEnabled: true,
      autoSwitchToEquation: false,
    });

    expect(parsed).toEqual(DEFAULT_SETTINGS);
  });

  it('keeps the sound parts of damaged 3D controls and drops the rest (GRAPH-TRUTH1 T2)', () => {
    const read = (graph3dControls: unknown) => settingsSchema.parse({ outputStyle: 'both', historyEnabled: true, graph3dControls }).graph3dControls;
    const sound = { set: 'blender', feel: { glide: true }, inputs: { suggested: { turn: ['drag:0', 'Alt+drag:2'] } } };
    expect(read(sound)).toEqual(sound);
    expect(read({ ...sound, set: 'gone', feel: { glide: 'yes', turnSpeed: 900, zoomSpeed: 2 }, inputs: { suggested: { turn: ['drag:9', 'Alt+drag:2'], fly: ['key:KeyF'] }, old: {} } }))
      .toEqual({ set: 'suggested', feel: { zoomSpeed: 2 }, inputs: { suggested: { turn: ['Alt+drag:2'] } } });
    for (const broken of [null, 7, 'x', []]) expect(read(broken)).toEqual(DEFAULT_SETTINGS.graph3dControls);
  });

  it('keeps the choice for each graph axis and reads anything damaged as plain (GRAPH-TRUTH1 T3)', () => {
    const read = (graphAxes: unknown) => settingsSchema.parse({ outputStyle: 'both', historyEnabled: true, graphAxes }).graphAxes;
    expect(read({ x: 'pi', y: 'plain' })).toEqual({ x: 'pi', y: 'plain' }); expect(read({ y: 'pi', z: 'pi' })).toEqual({ x: 'plain', y: 'pi' });
    for (const broken of [undefined, null, 7, 'pi', [], { x: 'degrees' }]) expect(read(broken)).toEqual(DEFAULT_SETTINGS.graphAxes);
  });

  it('remembers the space of a 3D graph and reads anything damaged as Studio (APP-FRAME1 F3b)', () => {
    const read = (graphSpace: unknown) => settingsSchema.parse({ outputStyle: 'both', historyEnabled: true, graphSpace }).graphSpace;
    for (const space of ['studio', 'day', 'evening', 'dark']) expect(read(space)).toBe(space);
    for (const broken of [undefined, null, 7, 'night', {}]) expect(read(broken)).toBe('studio');
  });

  it('draws no line at the horizon unless it was asked for (GRAPH3D-FIX1)', () => {
    const read = (more: object) => settingsSchema.parse({ outputStyle: 'both', historyEnabled: true, ...more }).graphHorizonLine;
    expect(read({})).toBe(false); expect(read({ graphHorizonLine: true })).toBe(true);
  });

  it('preserves an explicit full SX1 payload', () => {
    const parsed = settingsSchema.parse({
      languageCode: 'en',
      angleUnit: 'rad',
      outputStyle: 'exact',
      equationAnswerMode: 'isolate',
      equationDomainIntent: 'complex',
      complexExactForm: 'polar',
      mathNotationDisplay: 'latex',
      historyInspectorNotationMode: 'plainText',
      historyPageNotationMode: 'rendered',
      historyEnabled: false,
      autoSwitchToEquation: true,
      uiScale: 130,
      mathScale: 115,
      resultScale: 145,
      highContrast: true,
      symbolicDisplayMode: 'powers',
      flattenNestedRootsWhenSafe: false,
      approxDigits: 12,
      numericNotationMode: 'scientific',
      scientificNotationStyle: 'e',
      detailedFactsEnabled: true,
    });

    expect(parsed.languageCode).toBe(DEFAULT_LANGUAGE_CODE);
    expect(parsed.uiScale).toBe(125); // a save from before the native scale: 130 → the nearest step
    expect(parsed.mathScale).toBe(115);
    expect(parsed.resultScale).toBe(145);
    expect(parsed.highContrast).toBe(true);
    for (const removed of ['angleUnit', 'equationAnswerMode', 'equationDomainIntent', 'complexExactForm', 'autoSwitchToEquation', 'historyInspectorNotationMode']) {
      expect(parsed).not.toHaveProperty(removed);
    }
    expect(parsed.mathNotationDisplay).toBe('latex');
    expect(parsed.historyPageNotationMode).toBe('rendered');
    expect(parsed.symbolicDisplayMode).toBe('powers');
    expect(parsed.flattenNestedRootsWhenSafe).toBe(false);
    expect(parsed.approxDigits).toBe(12);
    expect(parsed.numericNotationMode).toBe('scientific');
    expect(parsed.scientificNotationStyle).toBe('e');
    expect(parsed.detailedFactsEnabled).toBe(true);
  });

  it('falls back to English for invalid persisted language codes', () => {
    const parsed = settingsSchema.parse({
      languageCode: 'ar',
      angleUnit: 'deg',
      outputStyle: 'both',
      historyEnabled: true,
      autoSwitchToEquation: false,
    });

    expect(parsed.languageCode).toBe(DEFAULT_LANGUAGE_CODE);
  });

  it('drops the old Equation answer mode G1 STRIP1 removed from older saves', () => {
    const parsed = settingsSchema.parse({
      angleUnit: 'deg',
      outputStyle: 'both',
      historyEnabled: true,
      autoSwitchToEquation: false,
      equationAnswerMode: 'approximate',
    });

    expect(parsed).not.toHaveProperty('equationAnswerMode');
  });

  it('defaults calculator memory settings and clamps interval to at least 20 seconds', () => {
    const parsed = settingsSchema.parse({
      angleUnit: 'deg',
      outputStyle: 'both',
      historyEnabled: true,
      autoSwitchToEquation: false,
      calculatorMemoryAutosaveIntervalSeconds: 5,
    });

    expect(parsed.calculatorMemoryEnabled).toBe(true);
    expect(parsed.calculatorMemoryAutosaveMode).toBe('settled');
    expect(parsed.calculatorMemoryAutosaveIntervalSeconds).toBe(20);
  });

  it('defaults and validates Notebook preferences', () => {
    const defaulted = settingsSchema.parse({
      angleUnit: 'deg',
      outputStyle: 'both',
      historyEnabled: true,
      autoSwitchToEquation: false,
      notebook: {
        authoring: {
          defaultObjectPlacement: 'floating',
          defaultObjectWidthPt: 5_000,
          gridStepPt: 18,
          textDistancePt: -10,
        },
        savingHistory: {
          autosaveSeconds: 1.5,
          periodicVersionMinutes: 15,
          retainedVersions: 100,
          retentionDays: 90,
        },
      },
    });

    expect(defaulted.notebook.authoring.defaultObjectPlacement).toBe('floating');
    expect(defaulted.notebook.authoring.defaultObjectWidthPt).toBe(720);
    expect(defaulted.notebook.authoring.gridStepPt).toBe(18);
    expect(defaulted.notebook.authoring.textDistancePt).toBe(0);
    expect(defaulted.notebook.images.defaultAlignment).toBe('center');
    expect(defaulted.notebook.savingHistory.autosaveSeconds).toBe(1.5);
    expect(defaulted.notebook.savingHistory.periodicVersionMinutes).toBe(15);
    expect(defaulted.notebook.savingHistory.retainedVersions).toBe(100);
    expect(defaulted.notebook.savingHistory.retentionDays).toBe(90);

    expect(() => settingsSchema.parse({
      angleUnit: 'deg',
      outputStyle: 'both',
      historyEnabled: true,
      notebook: {
        savingHistory: {
          autosaveSeconds: 2,
        },
      },
    })).toThrow();
  });

  it('clamps approximate digits into the supported range', () => {
    const parsed = settingsSchema.parse({
      angleUnit: 'deg',
      outputStyle: 'both',
      historyEnabled: true,
      autoSwitchToEquation: false,
      approxDigits: 24,
    });

    expect(parsed.approxDigits).toBe(20);
  });

  it('reads an older desktop boot payload without its retired mode, mode tree and variables', () => {
    // OLD-CODE-REMOVAL (2026-12-04): an older desktop build's payload may name old Calculus; the fields are dropped.
    const parsed = appBootstrapSchema.parse({
      currentMode: 'calculus',
      settings: DEFAULT_SETTINGS,
      modeTree: [{ id: 'calculus', label: 'Calculus' }],
      historyCount: 0,
      variableMemory: [{ name: 'a', valueLatex: '5', numericValue: 5 }],
      version: 'legacy',
    });

    expect(parsed).toEqual({ settings: DEFAULT_SETTINGS, historyCount: 0, version: 'legacy' });
  });
});
