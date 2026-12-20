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
const markup = read('IconImages.dc.html');
const A = new Function('DCLogic', load('IconImages.dc.html') + '\nreturn Component;')(DCLogic);
const c = new A({});
const wrap = wrapFor(c);
const v = () => wrap(c.renderVals());
const ev = (key) => ({ key, preventDefault: () => {} });
const sketch = (key) => v().sketches.find((k) => k.id === 'img-sketch-' + key);
// A ridge: the points of a hill before its path turns down the plate's side.
const ridge = (d) => points(d.slice(0, d.indexOf('V') > 0 ? d.indexOf('V') : d.indexOf('A')));
const at = (r, x) => { for (let i = 1; i < r.length; i++) if (x <= r[i][0]) { const [a, b] = [r[i - 1], r[i]]; return a[1] + (b[1] - a[1]) * (x - a[0]) / (b[0] - a[0]); } return r[r.length - 1][1]; };

assert(v().peers.length === 4 && v().peers.map((r) => r.who.split(' ·')[0]).join() === 'macOS,GNOME,KDE,elementary', 'four pictures apps read first, Apple’s from the icon the system ships, described and not drawn');
assert(markup.includes('Three of four draw a picture') && v().peers.filter((r) => /picture/.test(r.draws)).length === 3 && /flower/.test(v().peers[0].draws) && !/picture/.test(v().peers[0].draws), 'and the line under them matches them: three pictures, and Apple’s flower');
assert(v().sketches.map((k) => k.verdict).join() === 'Goes,Goes,Stays' && sketch('picture').checked === 'true', 'three glyphs, and the picture itself is the one that stays');
// Apple’s flower is its own artwork: the board names it and never draws it.
assert(markup.includes('its own artwork') && v().sketches.every((k) => !/flower|petal/i.test(k.name + k.parts.map((q) => q.part).join())), 'Apple’s flower is described as its artwork, and no glyph draws petals');

