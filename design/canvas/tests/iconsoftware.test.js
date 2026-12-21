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
const markup = read('IconSoftware.dc.html');
const A = new Function('DCLogic', load('IconSoftware.dc.html') + '\nreturn Component;')(DCLogic);
const c = new A({});
const wrap = wrapFor(c);
const v = () => wrap(c.renderVals());
const ev = (key) => ({ key, preventDefault: () => {} });
const sketch = (key) => v().sketches.find((k) => k.id === 'is-sketch-' + key);
// A path's box, read through points(), which follows relative moves and arcs as rr() draws them.
const bbox = (d) => box([{ d }]);
const BLUE = '#1F6FD1';

assert(v().peers.length === 4 && v().peers.map((r) => r.who.split(' ·')[0]).join() === 'macOS,GNOME,KDE,elementary', 'four stores read first, Apple’s from the icon the system ships, described and not drawn');
assert(markup.includes('Three of four draw a shop') && v().peers.filter((r) => /bag|shop front/.test(r.draws)).length === 3, 'and the line under them matches them');
assert(v().sketches.map((k) => k.verdict).join() === 'Goes,Goes,Stays' && sketch('parcel').checked === 'true', 'three glyphs, and the parcel is the one that stays');

// Every glyph sits on the system's blue plate, in flat colours (D76), as Apple draws its store on its system blue.
['bag', 'download', 'parcel'].forEach((key) => {
  const parts = sketch(key).parts;
  assert(parts[0].d === PLATE && parts[0].fill === BLUE, key + ': on the system’s blue plate');
  assert(parts.filter((q) => q.layer !== 'Shell').every((q) => !/url\(/.test(q.fill) && !/url\(/.test(q.stroke)), key + ': the file’s layers are flat colours');
  // A filter on a box of no height or width draws nothing: a flat line with a shadow would vanish.
  parts.filter((q) => q.filter !== 'none' && q.d).forEach((q) => { const b = bbox(q.d); assert(b.x1 > b.x0 && b.y1 > b.y0, key + ' · ' + q.part + ': a part with a shadow has height and width, or it would not be drawn'); });
});
assert(read('Controls.dc.html').includes(BLUE), 'the plate is the system’s accent, the blue of the window controls, as Apple’s store is its system blue');

// The parcel, seen from the front as every icon is (D91): a lid over the box, and the tape down from the lid onto the box.
const parts = sketch('parcel').parts, face = (n) => parts.find((q) => q.part === n);
const lid = bbox(face('Lid').d), body = bbox(face('Box').d), tape = bbox(face('Tape').d);
assert(['Box', 'Lid', 'Tape'].every((n) => !/[LlCcQqSsTt]/.test(face(n).d)), 'every edge level or upright: no slanted edge, so no perspective');
assert(lid.x0 < body.x0 && lid.x1 > body.x1 && lid.y0 < body.y0 && lid.y1 > body.y0, 'the lid wider than the box, over its top');
assert([lid, body, tape].every((b) => b.x0 >= 8 && b.y0 >= 8 && b.x1 <= 56 && b.y1 <= 56), 'inside the square keyline');
assert(Math.abs((lid.x0 + lid.x1) / 2 - 32) < 0.01 && Math.abs((body.x0 + body.x1) / 2 - 32) < 0.01 && Math.abs((tape.x0 + tape.x1) / 2 - 32) < 0.01 && Math.abs((lid.y0 + body.y1) / 2 - 32) <= 0.5, 'centred on the plate');
assert(tape.y0 === lid.y0 && tape.y1 > lid.y1 && tape.y1 < body.y1 - 10, 'the tape runs from the top of the lid onto the box and stops: a parcel’s tape, not a present’s ribbon');
const L = (h) => { const rgb = [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16) / 255).map((x) => x <= 0.03928 ? x / 12.92 : Math.pow((x + 0.055) / 1.055, 2.4)); return 0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2]; };
assert(L(face('Lid').fill) > L(face('Box').fill), 'the lid lighter than the box under it');
assert(face('Lid').filter !== 'none' && face('Box').filter !== 'none' && face('Tape').filter === 'none', 'the box and its lid are an object and lift; the tape is a mark on them and lies flat (D91)');

