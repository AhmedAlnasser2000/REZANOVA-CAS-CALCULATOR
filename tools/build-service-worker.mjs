// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// OFFLINE1 (docs/architecture/app-shell/offline1-spec.md §3): writes dist/sw.js after `vite build`, from
// tools/service-worker.template.js and the built files (rules in tools/service-worker-plan.mjs). Part of `npm run build`.
//
// Usage: node tools/build-service-worker.mjs [dist directory]
import { readdirSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import { dirname, join, relative, sep } from 'node:path';
import { fileURLToPath } from 'node:url';
import { fillTemplate, hashesOf, planFiles, simdProbeFrom, versionOf } from './service-worker-plan.mjs';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const dist = process.argv[2] ? join(process.cwd(), process.argv[2]) : join(root, 'dist');

function walk(dir) {
  return readdirSync(dir).flatMap(name => {
    const path = join(dir, name);
    return statSync(path).isDirectory() ? walk(path) : [relative(dist, path).split(sep).join('/')];
  });
}

const template = readFileSync(join(root, 'tools/service-worker.template.js'), 'utf8');
const probe = simdProbeFrom(readFileSync(join(root, 'src/lib/wasm-engine/module.ts'), 'utf8'));
const plan = planFiles(walk(dist));
if (!plan.common.includes('/') || !plan.common.includes('/manifest.webmanifest')) {
  throw new Error('the build has no index.html or no manifest.webmanifest');
}
const pathOf = url => join(dist, url === '/' ? 'index.html' : url.slice(1));
const entries = [...plan.common, ...plan.plain, ...plan.simd].map(url => [url, readFileSync(pathOf(url))]);
const version = versionOf(entries, template);
writeFileSync(join(dist, 'sw.js'), fillTemplate(template, { version, plan, probe, hashes: hashesOf(entries) }));

const bytes = urls => urls.reduce((sum, url) => sum + statSync(pathOf(url)).size, 0);
const mb = n => (n / 1e6).toFixed(1);
console.log(
  `service worker ${version}: ${plan.common.length} common files, plain ${plan.plain.length}, SIMD ${plan.simd.length}; `
  + `cached per browser ${mb(bytes(plan.common) + bytes(plan.simd))} MB (SIMD) or ${mb(bytes(plan.common) + bytes(plan.plain))} MB (plain)`,
);
