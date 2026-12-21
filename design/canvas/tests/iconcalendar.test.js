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
const markup = read('IconCalendar.dc.html');
const A = new Function('DCLogic', load('IconCalendar.dc.html') + '\nreturn Component;')(DCLogic);
const c = new A({});
const wrap = wrapFor(c);
const v = () => wrap(c.renderVals());
const ev = (key) => ({ key, preventDefault: () => {} });
const sketch = (key) => v().sketches.find((k) => k.id === 'il-sketch-' + key);
const fg = (parts) => parts.filter((q) => q.layer.startsWith('Foreground'));
// A part's box: from its path, or the box a word or number declares.
const boxOf = (parts) => { const bs = parts.map((q) => q.box ? { x0: q.box[0], y0: q.box[1], x1: q.box[2], y1: q.box[3] } : box([q])); return { x0: Math.min(...bs.map((b) => b.x0)), y0: Math.min(...bs.map((b) => b.y0)), x1: Math.max(...bs.map((b) => b.x1)), y1: Math.max(...bs.map((b) => b.y1)) }; };

assert(v().peers.length === 4 && v().peers.map((r) => r.who.split(' ·')[0]).join() === 'macOS,GNOME,KDE,elementary', 'four calendars read first, Apple’s from the icon the system ships, described and not drawn');
assert(markup.includes('All four draw a page under a band, and three draw the month as dots with today marked') && /no number/.test(v().peers[0].draws), 'and the count under them matches them: Apple’s icon carries no number');
assert(v().sketches.map((k) => k.verdict).join() === 'Goes,Goes,Stays' && sketch('month').checked === 'true', 'three glyphs, and the month with today marked is the one that stays');

