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

// The app icons drawn as layered plates (boards 58 on) are one family (D91). Each board's dock shows the others, and every
// copy must be the icon its own board keeps (tools/sync-docks.js writes them); and the family's rules hold on them all.
const { APPS } = require('../tools/sync-docks.js');
const drawn = fs.readdirSync(path.join(__dirname, '..', 'project')).filter((f) => /^Icon[A-Z].*\.dc\.html$/.test(f)).map((f) => f.replace('.dc.html', '')).sort();
assert(drawn.length > 0 && drawn.join() === APPS.map((a) => a[1]).sort().join(), 'every icon board is in the family: ' + drawn.length + ' of them');
const boards = APPS.map(([name, b]) => { const C = new Function('DCLogic', load(b + '.dc.html') + '\nreturn Component;')(DCLogic); const v = new C({}).renderVals(); return { name, b, v, icon: v.selParts }; });
const paint = (ps) => ps.map((q) => [q.layer, q.d, q.fill, q.stroke, q.sw || 0, q.op == null ? 1 : q.op, q.filter || 'none'].join(' ')).join('|');
const own = Object.fromEntries(boards.map((x) => [x.name, x.icon]));

// Every dock: its own icon first, then the others in one order, each exactly as its own board draws it.
boards.forEach((x) => {
  const apps = x.v.dock.filter((a) => a.name !== 'Downloads');
  assert(apps.map((a) => a.name).join() === [x.name].concat(APPS.map((a) => a[0]).filter((n) => n !== x.name)).join(), x.b + ': its dock holds every app icon, itself first');
  apps.slice(1).forEach((a) => assert(paint(a.parts) === paint(own[a.name]), x.b + ': ' + a.name + ' in its dock is the icon board ' + a.name + ' keeps'));
});

// Objects lift with the shell's shadow; marks lie flat. A stroke is always a mark, so no stroke carries a shadow.
boards.forEach((x) => {
  const marks = x.icon.filter((q) => q.layer !== 'Shell' && q.fill === 'none');
  assert(marks.every((q) => (q.filter || 'none') === 'none'), x.name + ': every stroke lies flat');
  assert(x.icon.filter((q) => (q.filter || 'none') !== 'none').every((q) => q.layer.startsWith('Foreground') && q.fill !== 'none'), x.name + ': what lifts is a filled object in the foreground');
});
// One view: Software's parcel, the one icon once drawn in perspective, has no slanted edge.
assert(own.Software.filter((q) => q.layer.startsWith('Foreground')).every((q) => !/[Ll]/.test(q.d)), 'Software’s parcel seen from the front, as every other icon');

// Three weights of stroke on the 64 grid.
boards.forEach((x) => {
  const sws = [...new Set(x.icon.filter((q) => q.layer !== 'Shell' && q.stroke && q.stroke !== 'none').map((q) => q.sw))];
  assert(sws.every((w) => [4, 2.5, 1.2].includes(w)), x.name + ': strokes of 4, 2.5 and 1.2 only' + (sws.length ? ' (' + sws.join(', ') + ')' : ''));
});

// One ink, one accent, one paper. Darks are the ink, the faint ink or the screen; blues the accent, its light form, or the Calculator's operator tint, as the app paints it; light plates the paper.
const hsl = (h) => { const [r, g, b] = [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16) / 255); const mx = Math.max(r, g, b), mn = Math.min(r, g, b), l = (mx + mn) / 2, d = mx - mn; const s = d === 0 ? 0 : d / (1 - Math.abs(2 * l - 1)); let hue = 0; if (d) hue = mx === r ? 60 * (((g - b) / d) % 6) : mx === g ? 60 * ((b - r) / d + 2) : 60 * ((r - g) / d + 4); return [(hue + 360) % 360, s, l]; };
const DARKS = ['#1B2236', '#3A4256', '#0E1324'], BLUES = ['#1F6FD1', '#66A9EA', '#3F80CC'], PAPER = '#F7F8FB';
boards.forEach((x) => {
  const colours = [...new Set(x.icon.filter((q) => q.layer !== 'Shell').flatMap((q) => [q.fill, q.stroke]).filter((c) => /^#[0-9A-Fa-f]{6}$/.test(c)).map((c) => c.toUpperCase()))];
  const plate = x.icon[0].fill.toUpperCase();
  const darks = colours.filter((c) => c !== plate && lum(c) < 0.06), blues = colours.filter((c) => { const [h, s, l] = hsl(c); return h >= 200 && h <= 230 && s > 0.45 && l > 0.25 && l < 0.75; });
  assert(darks.every((c) => DARKS.includes(c)), x.name + ': its darks are the ink, the faint ink or the screen' + (darks.length ? ' (' + darks.join(', ') + ')' : ''));
  assert(blues.every((c) => BLUES.includes(c)), x.name + ': its blues are the accent or its light form' + (blues.length ? ' (' + blues.join(', ') + ')' : ''));
  assert(lum(plate) < 0.8 || plate === PAPER, x.name + ': a light plate is the paper');
});

// Nothing leaves the plate: every point of every path, a stroke's round end included, stays within 0 to 64.
boards.forEach((x) => x.icon.filter((q) => q.layer !== 'Shell' && q.d).forEach((q) => {
  const b = box([q]), r = q.stroke && q.stroke !== 'none' ? q.sw / 2 : 0;
  assert(b.x0 - r >= 0 && b.y0 - r >= 0 && b.x1 + r <= 64 && b.y1 + r <= 64, x.name + ' · ' + (q.part || q.layer) + ': inside the plate');
}));

assert(/D91<\/th>[\s\S]*?one family[\s\S]*?Boards 58 on/.test(read('Theory.dc.html')), 'the family’s rules are logged on board 05 as D91');
if (!BATCHED) console.log('ALL PASS');
