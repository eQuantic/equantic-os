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

const markup = read('IconAcervo.dc.html');
const A = new Function('DCLogic', load('IconAcervo.dc.html') + '\nreturn Component;')(DCLogic);
const c = new A({});
const wrap = wrapFor(c);
const v = () => wrap(c.renderVals());
const ev = (key) => ({ key, preventDefault: () => {} });
const sketch = (key) => v().sketches.find((k) => k.id === 'ia-sketch-' + key);

assert(v().peers.length === 5 && v().peers.map((r) => r.who.split(' ·')[0]).join() === 'macOS,Windows,GNOME,KDE,elementary', 'five file managers read first, described and not drawn');
assert(markup.includes('four of five are blue'), 'the count under the table matches it: Finder’s face is blue too');
assert(v().sketches.map((k) => k.verdict).join() === 'Goes,Goes,Stays' && sketch('drawer').checked === 'true', 'three sketches, and the drawer of folders is the one that stays');

// Every sketch sits on the grid of board 43 and holds on light and on dark (D77).
['folder', 'cabinet', 'drawer'].forEach((key) => {
  const parts = sketch(key).parts.filter((q) => solid(q.fill));
  const b = box(parts), w = b.x1 - b.x0, h = b.y1 - b.y0;
  assert(b.x0 >= 4 && b.y0 >= 4 && b.x1 <= 60 && b.y1 <= 60 && (w > h ? w <= 56 && h <= 44 : w <= 44 && h <= 56), key + ': inside its keyline, ' + w + ' × ' + h);
  const onLight = Math.max(...parts.map((q) => ratio(q.fill, '#E7ECF5'))), onDark = Math.max(...parts.map((q) => ratio(q.fill, '#0E1324')));
  assert(onLight >= 3 && onDark >= 3, key + ': some part holds 3 : 1 on light (' + onLight.toFixed(1) + ') and on dark (' + onDark.toFixed(1) + ')');
  assert(sketch(key).parts.some((q) => q.layer === 'Face') && sketch(key).parts.some((q) => q.layer === 'Body'), key + ': a face and the body below it (D76)');
});
// The drawer's outline: three tops standing apart above it, where a folder has one.
const tops = sketch('drawer').parts.filter((q) => q.layer === 'Detail' && solid(q.fill) && box([q]).y0 < 30).map((q) => box([q])).sort((a, b) => a.x0 - b.x0);
assert(tops.length === 3 && tops.every((t, i) => i === 0 || t.x0 - tops[i - 1].x1 >= 2), 'three folder tops above the drawer, at least 2 units apart');
const front = box(sketch('drawer').parts.filter((q) => q.layer === 'Face'));
assert(tops.every((t) => t.y0 < front.y0) && tops.every((t) => t.y1 > front.y0), 'they stand in the drawer, rising above its front');
assert(sketch('drawer').parts.find((q) => q.part.startsWith('Blue')).fill === '#3F80CC' && sketch('drawer').parts.find((q) => q.part === 'Drawer front').fill === '#D9951E', 'blue folders in an amber drawer: Acervo keeps board 43’s colour');

// Construction.
assert(v().selName === 'An open drawer of folders' && v().rows.length === sketch('drawer').parts.length && v().rows.every((r) => r.layer && r.part), 'every part of the drawer is listed, by layer');
assert(v().rows.filter((r) => /^\d+\.\d · \d+\.\d$/.test(r.ratios)).length === v().rows.filter((r) => r.colour.startsWith('#')).length, 'each coloured part gives its contrast on light and on dark');
assert(/52 × 43 units/.test(v().fitSays) && v().fitSays.includes('landscape keyline'), 'and the drawer says what it covers, and in which keyline');
assert(!v().grid && (v().toggleGrid(), v().grid && v().gridStr === 'true'), 'the grid and keylines can be shown');
assert(v().symbols.map((s) => s.px).join() === '24,16' && v().symbols.every((s) => s.parts.every((q) => q.sw === 1.5 && q.stroke === '#66A9EA' && q.fill === 'none')), 'its symbolic icon: strokes of 1.5 on the 24 grid, in the accent (D61, D78)');