// Every glyph sits on board 43's plate, its band part of the background, its glyph inside the square keyline (D76).
['date', 'planner', 'month'].forEach((key) => {
  const parts = sketch(key).parts;
  assert(parts[0].d === PLATE && parts[0].fill === '#F7F8FB' && parts[1].part === 'Band' && parts[1].layer === 'Background', key + ': a white page on board 43’s plate, its band the background');
  assert(parts.indexOf(parts.find((q) => q.part === 'Light from above')) > 1, key + ': the shell’s light lies over the band, under the glyph');
  const b = boxOf(fg(parts));
  assert(b.x0 >= 8 && b.y0 >= 8 && b.x1 <= 56 && b.y1 <= 56, key + ': its glyph inside the square keyline');
  assert(parts.filter((q) => q.layer !== 'Shell').every((q) => !/url\(/.test(q.fill) && !/url\(/.test(q.stroke)), key + ': the file’s layers are flat colours');
});

// A month of 31 days from a Thursday, weeks from Monday; one of them today.
const days = sketch('month').parts.filter((q) => q.part === 'Day' || q.part === 'Today');
assert(days.length === 31 && days.filter((q) => q.part === 'Today').length === 1, 'thirty-one days, one of them today');
const cols = [...new Set(days.map((q) => box([q]).x0 + (q.part === 'Today' ? 1.25 : 0)))].sort((a, b) => a - b);
assert(cols.length === 7, 'seven columns, a week a row');
const first = box([days[0]]);
assert(Math.abs(first.x0 - cols[3]) < 0.01, 'the 1st falls on the fourth column, a Thursday, as weeks start on Monday');
assert(days.every((q) => (q.d.match(/a1 1|a1.75 1.75/g) || []).length === 4), 'every day a rounded square (D1), never a circle');
const today = days.find((q) => q.part === 'Today');
assert(box([today]).x1 - box([today]).x0 > box([days[0]]).x1 - box([days[0]]).x0, 'today is drawn larger than the other days');
assert(!sketch('month').parts.some((q) => q.isText), 'no number and no word: true on any day, nothing to translate');

// Contrast: every part on what it sits on, and today apart from the days by lightness, in default and dark.
v().looks.filter((l) => l.name === 'Default' || l.name === 'Dark').forEach((l) => {
  const page = l.parts[0].fill, band = l.parts[1].fill;
  assert(ratio(band, page) >= 3, l.name + ': the band holds ' + ratio(band, page).toFixed(1) + ' : 1 on the page');
  const f = (n) => l.parts.find((q) => q.part === n).fill;
  assert(ratio(f('Day'), page) >= 3 && ratio(f('Today'), page) >= 3, l.name + ': days and today hold 3 : 1 on the page');
  assert(ratio(f('Today'), f('Day')) >= 2, l.name + ': today stands ' + ratio(f('Today'), f('Day')).toFixed(1) + ' : 1 apart from the other days, so it survives greyscale');
});
assert(sketch('month').parts.find((q) => q.part === 'Band').fill === '#1F6FD1' && sketch('month').parts.find((q) => q.part === 'Today').fill === '#1F6FD1' && sketch('month').parts.find((q) => q.part === 'Today').filter === 'none', 'the band and today in the system’s blue, the one accent every app icon shares, and today a mark that lies flat (D91)');

// Layers and appearances.
assert(v().layers.map((l) => l.name).join() === 'Background,Foreground 1,Shell: light, rim, shadow', 'a background (page and band), one foreground group of days, and what the shell adds');
assert(v().layers.reduce((n, l) => n + l.parts.length, 0) === v().selParts.length, 'every part is in one layer');
assert(v().rows.map((r) => r.part).join() === 'Plate,Band,Day,Today' && v().rows.slice(1).every((r) => /^\d+\.\d : 1 on the page$/.test(r.against)), 'one row a kind of part, each with its contrast on the page');
assert(/inside the square keyline/.test(v().fitSays) && /Today stands 2\.\d : 1 apart/.test(v().fitSays), 'the board says what the glyph covers and how far today stands apart');
assert(v().looks.map((l) => l.name).join() === 'Default,Dark,Clear,Tinted', 'four appearances, as Apple’s');
const shape = (parts) => parts.map((q) => q.d).join('|');
assert(v().looks.every((l) => shape(l.parts) === shape(v().selParts)), 'the same layers in every appearance: only their colours change');
assert(v().looks.find((l) => l.name === 'Tinted').parts.find((q) => q.part === 'Today').fill === '#66A9EA', 'tinted marks today in the accent');
assert(/^rgba\(255,255,255,/.test(v().looks.find((l) => l.name === 'Clear').parts[0].fill), 'clear puts it on glass');

// The date sketch shows why a number fails: it is text, a word and a number fixed in the file.
assert(sketch('date').parts.filter((q) => q.isText).map((q) => q.text).join() === 'THU,17', 'the date sketch is a weekday word and a fixed number');
assert(/isText/.test(markup) && (markup.match(/<text x="\{\{p\.x\}\}"/g) || []).length >= 5, 'and every parts loop can draw a word or a number');

// The dock and the checks.
assert(v().dock.map((a) => a.name).join() === 'Calendar,Acervo,Calculator,Clock,Settings,Monitor,Terminal,Software,Text Editor,Images' && v().dock.every((a) => a.parts[0].d === PLATE), 'the dock: Calendar beside the other nine app icons, each a plate');
sketch('planner').pick();
assert(shape(v().dock[0].parts) === shape(sketch('planner').parts) && c.state.status.includes('goes'), 'the dock shows the glyph picked, and the status says a glyph that goes is shown for comparison');
sketch('month').pick();
const check = (id) => { v().checks.find((o) => o.id === 'il-check-' + id).pick(); return v().iconFilter; };
assert(check('squint').includes('blur(') && check('grey') === 'filter:grayscale(1)' && check('deutan') === 'filter:url(#deutan)' && check('none') === '', 'squint, greyscale, colour-blind, or none');
assert(!v().groundStyle.includes('filter') && (markup.match(/style="\{\{iconFilter\}\}"/g) || []).length === 2, 'only the icons take the filter: the ramp and the dock, never the ground');
const ids = new Set([...markup.matchAll(/ id="([\w-]+)"/g)].map((m) => m[1]));
const urls = new Set([...load('IconCalendar.dc.html').matchAll(/url\(#([\w-]+)\)/g)].map((m) => m[1]));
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

assert(markup.includes('Proposed as D83') && /D83<\/th>[\s\S]*?band in the system’s blue[\s\S]*?Board 60/.test(read('Theory.dc.html')), 'D83 is proposed on the board and logged on board 05');
if (!BATCHED) require('child_process').execFileSync(process.execPath, [__filename], { env: Object.assign({}, process.env, { BATCHED: '1' }), stdio: 'inherit' });
if (!BATCHED) console.log('ALL PASS');
