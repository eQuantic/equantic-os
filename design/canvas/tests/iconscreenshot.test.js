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
const markup = read('IconScreenshot.dc.html');
const A = new Function('DCLogic', load('IconScreenshot.dc.html') + '\nreturn Component;')(DCLogic);
const c = new A({});
const wrap = wrapFor(c);
const v = () => wrap(c.renderVals());
const ev = (key) => ({ key, preventDefault: () => {} });
const sketch = (key) => v().sketches.find((k) => k.id === 'shot-sketch-' + key);
const GREEN = '#4B8531';

assert(v().peers.length === 4 && v().peers.map((r) => r.who.split(' ·')[0]).join() === 'macOS,GNOME,KDE,elementary', 'four screenshot tools read first, Apple’s from the icon the system ships, described and not drawn');
assert(markup.includes('Three of four draw a camera, and every one that ships an app a selection') && v().peers.filter((r) => /camera/.test(r.draws)).length === 3 && v().peers.filter((r) => !/^No app/.test(r.draws)).length === 3 && v().peers.filter((r) => !/^No app/.test(r.draws)).every((r) => /selection/.test(r.draws)), 'and the line under them matches them');
assert(v().sketches.map((k) => k.verdict).join() === 'Goes,Goes,Stays' && sketch('camera').checked === 'true', 'three glyphs, and the camera is the one that stays');

