#!/usr/bin/env node
// W0C-1 PORT1: harvest the corpus's univariate polynomials (rows and answers) into tools/equation-port/polynomials.txt
// for the base layers' parity vectors (docs/architecture/equation/w0c1-port-spec.md §8).
//   node tools/equation-port/harvest.mjs [shards=4]
// As tools/equation-parity/run.mjs: each shard is a process running its cases in turn (real, then complex); a run
// still going at 60 s is killed and recorded as killed (its polynomials are then missing). Output: one line per
// polynomial, `degree<TAB>coefficients ascending<TAB>number of runs`, sorted by degree then text.
import { spawn } from 'node:child_process';
import { appendFileSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const dir = join(root, '.task_tmp/equation-port');
const shards = Number(process.argv[2] ?? 4);
const corpus = join(root, 'tools/equation-parity/corpus.json');
const total = JSON.parse(readFileSync(corpus, 'utf8')).cases.length;
const LIMIT = 60_000;
mkdirSync(dir, { recursive: true });
const viteNode = join(root, 'node_modules/vite-node/dist/cli.mjs');

function runShard(shard, from, to) {
  const out = join(dir, `harvest-${shard}.jsonl`);
  if (existsSync(out)) rmSync(out);
  return new Promise(done => {
    const start = (at, firstDomain = 'real') => {
      if (at >= to) return done(out);
      const child = spawn(process.execPath, [viteNode, '--root', root, join(root, 'tools/equation-port/harvest-runner.ts'), corpus, String(at), String(to), out, firstDomain], { cwd: root, stdio: ['ignore', 'pipe', 'ignore'] });
      let current, timer, buffer = '', killed = false;
      const arm = () => { clearTimeout(timer); timer = setTimeout(() => { killed = true; child.kill('SIGKILL'); }, LIMIT); };
      child.stdout.on('data', chunk => {
        buffer += chunk;
        let nl;
        while ((nl = buffer.indexOf('\n')) >= 0) {
          const line = buffer.slice(0, nl); buffer = buffer.slice(nl + 1);
          try { const m = JSON.parse(line); if (m.event === 'start') { current = m; arm(); } } catch { /* other output */ }
        }
      });
      child.on('exit', () => {
        clearTimeout(timer);
        if (killed && current) {
          appendFileSync(out, `${JSON.stringify({ i: current.i, domain: current.domain, killed: true, polynomials: [] })}\n`);
          return current.domain === 'real' ? start(current.i, 'complex') : start(current.i + 1);
        }
        done(out);
      });
    };
    start(from);
  });
}

const size = Math.ceil(total / shards), started = Date.now();
const files = await Promise.all(Array.from({ length: shards }, (_, s) => runShard(s, s * size, Math.min(total, (s + 1) * size))));
const counts = new Map();
let runs = 0, killed = 0;
for (const f of files) {
  for (const line of readFileSync(f, 'utf8').split('\n').filter(Boolean)) {
    const r = JSON.parse(line);
    runs++;
    if (r.killed) killed++;
    for (const key of r.polynomials) counts.set(key, (counts.get(key) ?? 0) + 1);
  }
}
const lines = [...counts].map(([key, n]) => ({ key, n, degree: key.split(',').length - 1 }))
  .sort((a, b) => a.degree - b.degree || (a.key < b.key ? -1 : a.key > b.key ? 1 : 0))
  .map(p => `${p.degree}\t${p.key}\t${p.n}`);
writeFileSync(join(root, 'tools/equation-port/polynomials.txt'), `${lines.join('\n')}\n`);
console.log(`harvest: ${runs} runs (${killed} killed) in ${Math.round((Date.now() - started) / 1000)} s; ${lines.length} polynomials`);
