#!/usr/bin/env node
// ============================================================================
// Prints "true" if src/engine/generated/reinosEngine.js was compiled from the
// engine version in Cargo.toml, and "false" if it's still the previous one.
// Used by .eas/workflows/publish-update.yml, before installing anything: only
// Node, no dependencies. Any other problem exits with an error.
// ============================================================================

import { copyFileSync, mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const cargo = readFileSync(join(root, 'rust', 'reinos-engine', 'Cargo.toml'), 'utf8');
const wanted = /^version = "(.+)"$/m.exec(cargo)?.[1];
if (!wanted) throw new Error('No version in Cargo.toml');

const dir = mkdtempSync(join(tmpdir(), 'engine-is-fresh-'));
try {
  const copy = join(dir, 'engine.mjs');
  copyFileSync(join(root, 'src', 'engine', 'generated', 'reinosEngine.js'), copy);
  const engine = await import(pathToFileURL(copy).href);
  const length = engine.pe_version();
  const text = Buffer.from(engine.memory.buffer).subarray(engine.pe_out_ptr(), engine.pe_out_ptr() + length).toString();
  const compiled = /(\d+\.\d+\.\d+)$/.exec(text)?.[1];
  if (!compiled) throw new Error(`Unexpected engine version: ${text}`);
  console.error(`Cargo.toml ${wanted}, reinosEngine.js ${compiled}`);
  console.log(compiled === wanted);
} finally {
  rmSync(dir, { recursive: true, force: true });
}