// Every glyph sits on the green plate, in flat colours (D76), and is drawn in straight lines and arcs bounds() can read.
['window', 'scissors', 'camera'].forEach((key) => {
  const parts = sketch(key).parts;
  assert(parts[0].d === PLATE && parts[0].fill === GREEN, key + ': on the green plate');
  assert(parts.filter((q) => q.layer !== 'Shell').every((q) => !/url\(/.test(q.fill) && !/url\(/.test(q.stroke)), key + ': the file’s layers are flat colours');
  assert(parts.filter((q) => q.layer !== 'Shell' && q.part !== 'Plate').every((q) => !/[CcQqSsTt]/.test(q.d)), key + ': no curve, so bounds() never meets one it cannot read');
  assert(parts.filter((q) => q.filter !== 'none').every((q) => { const b = box([q]); return q.fill !== 'none' && b.x1 > b.x0 && b.y1 > b.y0; }), key + ': what lifts is a filled object with height and width');
});

// The selection: four corners alike, one in each quarter, open between them, and centred on the plate.
const parts = sketch('camera').parts, part = (n) => parts.find((q) => q.part === n);
const corners = part('Corners').d.split('M').filter(Boolean).map((d) => box([{ d: 'M' + d }]));
const cb = box([part('Corners')]), cam = box([part('Camera')]), lens = box([part('Lens')]), glass = box([part('Glass')]);
const mid = (b) => [(b.x0 + b.x1) / 2, (b.y0 + b.y1) / 2];
assert(corners.length === 4 && new Set(corners.map((b) => [mid(b)[0] < 32, mid(b)[1] < 32].join())).size === 4 && corners.every((b) => b.x1 - b.x0 === 10 && b.y1 - b.y0 === 10), 'four corners alike, one in each quarter');
assert(corners.every((b) => (b.x1 < 32 || b.x0 > 32) && (b.y1 < 32 || b.y0 > 32)), 'open between them: a selection, not a box');
assert(mid(cb).join() === '32,32' && cb.x0 - 2 >= 8 && cb.x1 + 2 <= 56 && cb.y0 - 2 >= 8 && cb.y1 + 2 <= 56, 'centred on the plate, their thickness inside the square keyline');
// The camera: between the corners, clear of their strokes, with the lens on its body.
const cap = part('Corners').sw / 2;
assert(mid(cam).join() === '32,32' && cam.x0 >= cb.x0 + cap + 2 && cam.x1 <= cb.x1 - cap - 2 && cam.y0 >= cb.y0 + cap + 2 && cam.y1 <= cb.y1 - cap - 2, 'the camera centred between them, two units clear of their strokes or more');
// A circle's ends give its width; its height is the same.
const r = (b) => (b.x1 - b.x0) / 2, inside = (a, b) => mid(a).join() === mid(b).join() && r(a) < r(b);
assert(mid(lens)[0] === 32 && mid(lens)[1] - r(lens) > 25 && mid(lens)[1] + r(lens) < cam.y1 && inside(glass, lens), 'the lens on the body, under the hump, and the glass in the lens');
assert(part('Camera').filter !== 'none' && ['Corners', 'Lens', 'Glass'].every((n) => part(n).filter === 'none'), 'the camera is an object and lifts; the corners and the lens are marks and lie flat (D91)');

// Contrast: every part on what it sits on, in default and dark.
v().looks.filter((l) => l.name === 'Default' || l.name === 'Dark').forEach((l) => {
  const f = (n) => { const q = l.parts.find((x) => x.part === n); return solid(q.fill) ? q.fill : q.stroke; };
  [['Corners', 'Plate'], ['Camera', 'Plate'], ['Lens', 'Camera'], ['Glass', 'Lens']].forEach(([a, b]) => assert(ratio(f(a), f(b)) >= 3, l.name + ' · ' + a + ': ' + ratio(f(a), f(b)).toFixed(1) + ' : 1 on the ' + b.toLowerCase()));
});

// Layers and appearances.
assert(v().layers.map((l) => l.name).join() === 'Background,Foreground 1,Foreground 2,Shell: light, rim, shadow', 'the plate, the corners, the camera, and what the shell adds');
assert(v().layers.reduce((n, l) => n + l.parts.length, 0) === v().selParts.length, 'every part is in one layer');
assert(v().rows.map((q) => q.part + ' ' + q.against.replace(/^[\d.]+ : 1 /, '')).join() === 'Plate the plate,Corners on the plate,Camera on the plate,Lens on the camera,Glass on the lens', 'one row a kind of part, each measured on what it sits on');
assert(/inside the square keyline/.test(v().fitSays) && /then the corners, then the camera and its lens;/.test(v().fitSays), 'the board says what the glyph covers and what its layers are');
sketch('scissors').pick();
assert(/then the scissors;/.test(v().fitSays), 'and says it for the glyph picked');
sketch('camera').pick();
const shape = (ps) => ps.map((q) => q.d).join('|');
assert(v().looks.map((l) => l.name).join() === 'Default,Dark,Clear,Tinted' && v().looks.every((l) => shape(l.parts) === shape(v().selParts)), 'four appearances, as Apple’s, from the same layers: only their colours change');
assert(v().looks.find((l) => l.name === 'Tinted').parts.find((q) => q.part === 'Camera').fill === '#66A9EA', 'tinted draws the camera in the accent');
assert(/^rgba\(255,255,255,/.test(v().looks.find((l) => l.name === 'Clear').parts[0].fill), 'clear puts it on glass');

// The dock and the checks.
assert(v().dock[0].name === 'Screenshot' && v().dock.length > 1 && v().dock.every((a) => a.parts[0].d === PLATE), 'the dock: Screenshot first, then the other apps, each a plate (iconfamily.test.js holds the list and every copy)');
const green = (h) => { const [r, g, b] = [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16)); return g > 1.2 * r && g > 1.2 * b; };
assert(green(v().dock[0].parts[0].fill) && v().dock.slice(1).every((a) => !green(a.parts[0].fill)) && markup.includes('the dock’s one green plate'), 'the only green plate in the dock, as the board says');
sketch('window').pick();
assert(shape(v().dock[0].parts) === shape(sketch('window').parts) && c.state.status.includes('goes'), 'the dock shows the glyph picked, and the status says a glyph that goes is shown for comparison');
sketch('camera').pick();
const check = (id) => { v().checks.find((o) => o.id === 'shot-check-' + id).pick(); return v().iconFilter; };
assert(check('squint').includes('blur(') && check('grey') === 'filter:grayscale(1)' && check('deutan') === 'filter:url(#deutan)' && check('none') === '', 'squint, greyscale, colour-blind, or none');
assert(!v().groundStyle.includes('filter') && (markup.match(/style="\{\{iconFilter\}\}"/g) || []).length === 2, 'only the icons take the filter: the ramp and the dock, never the ground');
const ids = new Set([...markup.matchAll(/ id="([\w-]+)"/g)].map((m) => m[1]));
const urls = new Set([...load('IconScreenshot.dc.html').matchAll(/url\(#([\w-]+)\)/g)].map((m) => m[1]));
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

assert(markup.includes('Proposed as D92') && /D92<\/th>[\s\S]*?selection’s corners on a green plate[\s\S]*?Board 68/.test(read('Theory.dc.html')), 'D92 is proposed on the board and logged on board 05');
if (!BATCHED) require('child_process').execFileSync(process.execPath, [__filename], { env: Object.assign({}, process.env, { BATCHED: '1' }), stdio: 'inherit' });
if (!BATCHED) console.log('ALL PASS');
