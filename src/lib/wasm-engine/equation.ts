// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/**
 * Equation's engine configuration for the shared loader (W0C-1 PORT1; spec §7). Not used by the page until W0C-2,
 * when the page switches to the Rust engine.
 */
import { PAGE_BYTES } from './module';

/** Equation's memory maximum: 1 GiB, a quarter of wasm32's 4 GiB and below every desktop browser's ceiling. */
export const EQUATION_MEMORY_MAXIMUM_BYTES = 16_384 * PAGE_BYTES;
/** The Rust module's export prefix (`crates/rezanova-equation-wasm`). */
export const EQUATION_EXPORT_PREFIX = 'req';
/** What Equation's page may run: `req_solve`. The tests and the test page add `test` (harness builds only). */
export const EQUATION_CALLABLE: readonly string[] = ['solve'];
