const fs = require('fs');
const path = require('path');
const read = (f) => fs.readFileSync(path.join(__dirname, '..', 'project', f), 'utf8');
const load = (f) => read(f).match(/<script type="text\/x-dc"[^>]*>([\s\S]*?)<\/script>/)[1];
// The canvas runs on React, which batches setState inside a handler: run again with BATCHED=1, every handler batched.
const BATCHED = process.env.BATCHED === '1';
class DCLogic { constructor(p) { this.props = p; this._q = null; } setState(u) { if (this._q) this._q.push(u); else this.state = Object.assign({}, this.state, u); } }
const wrapFor = (inst) => { const wrap = (o) => typeof o === 'function' ? (...a) => { if (!BATCHED) return o(...a); inst._q = []; const r = o(...a); const q = inst._q; inst._q = null; q.forEach((u) => { inst.state = Object.assign({}, inst.state, u); }); return r; } : Array.isArray(o) ? o.map(wrap) : o && typeof o === 'object' ? Object.fromEntries(Object.entries(o).map(([k, x]) => [k, wrap(x)])) : o; return wrap; };
const assert = (c, m) => { if (!c) { console.error('FAIL:', m); process.exit(1); } console.log(BATCHED ? 'ok - [batched]' : 'ok -', m); };
const lum = (h) => { const rgb = [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16)); const f = (c) => (c /= 255) <= 0.03928 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4); return 0.2126 * f(rgb[0]) + 0.7152 * f(rgb[1]) + 0.0722 * f(rgb[2]); };
const ratio = (a, b) => { const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p); return (x + 0.05) / (y + 0.05); };
const solid = (c) => /^#[0-9a-fA-F]{6}$/.test(c);
// Every point a path passes through, read on its own: absolute and relative moves, lines and arcs' ends.
const points = (d) => {
  const toks = d.match(/[a-zA-Z]|-?\d*\.?\d+/g); const pts = [];
  let x = 0, y = 0, cmd = '', i = 0; const n = () => Number(toks[i++]);
  while (i < toks.length) {
    if (/[a-zA-Z]/.test(toks[i])) cmd = toks[i++];
    if (/z/i.test(cmd)) continue;
    if (cmd === 'M' || cmd === 'L') { x = n(); y = n(); } else if (cmd === 'm' || cmd === 'l') { x += n(); y += n(); } else if (cmd === 'h') x += n(); else if (cmd === 'H') x = n(); else if (cmd === 'v') y += n(); else if (cmd === 'V') y = n();
    else if (/a/i.test(cmd)) { i += 5; const a = n(), b = n(); if (cmd === 'a') { x += a; y += b; } else { x = a; y = b; } } else { throw new Error('unread command ' + cmd); }
    pts.push([x, y]);
  }
  return pts;
};
const box = (parts) => { const pts = parts.flatMap((q) => points(q.d)); const xs = pts.map((p) => p[0]), ys = pts.map((p) => p[1]); return { x0: Math.min(...xs), x1: Math.max(...xs), y0: Math.min(...ys), y1: Math.max(...ys) }; };

const PLATE = 'M14 0h36a14 14 0 0 1 14 14v36a14 14 0 0 1-14 14H14A14 14 0 0 1 0 50V14A14 14 0 0 1 14 0z';
const markup = read('IconMonitor.dc.html');
const A = new Function('DCLogic', load('IconMonitor.dc.html') + '\nreturn Component;')(DCLogic);
const c = new A({});
const wrap = wrapFor(c);
const v = () => wrap(c.renderVals());
const ev = (key) => ({ key, preventDefault: () => {} });
const sketch = (key) => v().sketches.find((k) => k.id === 'im-sketch-' + key);
const fg = (parts) => parts.filter((q) => q.layer.startsWith('Foreground'));
// A polyline's points, read from its M and L steps.
const pts = (d) => [...d.matchAll(/[ML](-?[\d.]+) (-?[\d.]+)/g)].map((m) => [+m[1], +m[2]]);

assert(v().peers.length === 4 && v().peers.map((r) => r.who.split(' ·')[0]).join() === 'macOS,GNOME,KDE,elementary', 'four system monitors read first, Apple’s from the icon the system ships, described and not drawn');
assert(markup.includes('All four draw a line on a screen, and two make it a heartbeat') && /heartbeat/.test(v().peers[0].draws) && /heartbeat/.test(v().peers[3].draws), 'and the line under them matches them');
assert(v().sketches.map((k) => k.verdict).join() === 'Goes,Goes,Stays' && sketch('load').checked === 'true', 'three glyphs, and the load graph is the one that stays');

