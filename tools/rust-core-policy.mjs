#!/usr/bin/env node
import { checkRustCorePolicy } from './rust-core-policy-core.mjs';

const result = checkRustCorePolicy({ rootDir: process.cwd() });
if (result.ok) {
  console.log(`Rust core policy holds: ${result.crates.length} crate(s), our own code only, pinned toolchain.`);
} else {
  for (const error of result.errors) console.error(error);
  process.exitCode = 1;
}
