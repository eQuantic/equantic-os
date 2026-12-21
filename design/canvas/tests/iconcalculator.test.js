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
const markup = read('IconCalculator.dc.html');
const A = new Function('DCLogic', load('IconCalculator.dc.html') + '\nreturn Component;')(DCLogic);
const c = new A({});
const wrap = wrapFor(c);
const v = () => wrap(c.renderVals());
const ev = (key) => ({ key, preventDefault: () => {} });
const sketch = (key) => v().sketches.find((k) => k.id === 'ic-sketch-' + key);
const fg = (parts) => parts.filter((q) => q.layer.startsWith('Foreground'));

assert(v().peers.length === 4 && v().peers.map((r) => r.who.split(' ·')[0]).join() === 'macOS,GNOME,KDE,elementary', 'four calculators read first, Apple’s from the icon the system ships, described and not drawn');
assert(markup.includes('Three of four draw the whole calculator'), 'and the count under them matches them');
assert(v().sketches.map((k) => k.verdict).join() === 'Goes,Goes,Stays' && sketch('calculator').checked === 'true', 'three glyphs, and the calculator is the one that stays');

// Every glyph sits on board 43's plate, inside the square keyline, in flat colours (D76).
['keypad', 'signs', 'calculator'].forEach((key) => {
  const parts = sketch(key).parts;
  assert(parts[0].d === PLATE && parts[0].layer === 'Background' && parts[0].fill === '#F7F8FB', key + ': on the paper every light plate uses (D91), light as Apple’s calculator');
  const b = box(fg(parts));
  assert(b.x0 >= 8 && b.y0 >= 8 && b.x1 <= 56 && b.y1 <= 56, key + ': its glyph inside the square keyline, ' + (b.x1 - b.x0) + ' × ' + (b.y1 - b.y0));
  assert(parts.filter((q) => q.layer !== 'Shell').every((q) => !/url\(/.test(q.fill) && !/url\(/.test(q.stroke)), key + ': the file’s layers are flat colours; light, rim and shading are the shell’s');
});
// Every part holds 3 : 1 on what it sits on, in the default and dark appearances.
v().looks.filter((l) => l.name === 'Default' || l.name === 'Dark').forEach((l) => {
  const plate = l.parts[0].fill;
  const device = l.parts.find((q) => q.part === 'Calculator').fill;
  fg(l.parts).forEach((q) => {
    const on = q.on === 'device' ? device : plate;
    assert(ratio(q.fill, on) >= 3, l.name + ' · ' + q.part + ': ' + ratio(q.fill, on).toFixed(1) + ' : 1 on the ' + (q.on === 'device' ? 'device' : 'plate'));
  });
});
// Nine rounded-square keys in three columns: digits, then the operators with equals at their foot.
const keys = fg(sketch('calculator').parts).filter((q) => /key$/.test(q.part));
assert(keys.length === 9 && keys.map((q) => q.part.split(' ')[0]).join() === 'Digit,Digit,Operator,Digit,Digit,Operator,Digit,Digit,Equals', 'nine keys: two columns of digits and a column of operators ending in equals');
assert(keys.every((q) => (q.d.match(/a2 2/g) || []).length === 4), 'every key a rounded square, as eQuanticOS’s controls (D1), never a circle');
assert(['#C9D0E2', '#3F80CC', '#1F6FD1'].join() === ['Digit key', 'Operator key', 'Equals key'].map((n) => keys.find((q) => q.part === n).fill).join(), 'digits light, operators the accent tint, equals brand blue, as the Calculator app');
v().looks.filter((l) => l.name === 'Default' || l.name === 'Dark').forEach((l) => { const f = (n) => l.parts.find((q) => q.part === n).fill; const r = ratio(f('Operator key'), f('Digit key')); assert(r >= 2, l.name + ': the operator column stands apart from the digits by lightness too, ' + r.toFixed(1) + ' : 1, so it survives greyscale'); });
const display = box(sketch('calculator').parts.filter((q) => q.part === 'Display'));
assert(keys.every((q) => box([q]).y0 > display.y1), 'the display sits above every key: it is what says it answers');

// Layers and appearances.
assert(v().layers.map((l) => l.name).join() === 'Background,Foreground 1,Foreground 2,Shell: light, rim, shadow', 'a background, two foreground groups, and what the shell adds');
assert(v().layers.reduce((n, l) => n + l.parts.length, 0) === v().selParts.length, 'every part is in one layer');
assert(v().rows.map((r) => r.part).join() === 'Plate,Calculator,Display,Digit key,Operator key,Equals key' && v().rows.slice(1).every((r) => /^\d+\.\d : 1 on the (plate|device)$/.test(r.against)), 'one row a kind of part, each with its contrast on what it sits on');
assert(/30 × 48 units/.test(v().fitSays) && v().fitSays.includes('inside the square keyline'), 'and the board says what the glyph covers');
assert(v().looks.map((l) => l.name).join() === 'Default,Dark,Clear,Tinted', 'four appearances, as Apple’s');
const shape = (parts) => parts.map((q) => q.d).join('|');
assert(v().looks.every((l) => shape(l.parts) === shape(v().selParts)), 'the same layers in every appearance: only their colours change');
const tinted = v().looks.find((l) => l.name === 'Tinted');
assert(tinted.parts.find((q) => q.part === 'Calculator').fill === '#66A9EA' && fg(tinted.parts).filter((q) => q.part !== 'Calculator').every((q) => /^rgba\(20,27,46,/.test(q.fill)), 'tinted draws the device in the accent and cuts its parts out of it');
assert(/^rgba\(255,255,255,/.test(v().looks.find((l) => l.name === 'Clear').parts[0].fill), 'clear puts it on glass');
assert(!v().grid && (v().toggleGrid(), v().grid && v().gridStr === 'true'), 'the grid and keylines can be shown');

// The dock and the checks.
assert(v().dock.map((a) => a.name).join() === 'Calculator,Acervo,Calendar,Clock,Settings,Monitor,Terminal,Software,Text Editor,Images' && v().dock.every((a) => a.parts[0].d === PLATE), 'the dock: Calculator beside the other nine app icons, each a plate');
sketch('keypad').pick();
assert(shape(v().dock[0].parts) === shape(sketch('keypad').parts) && c.state.status.includes('goes'), 'the dock shows the glyph picked, and the status says a glyph that goes is shown for comparison');
sketch('calculator').pick();
const check = (id) => { v().checks.find((o) => o.id === 'ic-check-' + id).pick(); return v().iconFilter; };
assert(check('squint').includes('blur(') && check('grey') === 'filter:grayscale(1)' && check('deutan') === 'filter:url(#deutan)' && check('none') === '', 'squint, greyscale, colour-blind, or none');
assert(!v().groundStyle.includes('filter') && (markup.match(/style="\{\{iconFilter\}\}"/g) || []).length === 2, 'only the icons take the filter: the ramp and the dock, never the ground');
const ids = new Set([...markup.matchAll(/ id="([\w-]+)"/g)].map((m) => m[1]));
const urls = new Set([...load('IconCalculator.dc.html').matchAll(/url\(#([\w-]+)\)/g)].map((m) => m[1]));
assert([...urls].every((u) => ids.has(u)) && ['bLight', 'bRim', 'bShade', 'bShadow', 'deutan'].every((u) => urls.has(u)), 'every gradient and filter it names is defined on the board');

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

assert(markup.includes('Proposed as D82') && /D82<\/th>[\s\S]*?dark calculator[\s\S]*?Board 59/.test(read('Theory.dc.html')), 'D82 is proposed on the board and logged on board 05');
if (!BATCHED) require('child_process').execFileSync(process.execPath, [__filename], { env: Object.assign({}, process.env, { BATCHED: '1' }), stdio: 'inherit' });
if (!BATCHED) console.log('ALL PASS');