// Every glyph sits on the sky’s plate, in flat colours (D76), and is drawn in straight lines and arcs bounds() can read.
['print', 'lens', 'picture'].forEach((key) => {
  const parts = sketch(key).parts;
  assert(parts[0].d === PLATE && parts[0].fill === '#7C4DD6', key + ': on the purple plate');
  assert(parts.filter((q) => q.layer !== 'Shell').every((q) => !/url\(/.test(q.fill) && !/url\(/.test(q.stroke)), key + ': the file’s layers are flat colours');
  assert(parts.filter((q) => q.layer !== 'Shell' && q.part !== 'Plate').every((q) => !/[CcQqSsTt]/.test(q.d)), key + ': no curve, so bounds() never meets one it cannot read');
  parts.filter((q) => q.filter !== 'none' && q.d).forEach((q) => { const b = box([q]); assert(b.x1 > b.x0 && b.y1 > b.y0, key + ' · ' + q.part + ': a part with a shadow has height and width, or it would not be drawn'); });
});

// The picture: the hills are the background, to the plate’s edges, under the rim; the sun stands in the sky, inside the keyline.
const parts = sketch('picture').parts, part = (n) => parts.find((q) => q.part === n);
const far = part('Far hills'), near = part('Near hill'), sun = part('Sun');
const shell = parts.findIndex((q) => q.layer === 'Shell');
assert(parts.filter((q) => q.bleed).map((q) => q.part).join() === 'Far hills,Near hill' && parts.filter((q) => q.bleed).every((q) => q.layer === 'Background' && parts.indexOf(q) < shell), 'the hills run to the edges, so they are the background, drawn under the light and the rim');
[far, near].forEach((h) => {
  const b = box([h]);
  assert(b.x0 === 0 && b.x1 === 64 && b.y1 === 64 && h.d.endsWith('A14 14 0 0 1 50 64H14A14 14 0 0 1 0 50Z') && points(h.d).every(([x, y]) => (x === 0 || x === 64 ? y <= 50 : true)), h.part + ': side to side, its foot along the plate’s lower corners, nothing outside the plate');
});
const rf = ridge(far.d), rn = ridge(near.d);
assert(rn.every(([x, y]) => y > at(rf, x)) && rf.every(([x, y]) => y < at(rn, x)), 'the near hill stays below the far ridge everywhere, so it meets only the far hills');
const sb = box([sun]);
assert(sun.layer === 'Foreground 1' && sb.x0 >= 8 && sb.x1 <= 56 && sb.y0 >= 8 && sb.y1 <= 56 && [sb.x0, (sb.x0 + sb.x1) / 2, sb.x1].every((x) => sb.y1 < at(rf, x)), 'the sun is the foreground, inside the square keyline, in the sky above the ridge');

// Contrast: each part on what it meets, in default and dark; and the hills lighter as they go back, as air makes them.
v().looks.filter((l) => l.name === 'Default' || l.name === 'Dark').forEach((l) => {
  const plate = l.parts[0].fill, f = (n) => l.parts.find((q) => q.part === n).fill;
  [['Far hills', plate], ['Sun', plate], ['Near hill', f('Far hills')]].forEach(([n, on]) => assert(ratio(f(n), on) >= 3, l.name + ' · ' + n + ': ' + ratio(f(n), on).toFixed(1) + ' : 1 on what it meets'));
  assert(lum(f('Far hills')) > lum(f('Near hill')), l.name + ' · the far hills are lighter than the near one');
});

// Layers and appearances.
assert(v().layers.map((l) => l.name).join() === 'Background,Foreground 1,Shell: light, rim, shadow', 'the picture, the sun, and what the shell adds');
assert(v().layers.reduce((n, l) => n + l.parts.length, 0) === v().selParts.length, 'every part is in one layer');
assert(v().rows.map((r) => r.part).join() === 'Plate,Far hills,Near hill,Sun', 'one row a kind of part');
assert(/^\d+\.\d : 1 on the plate$/.test(v().rows[1].against) && /^\d+\.\d : 1 on the far hills$/.test(v().rows[2].against) && /^\d+\.\d : 1 on the plate$/.test(v().rows[3].against), 'each row measured on what the part meets');
assert(/inside the square keyline/.test(v().fitSays) && /Its layers: the sky and its hills to the plate’s edges, then the sun;/.test(v().fitSays), 'the board says what the glyph covers, the hills left out of the keyline, and what its layers are');
sketch('lens').pick();
assert(/Its layers: a flat plate, then the barrel/.test(v().fitSays), 'and says it for the glyph picked');
sketch('picture').pick();
assert(v().looks.map((l) => l.name).join() === 'Default,Dark,Clear,Tinted', 'four appearances, as Apple’s');
const shape = (ps) => ps.map((q) => q.d).join('|');
assert(v().looks.every((l) => shape(l.parts) === shape(v().selParts)), 'the same layers in every appearance: only their colours change');
assert(v().looks.find((l) => l.name === 'Tinted').parts.find((q) => q.part === 'Sun').fill === '#66A9EA', 'tinted draws the sun in the accent');
assert(/^rgba\(255,255,255,/.test(v().looks.find((l) => l.name === 'Clear').parts[0].fill), 'clear puts it on glass');

// The dock, with Text Editor as board 66 draws it.
assert(v().dock.map((a) => a.name).join() === 'Images,Acervo,Calculator,Calendar,Clock,Settings,Monitor,Terminal,Software,Text Editor' && v().dock.every((a) => a.parts[0].d === PLATE), 'the dock: Images beside every app drawn so far, each a plate');
const B = new Function('DCLogic', load('IconTextEditor.dc.html') + '\nreturn Component;')(DCLogic);
const paint = (ps) => ps.map((q) => [q.d, q.fill, q.stroke, q.sw].join(' ')).join('|');
assert(paint(v().dock[9].parts) === paint(new B({}).renderVals().selParts), 'Text Editor in the dock is the icon board 66 keeps');
sketch('print').pick();
assert(shape(v().dock[0].parts) === shape(sketch('print').parts) && c.state.status.includes('goes'), 'the dock shows the glyph picked, and the status says a glyph that goes is shown for comparison');
sketch('picture').pick();
const check = (id) => { v().checks.find((o) => o.id === 'img-check-' + id).pick(); return v().iconFilter; };
assert(check('squint').includes('blur(') && check('grey') === 'filter:grayscale(1)' && check('deutan') === 'filter:url(#deutan)' && check('none') === '', 'squint, greyscale, colour-blind, or none');
assert(!v().groundStyle.includes('filter') && (markup.match(/style="\{\{iconFilter\}\}"/g) || []).length === 2, 'only the icons take the filter: the ramp and the dock, never the ground');
const ids = new Set([...markup.matchAll(/ id="([\w-]+)"/g)].map((m) => m[1]));
const urls = new Set([...load('IconImages.dc.html').matchAll(/url\(#([\w-]+)\)/g)].map((m) => m[1]));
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

assert(markup.includes('Proposed as D90') && /D90<\/th>[\s\S]*?plate is the picture[\s\S]*?Board 67/.test(read('Theory.dc.html')), 'D90 is proposed on the board and logged on board 05');
if (!BATCHED) require('child_process').execFileSync(process.execPath, [__filename], { env: Object.assign({}, process.env, { BATCHED: '1' }), stdio: 'inherit' });
if (!BATCHED) console.log('ALL PASS');