// Every glyph sits on the black plate, in flat colours, inside the square keyline (D76).
['heartbeat', 'gauge', 'load'].forEach((key) => {
  const parts = sketch(key).parts;
  assert(parts[0].d === PLATE && parts[0].fill === '#0E1324', key + ': on a black plate, as Apple’s monitor');
  assert(parts.filter((q) => q.layer !== 'Shell').every((q) => !/url\(#b(Light|Rim|Shade)\)/.test(q.fill) && !/url\(/.test(q.stroke)), key + ': the file’s layers are flat colours');
});
const line = sketch('load').parts.find((q) => q.part === 'Line'), P = pts(line.d);
assert(P.every(([x, y]) => x >= 8 && x <= 56 && y >= 8 && y <= 56), 'the line inside the square keyline');
assert(P.every((p, i) => i === 0 || p[0] > P[i - 1][0]), 'it runs left to right, a value over time');
// Load rises and falls; a pulse sits flat, then spikes. Every step of the load line moves it.
const rises = P.slice(1).filter((p, i) => p[1] < P[i][1]).length, falls = P.slice(1).filter((p, i) => p[1] > P[i][1]).length;
assert(rises >= 3 && falls >= 3 && P.slice(1).every((p, i) => p[1] !== P[i][1]), 'the line rises and falls at every step, ' + rises + ' up and ' + falls + ' down: load, never flat like a pulse');
assert(/H/.test(sketch('heartbeat').parts.find((q) => q.part === 'Line').d), 'the heartbeat that goes has the flat runs of a pulse');
assert(line.stroke === '#66A9EA', 'in the blue the app draws the processor in');

// Contrast: the line on the plate in default and dark; the guides are decoration.
v().looks.filter((l) => l.name === 'Default' || l.name === 'Dark').forEach((l) => {
  const plate = l.parts[0].fill, f = (n) => l.parts.find((q) => q.part === n);
  assert(ratio(f('Line').stroke, plate) >= 3, l.name + ': the line holds ' + ratio(f('Line').stroke, plate).toFixed(1) + ' : 1 on the plate');
  assert(f('Guides').decor && ratio(f('Guides').stroke, plate) < ratio(f('Line').stroke, plate) / 2, l.name + ': the guides stay faint, well under the line');
});

// Layers and appearances.
assert(v().layers.map((l) => l.name).join() === 'Background,Foreground 1,Foreground 2,Shell: light, rim, shadow', 'a background, the guides, the line, and what the shell adds');
assert(v().layers.reduce((n, l) => n + l.parts.length, 0) === v().selParts.length, 'every part is in one layer');
assert(v().rows.map((r) => r.part).join() === 'Plate,Guides,Line' && /a guide$/.test(v().rows[1].against) && /^\d+\.\d : 1 on the plate$/.test(v().rows[2].against), 'one row a kind of part, the guides marked as guides');
assert(/inside the square keyline/.test(v().fitSays), 'the board says what the glyph covers');
assert(v().looks.map((l) => l.name).join() === 'Default,Dark,Clear,Tinted', 'four appearances, as Apple’s');
const shape = (parts) => parts.map((q) => q.d).join('|');
assert(v().looks.every((l) => shape(l.parts) === shape(v().selParts)), 'the same layers in every appearance: only their colours change');
assert(v().looks.find((l) => l.name === 'Tinted').parts.find((q) => q.part === 'Line').stroke === '#66A9EA', 'tinted draws the line in the accent');
assert(/^rgba\(255,255,255,/.test(v().looks.find((l) => l.name === 'Clear').parts[0].fill), 'clear puts it on glass');

// The dock and the checks.
assert(v().dock.map((a) => a.name).join() === 'Monitor,Acervo,Calculator,Calendar,Clock,Settings,Terminal,Software,Text Editor,Images' && v().dock.every((a) => a.parts[0].d === PLATE), 'the dock: Monitor beside the other nine app icons, each a plate');
sketch('gauge').pick();
assert(shape(v().dock[0].parts) === shape(sketch('gauge').parts) && c.state.status.includes('goes'), 'the dock shows the glyph picked, and the status says a glyph that goes is shown for comparison');
sketch('load').pick();
const check = (id) => { v().checks.find((o) => o.id === 'im-check-' + id).pick(); return v().iconFilter; };
assert(check('squint').includes('blur(') && check('grey') === 'filter:grayscale(1)' && check('deutan') === 'filter:url(#deutan)' && check('none') === '', 'squint, greyscale, colour-blind, or none');
assert(!v().groundStyle.includes('filter') && (markup.match(/style="\{\{iconFilter\}\}"/g) || []).length === 2, 'only the icons take the filter: the ramp and the dock, never the ground');
const ids = new Set([...markup.matchAll(/ id="([\w-]+)"/g)].map((m) => m[1]));
const urls = new Set([...load('IconMonitor.dc.html').matchAll(/url\(#([\w-]+)\)/g)].map((m) => m[1]));
assert([...urls].every((u) => ids.has(u)) && ['bLight', 'bRim', 'bShadow', 'deutan'].every((u) => urls.has(u)), 'every gradient and filter it names is defined on the board');

// Radio groups: one Tab stop, the arrows move and select.
[['sketchKey', 'sketches'], ['groundKey', 'grounds'], ['checkKey', 'checks']].forEach(([key, list]) => {
  const first = v()[list].find((o) => o.checked === 'true');
  v()[key](ev('ArrowRight'));
  const now = v()[list].find((o) => o.checked === 'true');
  assert(now.id !== first.id && v()[list].filter((o) => o.tab === '0').length === 1 && c.lastFocus === now.id, list + ': Right moves and takes the focus, one Tab stop');
  v()[key](ev('ArrowLeft'));
  assert(v()[list].find((o) => o.checked === 'true').id === first.id, list + ': Left comes back');
  v()[key](ev('x'));
  assert(v()[list].find((o) => o.checked === 'true').id === first.id, list + ': other keys leave it');
});

assert(markup.includes('Proposed as D86') && /D86<\/th>[\s\S]*?not beating[\s\S]*?Board 63/.test(read('Theory.dc.html')), 'D86 is proposed on the board and logged on board 05');
if (!BATCHED) require('child_process').execFileSync(process.execPath, [__filename], { env: Object.assign({}, process.env, { BATCHED: '1' }), stdio: 'inherit' });
if (!BATCHED) console.log('ALL PASS');
