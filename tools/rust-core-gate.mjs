#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// The final `rust-core` status (RUST-CI-PERFORMANCE1 G3, owner 2026-12-19): CI runs the Rust core as four workers
// (tools/rust-core-steps.mjs), and the job named `rust-core`, which the main branch's ruleset requires, passes only if
// every worker succeeded. GitHub gives the workers' matrix one result: `success` only when all of them succeeded. A
// failure, a cancellation, a skip or a missing result fails the status, so a lost worker can never pass it.
import { pathToFileURL } from 'node:url';

/** The verdict for the workers' combined result (`needs.<job>.result`): `{ ok, message }`. */
export function verdict(result) {
  const value = typeof result === 'string' ? result.trim() : '';
  if (value === 'success') return { ok: true, message: 'rust-core: every Rust worker passed.' };
  if (value === '') return { ok: false, message: 'rust-core: no result from the Rust workers.' };
  if (['failure', 'cancelled', 'skipped'].includes(value)) return { ok: false, message: `rust-core: the Rust workers' result is ${value}.` };
  return { ok: false, message: `rust-core: unexpected result from the Rust workers: ${value}.` };
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const { ok, message } = verdict(process.env.RUST_WORKERS_RESULT);
  (ok ? console.log : console.error)(message);
  process.exit(ok ? 0 : 1);
}