// Small sizes: drawn on whole pixels, or the 64 drawing scaled.
const at = (px) => v().ramp.find((r) => r.px === String(px));
assert(v().ramp.map((r) => r.px).join() === '128,64,48,32,24,16', 'the ramp from 128 to 16');
assert(at(16).box === '0 0 16 16' && at(24).box === '0 0 24 24' && at(32).box === '0 0 64 64', '16 and 24 are drawn on their own grid, 32 and up come from the 64 drawing');
const straight = (px) => at(px).parts.filter((q) => solid(q.fill) && !/a/.test(q.d));
assert([16, 24].every((px) => straight(px).every((q) => points(q.d).every(([x, y]) => Number.isInteger(x) && Number.isInteger(y)))), 'their straight-edged parts land on whole pixels');
const topsAt = (px) => at(px).parts.filter((q) => q.layer === 'Detail' && solid(q.fill) && box([q]).y0 < px / 2).map((q) => box([q])).sort((a, b) => a.x0 - b.x0);
assert([16, 24].every((px) => topsAt(px).length === 3 && topsAt(px).every((t, i) => i === 0 || t.x0 - topsAt(px)[i - 1].x1 >= 1)), 'and keep the three tops a pixel apart');
v().smalls.find((o) => o.id === 'ia-small-scaled').pick();
assert(at(16).box === '0 0 64 64' && at(16).cap === '16 scaled' && c.state.status.startsWith('Scaled'), 'Scaled shows the 64 drawing shrunk, and says so');
v().smalls[0].pick();
sketch('folder').pick();
assert(at(16).box === '0 0 64 64' && at(16).cap === '16', 'a sketch that goes has no drawn small sizes');
assert(c.state.status.includes('goes') && v().selName === 'A folder', 'picking a sketch tests it, and says whether it stays');

// The dock: Acervo beside its neighbours, and a folder stack.
assert(v().dock.map((a) => a.name).join() === 'Acervo,Settings,Images,Downloads', 'the dock holds Acervo, Settings, Images and the Downloads folder');
const downloads = v().dock[3].parts;
assert(downloads.length === sketch('folder').parts.length + 1 && sketch('folder').parts.every((q, i) => downloads[i].d === q.d), 'the Downloads folder is a folder with an arrow on it');
assert(v().dockSays.includes('same shape'), 'beside it, the folder sketch is the same shape, and the board says so');
sketch('drawer').pick();
assert(v().dock[0].parts === sketch('drawer').parts || JSON.stringify(v().dock[0].parts) === JSON.stringify(sketch('drawer').parts), 'the dock shows the sketch picked');

// Checks filter the icons alone.
const check = (id) => { v().checks.find((o) => o.id === 'ia-check-' + id).pick(); return v().iconFilter; };
assert(check('squint').includes('blur(') && check('grey').includes('grayscale(1)') && check('deutan') === 'filter:url(#deutan)', 'squint, greyscale and colour-blind');
assert(check('shape').endsWith('invert(1)') && (v().grounds.find((o) => o.id === 'ia-ground-light').pick(), v().iconFilter.endsWith('brightness(0)')), 'shape only draws white silhouettes on dark and black ones on light');
assert(!v().groundStyle.includes('filter') && (markup.match(/style="\{\{iconFilter\}\}"/g) || []).length === 2, 'only the icons take the filter, never the ground or the dock');
check('none');
v().grounds[0].pick();
const ids = new Set([...markup.matchAll(/ id="([\w-]+)"/g)].map((m) => m[1]));
const urls = new Set([...load('IconAcervo.dc.html').matchAll(/url\(#([\w-]+)\)/g)].map((m) => m[1]));
assert([...urls].every((u) => ids.has(u)) && urls.has('cTop') && urls.has('deutan'), 'every gradient and filter it names is defined on the board');

// Radio groups: one Tab stop, the arrows move and select.
[['sketchKey', 'sketches', 'ia-sketch-'], ['groundKey', 'grounds', 'ia-ground-'], ['checkKey', 'checks', 'ia-check-'], ['smallKey', 'smalls', 'ia-small-']].forEach(([key, list]) => {
  const first = v()[list].find((o) => o.checked === 'true');
  v()[key](ev('ArrowRight'));
  const now = v()[list].find((o) => o.checked === 'true');
  assert(now.id !== first.id && v()[list].filter((o) => o.tab === '0').length === 1 && c.lastFocus === now.id, list + ': Right moves and takes the focus, one Tab stop');
  v()[key](ev('ArrowLeft'));
  assert(v()[list].find((o) => o.checked === 'true').id === first.id, list + ': Left comes back');
  v()[key](ev('x'));
  assert(v()[list].find((o) => o.checked === 'true').id === first.id, list + ': other keys leave it');
});

assert(markup.includes('Proposed as D80') && /D80<\/th>[\s\S]*?Board 58/.test(read('Theory.dc.html')), 'D80 is proposed on the board and logged on board 05');
if (!BATCHED) require('child_process').execFileSync(process.execPath, [__filename], { env: Object.assign({}, process.env, { BATCHED: '1' }), stdio: 'inherit' });
if (!BATCHED) console.log('ALL PASS');
