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
const markup = read('IconTextEditor.dc.html');
const A = new Function('DCLogic', load('IconTextEditor.dc.html') + '\nreturn Component;')(DCLogic);
const c = new A({});
const wrap = wrapFor(c);
const v = () => wrap(c.renderVals());
const ev = (key) => ({ key, preventDefault: () => {} });
const sketch = (key) => v().sketches.find((k) => k.id === 'te-sketch-' + key);
const pts = (d) => [...d.matchAll(/([MLHV])(-?[\d.]+)(?: (-?[\d.]+))?/g)].reduce((acc, m) => { const last = acc[acc.length - 1] || [0, 0]; const x = m[1] === 'V' ? last[0] : +m[2], y = m[1] === 'H' ? last[1] : m[1] === 'V' ? +m[2] : +m[3]; acc.push([x, y]); return acc; }, []);
const bbox = (d) => { const P = pts(d), xs = P.map((p) => p[0]), ys = P.map((p) => p[1]); return { x0: Math.min(...xs), x1: Math.max(...xs), y0: Math.min(...ys), y1: Math.max(...ys) }; };
const segs = (d) => d.split('M').filter(Boolean).map((x) => bbox('M' + x));

assert(v().peers.length === 4 && v().peers.map((r) => r.who.split(' ·')[0]).join() === 'macOS,GNOME,KDE,elementary', 'four editors read first, Apple’s from the icon the system ships, described and not drawn');
assert(markup.includes('Two of four draw a page') && v().peers.filter((r) => /page/.test(r.draws)).length === 2 && /ruled paper/i.test(v().peers[0].draws), 'and the line under them matches them');
assert(v().sketches.map((k) => k.verdict).join() === 'Goes,Goes,Stays' && sketch('paper').checked === 'true', 'three glyphs, and the paper and caret are the one that stays');

