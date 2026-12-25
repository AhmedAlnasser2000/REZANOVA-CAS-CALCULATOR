// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { GraphEvidenceLevel } from '../contracts';

// PTX (point tracing extreme) owns every traced point and point of interest:
// drawn geometry only says which object was hit and roughly where; PTX puts
// the point on the true object and says how sure it is.

/** How a PTX point is known: exact, proved by interval arithmetic, checked numerically, or only read from samples. */
export type PtxLevel = Extract<GraphEvidenceLevel, 'exact-proved' | 'interval-proved' | 'numeric-validated' | 'sampled-estimate'>;

export type PtxWarning = 'near-branch-cut' | 'near-pole' | 'near-crossing';

export type PtxWindow = { xMin: number; xMax: number; yMin: number; yMax: number };
