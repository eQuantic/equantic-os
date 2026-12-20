const fs = require('fs');
const path = require('path');
const load = (f) => fs.readFileSync(path.join(__dirname, '..', 'project', f), 'utf8').match(/<script type="text\/x-dc"[^>]*>([\s\S]*?)<\/script>/)[1];
// The canvas runs on React, which batches setState inside a handler: run again with BATCHED=1, every handler batched.
const BATCHED = process.env.BATCHED === '1';
class DCLogic { constructor(p) { this.props = p; this._q = null; } setState(u) { if (this._q) this._q.push(u); else this.state = Object.assign({}, this.state, u); } }
const wrapFor = (inst) => { const wrap = (o) => typeof o === 'function' ? (...a) => { if (!BATCHED) return o(...a); inst._q = []; const r = o(...a); const q = inst._q; inst._q = null; q.forEach((u) => { inst.state = Object.assign({}, inst.state, u); }); return r; } : Array.isArray(o) ? o.map(wrap) : o && typeof o === 'object' ? Object.fromEntries(Object.entries(o).map(([k, x]) => [k, wrap(x)])) : o; return wrap; };
const assert = (c, m) => { if (!c) { console.error('FAIL:', m); process.exit(1); } console.log(BATCHED ? 'ok - [batched]' : 'ok -', m); };
const lum = (h) => { const rgb = [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16)); const f = (c) => (c /= 255) <= 0.03928 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4); return 0.2126 * f(rgb[0]) + 0.7152 * f(rgb[1]) + 0.0722 * f(rgb[2]); };
const ratio = (a, b) => { const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p); return (x + 0.05) / (y + 0.05); };

// App icons
const A = new Function('DCLogic', load('IconsApps.dc.html') + '\nreturn Component;')(DCLogic);
const a = new A({});
const wrapA = wrapFor(a);
let arrowA;
const av = () => wrapA(a.renderVals());
assert(av().apps.length === 12 && !av().apps.some((a) => /Browser/.test(a.name)), 'twelve app icons: no browser of our own, Firefox’s comes as it ships');
assert(av().apps.every((x) => x.parts[0].d.startsWith('M14 0h36a14 14') && x.parts[0].isPath), 'every icon sits on the same plate, radius 14 on 64 (22 %)');
// The glyph against its own plate: the first glyph part painted white or ink.
av().apps.forEach((x) => {
  const plate = x.parts[0].fill;
  // The glyph's colour: the first glyph part painted in a solid colour (faint rgba guides are not the glyph).
  const solid = (q) => /^#[0-9a-fA-F]{6}$/.test(q.fill) ? q.fill : /^#[0-9a-fA-F]{6}$/.test(q.stroke) ? q.stroke : null;
  const g = x.parts.slice(2).map(solid).find(Boolean);
  assert(ratio(plate, g) >= 3, x.name + ': its glyph holds 3 : 1 on its plate (' + ratio(plate, g).toFixed(2) + ')');
});
av().apps.find((x) => x.name === 'Clock').pick();
const s16 = av().sizes.find((s) => s.px === '16'), s64 = av().sizes.find((s) => s.px === '64');
assert(av().sizes.map((s) => s.px).join() === '16,24,32,48,64,128' && s16.parts.length < s64.parts.length, 'small sizes are drawn with less: the clock loses its seconds hand at 16');
av().apps.find((x) => x.name === 'Calendar').pick();
const texts = (px) => av().sizes.find((q) => q.px === px).parts.filter((q) => q.isText).map((q) => q.text).join();
assert(texts('16') === '16' && texts('64') === '16,WED', 'the calendar keeps its number at 16 and drops the weekday');
assert(av().apps.every((x) => x.parts[1].fill === 'none' && /^rgba/.test(x.parts[1].stroke)), 'every plate has an inner edge, not a painted shine');
assert(av().apps.find((x) => x.name === 'Calendar').parts[1].stroke.startsWith('rgba(14,19,36'), 'an ink edge on the light plate');
av().toggleGrid();
arrowA = (k) => av().groundKey({ key: k, preventDefault: () => {} });
arrowA('ArrowRight');
assert(av().grounds[1].checked === 'true' && av().grounds.map((g) => g.tab).join() === '-1,0,-1' && a.lastFocus === 'ia-ground-light', 'the background group moves with the arrows, one Tab stop');
arrowA('ArrowLeft');
assert(av().grid && av().gridStr === 'true', 'keylines can be shown over the large icon');
av().grounds[1].pick();
assert(av().groundStyle.includes('#e7ecf5') && av().apps[0].labelStyle === 'color:#0E1324', 'on a light background the names turn ink');
assert(av().dockStyle.includes('rgba(255,255,255,.72)') && av().dockCaption.startsWith('color:rgba(14,19,36'), 'and the dock turns light glass');
av().setFallback({ target: { value: 'Cloud sync' } });
const one = av().fallbackParts[0].fill;
av().setFallback({ target: { value: 'Cloud sync' } });
assert(av().fallbackParts[0].fill === one && av().fallbackParts.find((q) => q.isText).text === 'C', 'an app without an icon: its initial, on a colour that is the same every time');
assert(ratio(one, '#ffffff') >= 3, 'and that colour holds 3 : 1 under the letter');
const seen = new Set();
['Zed', 'Kdenlive', 'Obsidian', 'Blender', 'GIMP', 'Inkscape', 'Krita', 'Steam', 'Signal', 'Thunderbird', 'Audacity', 'Darktable', 'Shotwell', 'Lollypop', 'Foliate', 'Fractal'].forEach((n) => { av().setFallback({ target: { value: n } }); seen.add(av().fallbackParts[0].fill); });
assert(seen.size >= 6 && [...seen].every((col) => ratio(col, '#ffffff') >= 3), 'names spread over the palette (' + seen.size + ' colours), and every colour holds 3 : 1');
av().setFallback({ target: { value: 'Zed' } });
assert(av().fallbackParts.find((q) => q.isText).text === 'Z', 'another name, another letter');
av().setFallback({ target: { value: '𝔸lpha' } });
assert(av().fallbackParts.find((q) => q.isText).text === '𝔸', 'a letter outside the BMP stays whole');

