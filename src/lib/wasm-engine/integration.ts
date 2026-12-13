// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/**
 * Integration's engine configuration for the shared loader (Integration PORT4 G1; integration-port4-spec.md, G1).
 * New Integration's page runs `rint_solve` through it.
 */
import { PAGE_BYTES } from './module';

/** Integration's memory maximum: 1 GiB, as Equation's, a quarter of wasm32's 4 GiB and below every desktop browser's ceiling. */
export const INTEGRATION_MEMORY_MAXIMUM_BYTES = 16_384 * PAGE_BYTES;
/** The Rust module's export prefix (`crates/rezanova-integration-wasm`). */
export const INTEGRATION_EXPORT_PREFIX = 'rint';
/** What New Integration's page may run: `rint_solve`. */
export const INTEGRATION_CALLABLE: readonly string[] = ['solve'];
