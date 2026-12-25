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
const markup = read('IconAcervo.dc.html');
const A = new Function('DCLogic', load('IconAcervo.dc.html') + '\nreturn Component;')(DCLogic);
const c = new A({});
const wrap = wrapFor(c);
const v = () => wrap(c.renderVals());
const ev = (key) => ({ key, preventDefault: () => {} });
const sketch = (key) => v().sketches.find((k) => k.id === 'ia-sketch-' + key);
const fg = (parts) => parts.filter((q) => q.layer.startsWith('Foreground'));

assert(v().peers.length === 5 && v().peers.map((r) => r.who.split(' ·')[0]).join() === 'macOS,Windows,GNOME,KDE,elementary', 'five file managers read first, described and not drawn');
assert(markup.includes('four of five are blue') && v().peers[0].draws.includes('blue'), 'and the count under them is right: Finder’s face is blue too');
assert(v().sketches.map((k) => k.verdict).join() === 'Goes,Goes,Stays' && sketch('drawer').checked === 'true', 'three glyphs, and the open drawer of folders is the one that stays');

// Every glyph sits on board 43's plate, inside the square keyline, in flat colours (D76).
['folder', 'cabinet', 'drawer'].forEach((key) => {
  const parts = sketch(key).parts;
  assert(parts[0].d === PLATE && parts[0].layer === 'Background' && parts[0].fill === '#B97A10', key + ': on board 43’s plate, in Acervo’s amber');
  const b = box(fg(parts));
  assert(b.x0 >= 8 && b.y0 >= 8 && b.x1 <= 56 && b.y1 <= 56, key + ': its glyph inside the square keyline, ' + (b.x1 - b.x0) + ' × ' + (b.y1 - b.y0));
  assert(parts.filter((q) => q.layer !== 'Shell').every((q) => !/url\(/.test(q.fill) && !/url\(/.test(q.stroke)), key + ': the file’s layers are flat colours; light, rim and shading are the shell’s');
});
// The glyph holds 3 : 1 against what it sits on, in the default and dark appearances, so it reads in greyscale too.
v().looks.filter((l) => l.name === 'Default' || l.name === 'Dark').forEach((l) => {
  const plate = l.parts[0].fill;
  const front = l.parts.find((q) => q.part === 'Drawer front').fill;
  fg(l.parts).filter((q) => solid(q.fill) || solid(q.stroke)).forEach((q) => {
    const col = solid(q.fill) ? q.fill : q.stroke, on = q.on === 'front' ? front : plate;
    assert(ratio(col, on) >= 3, l.name + ' · ' + q.part + ': ' + ratio(col, on).toFixed(1) + ' : 1 on the ' + (q.on === 'front' ? 'front' : 'plate'));
  });
});
// The drawer's three folder tops stand apart above it.
const tops = sketch('drawer').parts.filter((q) => q.layer === 'Foreground 1').map((q) => box([q])).sort((a, b) => a.x0 - b.x0);
const front = box(sketch('drawer').parts.filter((q) => q.part === 'Drawer front'));
assert(tops.length === 3 && tops.every((t, i) => i === 0 || t.x0 - tops[i - 1].x1 >= 2), 'three folder tops, at least 2 units apart');
assert(tops.every((t) => t.y0 < front.y0 && t.y1 > front.y0), 'standing in the drawer, rising above its front');

// Layers and appearances.
assert(v().layers.map((l) => l.name).join() === 'Background,Foreground 1,Foreground 2,Shell: light, rim, shadow', 'a background, two foreground groups, and what the shell adds');
assert(v().layers.reduce((n, l) => n + l.parts.length, 0) === v().selParts.length, 'every part is in one layer');
assert(v().rows.length === v().selParts.filter((q) => q.layer !== 'Shell').length && v().rows.slice(1).every((r) => /^\d+\.\d : 1 on the (plate|front)$/.test(r.against)), 'each drawn part is listed with its contrast on what it sits on');
assert(/44 × 34 units/.test(v().fitSays) && v().fitSays.includes('inside the square keyline'), 'and the board says what the glyph covers');
assert(v().looks.map((l) => l.name).join() === 'Default,Dark,Clear,Tinted', 'four appearances, as Apple’s');
const shape = (parts) => parts.map((q) => q.d).join('|');
assert(v().looks.every((l) => shape(l.parts) === shape(v().selParts)), 'the same layers in every appearance: only their colours change');
const tinted = v().looks.find((l) => l.name === 'Tinted');
assert(fg(tinted.parts).filter((q) => q.part !== 'Handle slot').every((q) => q.fill === '#66A9EA' || /^rgba\(102,169,234,/.test(q.fill)), 'tinted draws the glyph in the accent alone');
assert(/^rgba\(255,255,255,/.test(v().looks.find((l) => l.name === 'Clear').parts[0].fill), 'clear puts it on glass');
assert(!v().grid && (v().toggleGrid(), v().grid && v().gridStr === 'true'), 'the grid and keylines can be shown');

// The folder Acervo shows: an object, not a plate (D78), drawn again at 16 and 24.
const folder = v().folder;
assert(folder.map((r) => r.cap).join() === '64,32,24 drawn,16 drawn' && folder[0].parts[0].d !== PLATE, 'the folder inside is an object at 64 and 32, drawn again at 24 and 16');
assert(folder[2].box === '0 0 24 24' && folder[3].box === '0 0 16 16' && folder[3].parts.every((q) => points(q.d).every(([x, y]) => Number.isInteger(x) && Number.isInteger(y))), 'its 16 px lands on whole pixels');
const fparts = folder[0].parts.filter((q) => solid(q.fill));
assert(Math.max(...fparts.map((q) => ratio(q.fill, '#E7ECF5'))) >= 3 && Math.max(...fparts.map((q) => ratio(q.fill, '#0E1324'))) >= 3, 'and holds 3 : 1 with some part on light and on dark');
assert(fparts.find((q) => q.part === 'Cover').fill === '#4A90DD', 'a blue folder, as the Mac’s');

// The dock: apps are plates, the Downloads folder an object.
const apps = v().dock.slice(0, -1), downloads = v().dock[v().dock.length - 1];
assert(apps[0].name === 'Acervo' && apps.length > 1 && downloads.name === 'Downloads', 'the dock: Acervo first, then the other apps (iconfamily.test.js holds the list and every copy), and the Downloads folder last');
assert(apps.every((a) => a.parts[0].d === PLATE) && downloads.parts[0].d !== PLATE, 'every app a plate and the folder an object: an app and a folder are never confused');
sketch('folder').pick();
assert(v().dock[0].parts === v().selParts || shape(v().dock[0].parts) === shape(sketch('folder').parts), 'the dock shows the glyph picked');
assert(c.state.status.includes('goes'), 'and the status says a glyph that goes is shown for comparison');
sketch('drawer').pick();

// Checks filter the icons alone.
const check = (id) => { v().checks.find((o) => o.id === 'ia-check-' + id).pick(); return v().iconFilter; };
assert(check('squint').includes('blur(') && check('grey') === 'filter:grayscale(1)' && check('deutan') === 'filter:url(#deutan)' && check('none') === '', 'squint, greyscale, colour-blind, or none');
assert(!v().groundStyle.includes('filter') && (markup.match(/style="\{\{iconFilter\}\}"/g) || []).length === 3, 'only the icons take the filter: the ramp, the dock and the folder, never the ground');
const ids = new Set([...markup.matchAll(/ id="([\w-]+)"/g)].map((m) => m[1]));
const urls = new Set([...load('IconAcervo.dc.html').matchAll(/url\(#([\w-]+)\)/g)].map((m) => m[1]));
assert([...urls].every((u) => ids.has(u)) && ['bLight', 'bRim', 'bShade', 'bShadow', 'cTop', 'deutan'].every((u) => urls.has(u)), 'every gradient and filter it names is defined on the board');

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

assert(markup.includes('Proposed as D80') && /D80<\/th>[\s\S]*?layered amber plate[\s\S]*?Board 58/.test(read('Theory.dc.html')), 'D80 is proposed on the board and logged on board 05 as drawn');
if (!BATCHED) require('child_process').execFileSync(process.execPath, [__filename], { env: Object.assign({}, process.env, { BATCHED: '1' }), stdio: 'inherit' });
if (!BATCHED) console.log('ALL PASS');