// Contrast: the box and its lid on the plate, and the tape on the lid, in default and dark.
v().looks.filter((l) => l.name === 'Default' || l.name === 'Dark').forEach((l) => {
  const plate = l.parts[0].fill, f = (n) => l.parts.find((q) => q.part === n);
  ['Box', 'Lid'].forEach((n) => assert(ratio(f(n).fill, plate) >= 3, l.name + ' · ' + n + ': ' + ratio(f(n).fill, plate).toFixed(1) + ' : 1 on the plate'));
  assert(ratio(f('Tape').fill, f('Lid').fill) >= 3, l.name + ' · the tape: ' + ratio(f('Tape').fill, f('Lid').fill).toFixed(1) + ' : 1 on the lid');
});

// Layers and appearances.
assert(v().layers.map((l) => l.name).join() === 'Background,Foreground 1,Foreground 2,Shell: light, rim, shadow', 'a background, the box, the tape, and what the shell adds');
assert(v().layers.reduce((n, l) => n + l.parts.length, 0) === v().selParts.length, 'every part is in one layer');
assert(v().rows.map((r) => r.part).join() === 'Plate,Box,Lid,Tape', 'one row a kind of part');
assert(v().rows.slice(1, 3).every((r) => /^\d+\.\d : 1 on the plate$/.test(r.against)) && /^\d+\.\d : 1 on the lid$/.test(v().rows[3].against) && parseFloat(v().rows[3].against) >= 3, 'each measured on what it sits on: the box on the plate, the tape on the lid');
assert(/inside the square keyline/.test(v().fitSays) && /then the box and its lid, then the tape/.test(v().fitSays), 'the board says what the glyph covers and what its layers are');
sketch('bag').pick();
assert(/then the bag;/.test(v().fitSays), 'and says it for the glyph picked');
sketch('parcel').pick();
assert(v().looks.map((l) => l.name).join() === 'Default,Dark,Clear,Tinted', 'four appearances, as Apple’s');
const shape = (ps) => ps.map((q) => q.d).join('|');
assert(v().looks.every((l) => shape(l.parts) === shape(v().selParts)), 'the same layers in every appearance: only their colours change');
assert(v().looks.find((l) => l.name === 'Tinted').parts.find((q) => q.part === 'Lid').fill === '#66A9EA', 'tinted draws the lid in the accent');
assert(/^rgba\(255,255,255,/.test(v().looks.find((l) => l.name === 'Clear').parts[0].fill), 'clear puts it on glass');

// The dock and the checks.
assert(v().dock.map((a) => a.name).join() === 'Software,Acervo,Calculator,Calendar,Clock,Settings,Monitor,Terminal,Text Editor,Images' && v().dock.every((a) => a.parts[0].d === PLATE), 'the dock: Software beside the other nine app icons, each a plate');
sketch('download').pick();
assert(shape(v().dock[0].parts) === shape(sketch('download').parts) && c.state.status.includes('goes'), 'the dock shows the glyph picked, and the status says a glyph that goes is shown for comparison');
sketch('parcel').pick();
const check = (id) => { v().checks.find((o) => o.id === 'is-check-' + id).pick(); return v().iconFilter; };
assert(check('squint').includes('blur(') && check('grey') === 'filter:grayscale(1)' && check('deutan') === 'filter:url(#deutan)' && check('none') === '', 'squint, greyscale, colour-blind, or none');
assert(!v().groundStyle.includes('filter') && (markup.match(/style="\{\{iconFilter\}\}"/g) || []).length === 2, 'only the icons take the filter: the ramp and the dock, never the ground');
const ids = new Set([...markup.matchAll(/ id="([\w-]+)"/g)].map((m) => m[1]));
const urls = new Set([...load('IconSoftware.dc.html').matchAll(/url\(#([\w-]+)\)/g)].map((m) => m[1]));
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

assert(markup.includes('Proposed as D88') && /D88<\/th>[\s\S]*?taped parcel seen from the front[\s\S]*?Board 65/.test(read('Theory.dc.html')), 'D88 is proposed on the board and logged on board 05');
if (!BATCHED) require('child_process').execFileSync(process.execPath, [__filename], { env: Object.assign({}, process.env, { BATCHED: '1' }), stdio: 'inherit' });
if (!BATCHED) console.log('ALL PASS');
