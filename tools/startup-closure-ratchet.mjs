#!/usr/bin/env node
import { checkStartupClosure, formatStartupClosureReport } from './startup-closure-core.mjs';

try {
  const result = checkStartupClosure({ rootDir: process.cwd() });
  process.stdout.write(`${formatStartupClosureReport(result)}\n`);
  if (!result.ok) process.exitCode = 1;
} catch (error) {
  process.stderr.write(`${error instanceof Error ? error.message : String(error)}\n`);
  process.exitCode = 1;
}
