// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { relative, sep } from 'node:path'
import { configDefaults, defineConfig } from 'vitest/config'
import { BaseSequencer, type TestSpecification } from 'vitest/node'
import { INTEGRATION_HEAVY_TESTS, INTEGRATION_SLOW_TESTS } from './tools/integration-heavy-tests.mjs'
import { DURATIONS, assignShards } from './tools/integration-heavy-shards.mjs'

// The slow Integration lane (CI-LANES1): the files listed in tools/integration-heavy-tests.mjs, without the slow cases
// (CI-LANES4), which run on their own (vitest.integration-slow.config.ts).
// The 900 s default (CI-LANES3) is a stopgap: on CI's runners several referee tests take minutes. The owner's
// condition is that those slow cases get fixed later (.memory/open-questions.md, "slow referee tests").

/** `--shard=i/n` splits the files by their measured time on CI (tools/integration-heavy-shards.mjs), not by count. */
class TimedSequencer extends BaseSequencer {
  override async shard(files: TestSpecification[]): Promise<TestSpecification[]> {
    const { index, count } = this.ctx.config.shard!
    const byPath = new Map<string, TestSpecification[]>()
    for (const spec of files) {
      const path = relative(this.ctx.config.root, spec.moduleId).split(sep).join('/')
      byPath.set(path, [...(byPath.get(path) ?? []), spec])
    }
    return assignShards([...byPath.keys()], DURATIONS, count)[index - 1].files.flatMap((path) => byPath.get(path)!)
  }
}

export default defineConfig({
  test: {
    environment: 'node',
    include: [...INTEGRATION_HEAVY_TESTS],
    exclude: [...configDefaults.exclude, ...INTEGRATION_SLOW_TESTS],
    maxWorkers: 4,
    reporters: ['default'],
    sequence: { sequencer: TimedSequencer },
    testTimeout: 900000,
  },
})