// Symbols and cursors
const S = new Function('DCLogic', load('IconsSymbols.dc.html') + '\nreturn Component;')(DCLogic);
const s = new S({});
const wrapS = wrapFor(s);
const sv = () => wrapS(s.renderVals());
const total = sv().symbols.length;
assert(total >= 40 && sv().count.startsWith(total + ' of ' + total), 'at least forty symbols, all shown');
assert(sv().symbols.every((x) => /^[a-z]+(-[a-z]+)*$/.test(x.name)), 'every name is a freedesktop-style name: lower case, dash-separated');
sv().setQ({ target: { value: 'edit' } });
assert(sv().symbols.length > 5 && sv().symbols.length < total && sv().symbols.every((x) => x.name.includes('edit')), 'search filters by name');
sv().setQ({ target: { value: 'volume' } });
assert(sv().symbols.map((x) => x.name).join() === 'audio-volume-high,audio-volume-muted', 'volume: the two volume symbols');
sv().setQ({ target: { value: 'top bar' } });
assert(sv().symbols.map((x) => x.name).join() === 'audio-volume-high', 'and by what it is used for');
sv().setQ({ target: { value: 'zzz' } });
assert(sv().none && sv().symbols.length === 0, 'nothing found says what names look like');
sv().setQ({ target: { value: '' } });
sv().symbols.find((x) => x.name === 'view-more').pick();
assert(sv().origin.startsWith('A common extension') && sv().selName === 'view-more', 'an extension is marked as one');
sv().symbols.find((x) => x.name === 'edit-copy').pick();
assert(sv().origin === 'In the freedesktop Icon Naming Specification', 'a standard name is marked as standard');
sv().sizeKey({ key: 'ArrowLeft', preventDefault: () => {} });
assert(sv().px === '20' && s.lastFocus === 'is-size-20', 'the size group moves with the arrows');
sv().csizeKey({ key: 'ArrowRight', preventDefault: () => {} });
assert(sv().cpx === '48', 'and so does the cursor size');
assert(sv().cursors.every((x) => x.use.length > 0), 'every cursor says what it is for');
sv().sizes[0].pick();
assert(sv().px === '16', 'symbols at 16 px');
assert(sv().cursors.map((x) => x.name).slice(0, 4).join() === 'default,pointer,text,wait' && sv().cursors.length === 20, 'twenty cursors under their cursor-shape names');
assert(sv().cursors.every((x) => Number(x.hx) >= 0 && Number(x.hx) <= 24 && Number(x.hy) >= 0 && Number(x.hy) <= 24), 'every cursor has a hotspot inside its box');
sv().toggleHot();
assert(!sv().hot, 'hotspots can be hidden');
if (!BATCHED) require('child_process').execFileSync(process.execPath, [__filename], { env: Object.assign({}, process.env, { BATCHED: '1' }), stdio: 'inherit' });
if (!BATCHED) console.log('ALL PASS');
