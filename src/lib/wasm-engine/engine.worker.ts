// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/// <reference lib="webworker" />
/**
 * The engine loader's worker (W0C-1 PORT1; spec §7): one engine instance per worker, which the pool discards after one
 * run. A preview the module hands over during the call is posted at once, before the call's answer (PORT2b).
 */
import { EngineHost } from './host';
import type { WorkerReply, WorkerRequest } from './pool';

let host: EngineHost | undefined;
self.onmessage = (event: MessageEvent<WorkerRequest>) => {
  const post = (reply: WorkerReply) => self.postMessage(reply);
  const m = event.data;
  try {
    if (m.type === 'load') {
      host = new EngineHost(m.module, m.initialPages, m.maximumPages, m.prefix, m.callable);
      post({ type: 'ready', build: host.build });
      return;
    }
    if (!host) throw new Error('the engine is not loaded');
    post({ type: 'done', outcome: host.call(m.name, m.input, text => post({ type: 'preview', text })) });
  } catch (e) {
    post({ type: 'failed', message: e instanceof Error ? e.message : String(e) });
  }
};