// Every glyph sits on the paper plate, in flat colours (D76), and is drawn in straight lines bounds() can read.
['page', 'braces', 'paper'].forEach((key) => {
  const parts = sketch(key).parts;
  assert(parts[0].d === PLATE && parts[0].fill === '#F7F8FB', key + ': on the paper plate, as Apple’s');
  assert(parts.filter((q) => q.layer !== 'Shell').every((q) => !/url\(/.test(q.fill) && !/url\(/.test(q.stroke)), key + ': the file’s layers are flat colours');
  assert(parts.filter((q) => q.layer !== 'Shell' && q.part !== 'Plate').every((q) => !/[CcQqSsTt]/.test(q.d)), key + ': straight lines only, so bounds() never meets a curve it cannot read');
  parts.filter((q) => q.filter !== 'none' && q.d).forEach((q) => { const b = bbox(q.d); assert(b.x1 > b.x0 && b.y1 > b.y0, key + ' · ' + q.part + ': a part with a shadow has height and width, or it would not be drawn'); });
});
// The page sketch is the folded page of D77, which is why it goes.
assert(/M38 10V18H46/.test(sketch('page').parts.find((q) => q.part === 'Fold').d) && /D77/.test(v().sketches[0].why), 'the page sketch is the document’s folded page, and says so');

// The paper: the rules and the margin are the background, edge to edge, and the writing sits on the rules.
const parts = sketch('paper').parts, part = (n) => parts.find((q) => q.part === n);
assert(part('Rules').layer === 'Background' && part('Margin').layer === 'Background' && part('Rules').decor && part('Margin').decor, 'the rules and the margin are the paper: background, and guides');
const rules = segs(part('Rules').d), lines = segs(part('Lines written').d), caret = bbox(part('Caret').d);
const margin = bbox(part('Margin').d), cap = part('Rules').sw / 2;
assert(rules.every((r) => r.x0 - cap >= 0 && r.x1 + cap <= 64 && r.x0 - cap < 1 && r.y0 >= 14 && r.y0 <= 50) && margin.y0 - cap >= 0 && margin.y1 + cap <= 64, 'the rules run side to side between the plate’s corners, and their round ends, like the margin’s, stay inside the plate');
assert(lines.length === 3 && lines.every((l) => rules.some((r) => r.y0 - l.y0 === 4)) && lines[2].x1 < lines[0].x1, 'three lines written, each just above a rule, the last one short');
assert(caret.x0 === caret.x1 && caret.x0 > lines[2].x1 && caret.y0 < lines[2].y0 && caret.y1 === rules.find((r) => r.y0 - lines[2].y0 === 4).y0, 'the caret stands after the last line, from above the letters down to its rule');
assert(lines.every((l) => l.x0 >= 8 && l.x1 <= 56 && l.y0 >= 8 && l.y1 <= 56) && caret.y1 <= 56, 'the writing inside the square keyline');

// Contrast: the writing and the caret on the paper, in default and dark; the rules stay faint, under the writing.
v().looks.filter((l) => l.name === 'Default' || l.name === 'Dark').forEach((l) => {
  const plate = l.parts[0].fill, f = (n) => l.parts.find((q) => q.part === n);
  ['Lines written', 'Caret'].forEach((n) => assert(ratio(f(n).stroke, plate) >= 3, l.name + ' · ' + n + ': ' + ratio(f(n).stroke, plate).toFixed(1) + ' : 1 on the paper'));
  assert(ratio(f('Rules').stroke, plate) < 2 && ratio(f('Rules').stroke, plate) < ratio(f('Lines written').stroke, plate), l.name + ' · the rules stay faint: ' + ratio(f('Rules').stroke, plate).toFixed(1) + ' : 1');
});

// Layers and appearances.
assert(v().layers.map((l) => l.name).join() === 'Background,Foreground 1,Foreground 2,Shell: light, rim, shadow', 'the paper, the writing, the caret, and what the shell adds');
assert(v().layers.reduce((n, l) => n + l.parts.length, 0) === v().selParts.length, 'every part is in one layer');
assert(v().rows.map((r) => r.part).join() === 'Plate,Rules,Margin,Lines written,Caret', 'one row a kind of part');
assert(v().rows.slice(1, 3).every((r) => /a guide$/.test(r.against)) && v().rows.slice(3).every((r) => /^\d+\.\d : 1 on the plate$/.test(r.against)), 'the guides are marked so, the writing and the caret measured on the plate');
assert(/inside the square keyline/.test(v().fitSays) && /then the rules and the margin, then the lines written, then the caret/.test(v().fitSays), 'the board says what the glyph covers and what its layers are');
sketch('braces').pick();
assert(/then the braces;/.test(v().fitSays), 'and says it for the glyph picked');
sketch('paper').pick();
assert(v().looks.map((l) => l.name).join() === 'Default,Dark,Clear,Tinted', 'four appearances, as Apple’s');
const shape = (ps) => ps.map((q) => q.d).join('|');
assert(v().looks.every((l) => shape(l.parts) === shape(v().selParts)), 'the same layers in every appearance: only their colours change');
assert(v().looks.find((l) => l.name === 'Tinted').parts.find((q) => q.part === 'Caret').stroke === '#66A9EA', 'tinted draws the caret in the accent');
assert(/^rgba\(255,255,255,/.test(v().looks.find((l) => l.name === 'Clear').parts[0].fill), 'clear puts it on glass');

// The dock and the checks.
assert(v().dock.map((a) => a.name).join() === 'Text Editor,Acervo,Calculator,Calendar,Clock,Settings,Monitor,Terminal,Software,Images' && v().dock.every((a) => a.parts[0].d === PLATE), 'the dock: Text Editor beside the other nine app icons, each a plate');
sketch('page').pick();
assert(shape(v().dock[0].parts) === shape(sketch('page').parts) && c.state.status.includes('goes'), 'the dock shows the glyph picked, and the status says a glyph that goes is shown for comparison');
sketch('paper').pick();
const check = (id) => { v().checks.find((o) => o.id === 'te-check-' + id).pick(); return v().iconFilter; };
assert(check('squint').includes('blur(') && check('grey') === 'filter:grayscale(1)' && check('deutan') === 'filter:url(#deutan)' && check('none') === '', 'squint, greyscale, colour-blind, or none');
assert(!v().groundStyle.includes('filter') && (markup.match(/style="\{\{iconFilter\}\}"/g) || []).length === 2, 'only the icons take the filter: the ramp and the dock, never the ground');
const ids = new Set([...markup.matchAll(/ id="([\w-]+)"/g)].map((m) => m[1]));
const urls = new Set([...load('IconTextEditor.dc.html').matchAll(/url\(#([\w-]+)\)/g)].map((m) => m[1]));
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

assert(markup.includes('Proposed as D89') && /D89<\/th>[\s\S]*?plate is the paper[\s\S]*?Board 66/.test(read('Theory.dc.html')), 'D89 is proposed on the board and logged on board 05');
if (!BATCHED) require('child_process').execFileSync(process.execPath, [__filename], { env: Object.assign({}, process.env, { BATCHED: '1' }), stdio: 'inherit' });
if (!BATCHED) console.log('ALL PASS');
