// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { beforeEach, describe, expect, it, vi } from 'vitest';
import {
  DEFAULT_OOE_EVENT_LIMIT,
  clearOoeEvents,
  listOoeEvents,
  recordOoeEvent,
  resetOoeEventOutboxForTests,
  subscribeToOoeEvents,
} from './event-outbox';
import {
  OOE_EVENT_COMPARTMENT_OPTIONS,
  resolveOoeEventCompartment,
} from './compartment-labels';

describe('OOE event outbox', () => {
  beforeEach(() => {
    resetOoeEventOutboxForTests();
  });

  it('records OOE events in chronological order with monotonic sequence ids', () => {
    recordOoeEvent({
      type: 'ooe.job.started',
      severity: 'info',
      jobId: 'job.one',
      routeLabel: 'equation.solve',
    });
    recordOoeEvent({
      type: 'ooe.result.committed',
      severity: 'info',
      jobId: 'job.one',
      routeLabel: 'equation.solve',
    });

    expect(listOoeEvents()).toMatchObject([
      {
        eventId: 'ooe.event.1',
        sequence: 1,
        type: 'ooe.job.started',
        version: 1,
        source: 'ooe',
        jobId: 'job.one',
      },
      {
        eventId: 'ooe.event.2',
        sequence: 2,
        type: 'ooe.result.committed',
        version: 1,
        source: 'ooe',
        jobId: 'job.one',
      },
    ]);
  });

  it('preserves optional compartment metadata on event snapshots', () => {
    recordOoeEvent({
      type: 'ooe.job.started',
      severity: 'info',
      jobId: 'job.equation.solve.1',
      routeLabel: 'equation.solve',
      compartmentId: 'equation',
      compartmentLabel: 'Equation',
    });

    expect(listOoeEvents()[0]).toMatchObject({
      compartmentId: 'equation',
      compartmentLabel: 'Equation',
    });
  });

  it('preserves optional workspace instance metadata on event snapshots', () => {
    recordOoeEvent({
      type: 'ooe.job.started',
      severity: 'info',
      jobId: 'job.equation.solve.1',
      workspaceInstanceId: 'workspace.equation.1',
      workspaceInstanceLabel: 'Equation A',
    });

    expect(listOoeEvents()[0]).toMatchObject({
      workspaceInstanceId: 'workspace.equation.1',
      workspaceInstanceLabel: 'Equation A',
    });
  });

  it('resolves OOE lifecycle facts to known compartment labels without guessing unknowns', () => {
    expect(OOE_EVENT_COMPARTMENT_OPTIONS.map((option) => option.compartmentId)).toEqual([
      'graphing',
      'equation',
      'calculus',
      'navigation-input-kernel',
    ]);
    expect(resolveOoeEventCompartment({ capabilityId: 'equation.solve' })).toEqual({
      compartmentId: 'equation',
      compartmentLabel: 'Equation',
    });
    expect(resolveOoeEventCompartment({ capabilityId: 'calculus.new-integration' })).toEqual({
      compartmentId: 'calculus',
      compartmentLabel: 'Calculus',
    });
    expect(resolveOoeEventCompartment({ capabilityId: 'graph.sample' })).toEqual({
      compartmentId: 'graphing',
      compartmentLabel: 'Graphing',
    });
    expect(resolveOoeEventCompartment({ capabilityId: 'graph.analyze' })).toEqual({
      compartmentId: 'graphing',
      compartmentLabel: 'Graphing',
    });
    expect(resolveOoeEventCompartment({ capabilityId: 'editor.variableHints' })).toEqual({
      compartmentId: 'navigation-input-kernel',
      compartmentLabel: 'Navigation/Input',
    });
    // The compartments of the workspaces G1 STRIP1 removed are gone; their capabilities are no longer labelled.
    for (const capabilityId of [
      'expression.evaluate',
      'calculate.workbench',
      'trigonometry.evaluate',
      'statistics.evaluate',
      'geometry.evaluate',
      'linearAlgebra.matrix',
      'table.build',
    ]) {
      expect(resolveOoeEventCompartment({ capabilityId })).toBeUndefined();
    }
    expect(resolveOoeEventCompartment({ capabilityId: 'test.route' })).toBeUndefined();
  });

  it('keeps a bounded buffer by evicting oldest events', () => {
    recordOoeEvent({ type: 'ooe.job.started', severity: 'info', jobId: 'job.first' });
    for (let index = 1; index <= DEFAULT_OOE_EVENT_LIMIT; index += 1) {
      recordOoeEvent({ type: 'ooe.host.selected', severity: 'debug', jobId: `job.${index}` });
    }

    const events = listOoeEvents();
    expect(events).toHaveLength(DEFAULT_OOE_EVENT_LIMIT);
    expect(events[0]).toMatchObject({ jobId: 'job.1' });
    expect(events.at(-1)).toMatchObject({ jobId: `job.${DEFAULT_OOE_EVENT_LIMIT}` });
  });

  it('notifies subscribers and supports unsubscribe', () => {
    const listener = vi.fn();
    const unsubscribe = subscribeToOoeEvents(listener);

    recordOoeEvent({ type: 'ooe.job.started', severity: 'info', jobId: 'job.one' });
    unsubscribe();
    recordOoeEvent({ type: 'ooe.job.completed', severity: 'info', jobId: 'job.one' });

    expect(listener).toHaveBeenCalledTimes(1);
    expect(listener).toHaveBeenCalledWith(expect.objectContaining({
      type: 'ooe.job.started',
      sequence: 1,
    }));
  });

  it('returns cloned event snapshots from list, record, and subscribers', () => {
    const listener = vi.fn((event) => {
      event.payload = { mutated: true };
    });
    subscribeToOoeEvents(listener);

    const recorded = recordOoeEvent({
      type: 'ooe.host.selected',
      severity: 'debug',
      payload: { status: 'ready' },
    });
    recorded.payload = { mutated: true };
    const listed = listOoeEvents();
    listed[0].payload = { mutated: true };

    expect(listOoeEvents()[0]).toMatchObject({
      payload: { status: 'ready' },
    });
  });

  it('clears events and resets sequence by default', () => {
    recordOoeEvent({ type: 'ooe.job.started', severity: 'info' });
    clearOoeEvents();

    expect(listOoeEvents()).toEqual([]);
    expect(recordOoeEvent({ type: 'ooe.job.started', severity: 'info' })).toMatchObject({
      sequence: 1,
    });
  });

  it('rejects shallow non-serializable payload fields', () => {
    expect(() => {
      recordOoeEvent({
        type: 'ooe.job.failed',
        severity: 'error',
        payload: { callback: () => undefined },
      });
    }).toThrow(/not serializable/u);
  });
});
