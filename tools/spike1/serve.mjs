#!/usr/bin/env node
// W0A-2 SPIKE1: serves benchmarks/spike1/build/ over local HTTP (module workers cannot load from file:// pages).
// Usage: node tools/spike1/serve.mjs [port]   (then open http://localhost:<port>/ in the browser under test)
import { createServer } from 'node:http';
import { readFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
export const BUILD = path.join(root, 'benchmarks/spike1/build');
const TYPES = { '.html': 'text/html', '.mjs': 'text/javascript', '.json': 'application/json', '.wasm': 'application/wasm' };

export function serve(port = 0) {
  const server = createServer(async (req, res) => {
    const name = decodeURIComponent(new URL(req.url, 'http://x').pathname).replace(/^\/+/, '') || 'index.html';
    const file = path.join(BUILD, name);
    if (!file.startsWith(BUILD + path.sep) || !TYPES[path.extname(file)]) { res.writeHead(404).end(); return; }
    try {
      const body = await readFile(file);
      res.writeHead(200, { 'content-type': TYPES[path.extname(file)], 'cache-control': 'no-store' }).end(body);
    } catch { res.writeHead(404).end(); }
  });
  return new Promise((resolve) => server.listen(port, '127.0.0.1', () => resolve(server)));
}

if (import.meta.url === `file://${process.argv[1]}`) {
  const server = await serve(Number(process.argv[2] ?? 8137));
  console.log(`Serving ${path.relative(root, BUILD)} at http://localhost:${server.address().port}/`);
}
