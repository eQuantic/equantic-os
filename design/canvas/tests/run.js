#!/usr/bin/env node
// Runs every interactive board's checks against the replica in ../project,
// and checks the replica against MANIFEST.sha256. Fails loudly: a test file
// that exits 0 without printing "ALL PASS" is a failure too.
'use strict';
const fs = require('fs');
const path = require('path');
const crypto = require('crypto');
const { spawnSync } = require('child_process');

const root = path.join(__dirname, '..');
let failed = 0;

// 1. The replica matches its manifest, file for file.
const manifest = fs.readFileSync(path.join(root, 'MANIFEST.sha256'), 'utf8').split('\n').filter((l) => /^[0-9a-f]{64}  /.test(l));
const listed = new Set();
for (const line of manifest) {
  const [sum, rel] = [line.slice(0, 64), line.slice(66)];
  listed.add(rel);
  const file = path.join(root, rel);
  if (!fs.existsSync(file)) { console.error('MISSING  ' + rel); failed++; continue; }
  const got = crypto.createHash('sha256').update(fs.readFileSync(file)).digest('hex');
  if (got !== sum) { console.error('CHANGED  ' + rel + ' (manifest ' + sum.slice(0, 12) + ', file ' + got.slice(0, 12) + ')'); failed++; }
}
for (const f of fs.readdirSync(path.join(root, 'project'))) {
  if (!listed.has('project/' + f)) { console.error('UNLISTED project/' + f); failed++; }
}
console.log('manifest: ' + manifest.length + ' files checked');

// 2. Every board check.
const tests = fs.readdirSync(__dirname).filter((f) => f.endsWith('.test.js')).sort();
let checks = 0;
for (const t of tests) {
  const r = spawnSync(process.execPath, [path.join(__dirname, t)], { encoding: 'utf8' });
  const out = (r.stdout || '') + (r.stderr || '');
  const n = (out.match(/^ok - /gm) || []).length;
  checks += n;
  const passed = r.status === 0 && /ALL PASS/.test(out);
  console.log((passed ? 'PASS ' : 'FAIL ') + t.padEnd(20) + String(n).padStart(3) + ' checks');
  if (!passed) { failed++; console.error(out.split('\n').filter((l) => /FAIL|Error|at /.test(l)).slice(0, 6).join('\n')); }
}
console.log(tests.length + ' files, ' + checks + ' checks');
if (failed) { console.error(failed + ' FAILED'); process.exit(1); }
console.log('ALL PASS');
