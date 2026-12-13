// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

export declare const DURATIONS: Readonly<Record<string, number>>;
export declare function assignShards(
  paths: readonly string[],
  durations: Readonly<Record<string, number>>,
  count: number,
): { files: string[]; weight: number }[];
