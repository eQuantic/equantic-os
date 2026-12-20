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

const PLATE = 'M14 0h36a14 14 0 0 1 14 14v36a14 14 0 0 1-14 14H14A14 14 0 0 1 0 50V14A14 14 0 0 1 14 0z';
const LIGHT = '#E7ECF5', DARK = '#0E1324';
const markup = read('IconsStyle.dc.html');
const S = new Function('DCLogic', load('IconsStyle.dc.html') + '\nreturn Component;')(DCLogic);
const c = new S({});
const wrap = wrapFor(c);
const v = () => wrap(c.renderVals());
const col = (id) => v().styles.find((s) => s.title.startsWith(id + ' '));
const icon = (id, name) => col(id).icons.find((a) => a.name === name);
const ev = (key) => ({ key, preventDefault: () => {} });

assert(v().styles.map((s) => s.title.slice(0, 1)).join() === 'A,B,C', 'three styles side by side');
assert(v().styles.every((s) => s.icons.map((a) => a.name).join() === 'Acervo,Settings,Images,Pantry' && s.dock.length === 5), 'each draws the same three apps beside Pantry, and its dock adds Cloud sync');

// Every paint server and filter a part names is defined on the board.
const ids = new Set([...markup.matchAll(/ id="([\w-]+)"/g)].map((m) => m[1]));
const urls = new Set();
const collect = () => v().styles.forEach((s) => s.icons.concat(s.dock).forEach((a) => a.parts.forEach((q) => [q.fill, q.stroke, q.filter].forEach((x) => { const m = /^url\(#([\w-]+)\)$/.exec(x || ''); if (m) urls.add(m[1]); }))));
['default', 'dark', 'tinted'].forEach((look) => { c.state.look = look; collect(); });
c.state.look = 'default';
assert(urls.size >= 5 && [...urls].every((u) => ids.has(u)), 'every gradient and filter the icons name is defined on the board (' + [...urls].join(', ') + ')');
const cb = /url\(#(\w+)\)/.exec(v().checks.length && (v().checks.find((o) => o.id === 'is-check-deutan').pick(), v().iconFilter))[1];
assert(ids.has(cb), 'and so is the colour-blind filter the check applies');
v().checks[0].pick();
// A colour-vision matrix keeps a grey grey: each row of Machado et al.'s matrix sums to one.
const rows = /<feColorMatrix type="matrix" values="([^"]+)"/.exec(markup)[1].trim().split(/\s+/).map(Number);
assert(rows.length === 20 && [0, 5, 10].every((i) => Math.abs(rows[i] + rows[i + 1] + rows[i + 2] - 1) < 0.005) && rows[18] === 1, 'the deuteranopia matrix keeps greys grey and leaves alpha alone');
assert(/<filter id="deutan" color-interpolation-filters="linearRGB">/.test(markup), 'and it is applied in linear RGB, as the model is');

// The outline: one square in A and B, each app its own in C.
const ours = ['Acervo', 'Settings', 'Images'];
assert(['A', 'B'].every((id) => ours.every((n) => icon(id, n).parts[0].d === PLATE)), 'A and B sit every app on board 43’s plate');
const outlines = ours.map((n) => icon('C', n).parts[0].d);
assert(new Set(outlines).size === 3 && outlines.every((d) => d !== PLATE), 'C gives each app its own outline');
assert(ours.every((n) => icon('C', n).parts.every((q) => q.filter === 'none')), 'no C part casts a shadow outside its outline');
// The face sits above its body: the body is the face moved down.
const faces = ours.map((n) => icon('C', n).parts.filter((q) => q.layer === 'Face').length);
assert(faces.every((k) => k >= 1) && ours.every((n) => icon('C', n).parts.some((q) => q.layer === 'Body')), 'every C object has a face and a body below it');

// Contrast: a glyph on its plate, an object on what is behind it.
const glyphRatio = (id, name) => { const parts = icon(id, name).parts; const plate = parts[0].fill; const g = parts.slice(1).find((q) => solid(q.fill) && q.fill !== plate && (q.op || 1) === 1 && !q.tf); return ratio(plate, g.fill); };
['default', 'dark', 'tinted'].forEach((look) => {
  v().looks.find((o) => o.id === 'is-look-' + look).pick();
  ['A', 'B'].forEach((id) => ours.forEach((n) => { const r = glyphRatio(id, n); assert(r >= 3, look + ' ' + id + ' ' + n + ': the glyph holds 3 : 1 on its plate (' + r.toFixed(2) + ')'); }));
});
v().looks[0].pick();
ours.concat('Pantry').forEach((n) => {
  const fills = icon('C', n).parts.map((q) => q.fill).filter(solid);
  const onLight = Math.max(...fills.map((f) => ratio(f, LIGHT))), onDark = Math.max(...fills.map((f) => ratio(f, DARK)));
  assert(onLight >= 3 && onDark >= 3, 'C ' + n + ': some part holds 3 : 1 on light (' + onLight.toFixed(1) + ') and on dark (' + onDark.toFixed(1) + ')');
});

// Appearances.
const cDefault = JSON.stringify(col('C').icons.map((a) => a.parts));
v().looks.find((o) => o.id === 'is-look-dark').pick();
assert(JSON.stringify(col('C').icons.map((a) => a.parts)) === cDefault, 'dark: C needs no variant, its objects are the same');
assert(['A', 'B'].every((id) => icon(id, 'Acervo').parts[0].fill === '#1B2236'), 'while A and B take a dark plate');
assert(c.state.status.startsWith('Dark'), 'and the status says what changed');
v().looks.find((o) => o.id === 'is-look-tinted').pick();
const cT = col('C').icons;
assert(cT.every((a) => a.parts.every((q) => q.layer === 'Symbolic')), 'tinted: C draws every app’s symbolic icon, Pantry’s included');
assert(cT.every((a) => a.parts.every((q) => [q.fill, q.stroke].filter(solid).every((x) => x === '#66A9EA'))), 'in one colour, the accent');
assert(ratio('#66A9EA', '#0b1f45') >= 3, 'which holds 3 : 1 on the wallpaper');
v().grounds.find((o) => o.id === 'is-ground-light').pick();
assert(col('C').icons.every((a) => a.parts.every((q) => [q.fill, q.stroke].filter(solid).every((x) => x === '#1F6FD1'))) && ratio('#1F6FD1', LIGHT) >= 3, 'on a light background a bare symbol takes the darker accent, which holds 3 : 1 there');
assert(icon('A', 'Pantry').parts[0].d === PLATE && icon('A', 'Pantry').parts.slice(1).every((q) => q.layer === 'Symbolic'), 'A and B put Pantry’s symbolic icon on their tinted plate');
v().grounds[0].pick();
v().looks[0].pick();

// Shipped icons.
const pantry = (id) => JSON.stringify(icon(id, 'Pantry').parts);
assert(pantry('A') === pantry('B') && pantry('B') === pantry('C'), 'as shipped, Pantry is the same icon in every style');
v().thirds.find((o) => o.id === 'is-third-plate').pick();
assert(['A', 'B'].every((id) => icon(id, 'Pantry').parts[0].d === PLATE && icon(id, 'Pantry').parts.slice(1).every((q) => /scale\(\.65\)/.test(q.tf))), 'on a plate, A and B shrink it onto a grey square');
assert(icon('C', 'Pantry').parts.every((q) => !q.tf) && pantry('C') === JSON.stringify(col('C').icons[3].parts), 'C keeps it as shipped');
assert(c.state.status.includes('macOS 26'), 'and the status names where that comes from');
v().thirds[0].pick();

// Checks.
const check = (id) => { v().checks.find((o) => o.id === 'is-check-' + id).pick(); return v().iconFilter; };
assert(check('squint').includes('blur(') && check('grey').includes('grayscale(1)') && check('deutan').includes('url(#deutan)'), 'squint blurs, greyscale drops colour, colour-blind simulates deuteranopia');
assert(check('shape').endsWith('brightness(0) invert(1)'), 'shape only draws white silhouettes on a dark background');
v().grounds.find((o) => o.id === 'is-ground-light').pick();
assert(v().iconFilter.endsWith('brightness(0)'), 'and black ones on a light background');
assert(c.state.status.startsWith('Light'), 'the background says so');
check('shape');
assert(c.state.status.includes('but Pantry') && c.state.status.includes('C has an outline for each'), 'the shape check says which styles share one outline');
v().thirds.find((o) => o.id === 'is-third-plate').pick();
check('shape');
assert(c.state.status.includes('Pantry shrunk onto it'), 'and counts Pantry in once it is on a plate');
check('none');
v().thirds[0].pick();
v().grounds[0].pick();
assert(v().iconFilter === '', 'no check leaves the icons as drawn');
check('shape');
assert(!v().checkStyle.includes('filter') && (markup.match(/style="\{\{iconFilter\}\}"/g) || []).length === 3, 'a check filters the icons alone, never the highlight or the dock around them');
check('none');

// Selecting an app shows its sizes and its layers in every style.
icon('C', 'Settings').pick();
assert(v().styles.every((s) => s.ramp.map((r) => r.px).join() === '64,48,32,24,16' && s.ramp.every((r) => r.label.startsWith('Settings'))), 'picking Settings in one column shows its sizes in all three');
assert(v().styles.every((s) => s.icons.find((a) => a.name === 'Settings').selected === 'true' && s.icons.filter((a) => a.selected === 'true').length === 1), 'and marks it, alone, in every column');
assert(v().styles.map((s) => s.layers.map((l) => l.name).join('+')).join(' | ') === 'Plate+Glyph | Background+Light+Foreground | Body+Face+Detail', 'its layers: a plate and a glyph; a background, its light and a foreground; a body, a face and detail');
assert(v().styles.every((s) => s.layers.reduce((n, l) => n + l.parts.length, 0) === s.icons.find((a) => a.name === 'Settings').parts.length), 'and every part is in one layer');
assert(col('A').layerCount === '2 layers · 4 parts' && /^1 layer · /.test((v().looks[2].pick(), col('C').layerCount)), 'the count names layers and parts, in the singular when there is one');
v().looks[0].pick();
icon('A', 'Pantry').pick();
assert(v().styles.every((s) => s.layers.length === 1 && s.layers[0].name === 'As shipped'), 'Pantry has one layer: the icon it ships');

// The radio groups: one Tab stop each, the arrows move and select.
[['groundKey', 'grounds', 'is-ground-'], ['lookKey', 'looks', 'is-look-'], ['checkKey', 'checks', 'is-check-'], ['thirdKey', 'thirds', 'is-third-']].forEach(([key, list, prefix]) => {
  const n = v()[list].length;
  v()[key](ev('ArrowLeft'));
  const last = v()[list][n - 1];
  assert(last.checked === 'true' && v()[list].filter((o) => o.tab === '0').length === 1 && c.lastFocus === last.id, list + ': Left from the first wraps to the last and takes the focus there');
  v()[key](ev('ArrowRight'));
  assert(v()[list][0].checked === 'true' && c.lastFocus === prefix + v()[list][0].id.slice(prefix.length), list + ': Right wraps back to the first');
  v()[key](ev('a'));
  assert(v()[list][0].checked === 'true', list + ': other keys leave it');
});
assert(v().styles.every((s) => s.scores.length === 6 && s.scores.every((r) => ['Strong', 'Mixed', 'Weak'].includes(r.word) && r.lead === r.word + '. ')), 'every style is scored on the same six rows, in words as well as colour');
assert(col('B').badge === 'Chosen for apps' && col('C').badge.startsWith('Chosen for folders') && col('A').badge === 'Board 43 today', 'B is chosen for apps and C for folders and devices, as Apple splits them; A is what board 43 draws');

// Board 57's decisions are the ones board 56 points at, and the log on board 05 holds them.
const R = new Function('DCLogic', load('IconsStyleResearch.dc.html') + '\nreturn Component;')(DCLogic);
const rv = new R({}).renderVals();
assert(rv.decisions.map((d) => d.n).join() === 'D76,D77,D78,D79' && rv.decisions.every((d) => d.status === 'Decided' && d.statusStyle === 'color:#7ee2a8'), 'board 57 holds D76 to D79, decided');
assert(/layered plates/.test(rv.decisions[0].text) && /corner folded/.test(rv.decisions[1].text) && /objects \(style C\)/.test(rv.decisions[2].text) && /never shrunk onto a plate/.test(rv.decisions[3].text), 'in Apple’s two families: plates for apps, a folded page for documents, objects for folders and devices, shipped icons as they come');
assert(!rv.prior.some((r) => /tinted appearance draws the -symbolic|Style C follows it|C lets them stand/.test(r.takes)) && /comes from the layers/.test(rv.prior[0].takes), 'the prior art takes what the decisions say: tinted from the layers, C for folders and devices');
assert(rv.prior.some((r) => r.who.startsWith('Apple · HIG')) && /D81[\s\S]*?Apple’s design comes first/.test(read('Theory.dc.html')), 'Apple’s guidelines lead the prior art, and board 05 logs the rule as D81');
assert(/D60<\/th>[\s\S]*?Kept for apps, in layers/.test(read('IconsResearch.dc.html')) && /D76–D79[\s\S]*?Decided<\/td>/.test(read('Theory.dc.html')), 'board 45 keeps D60’s plate for apps, in layers, and board 05 logs D76 to D79 as decided');
assert(markup.includes('D76 to D79 on board 57') && read('Theory.dc.html').includes('D76–D79'), 'board 56 points at them, and board 05 logs them');
assert(rv.prior.length === 8 && rv.prior.every((r) => r.who && r.does && r.takes) && rv.theory.length === 4, 'prior art from eight sources, and four findings');

if (!BATCHED) require('child_process').execFileSync(process.execPath, [__filename], { env: Object.assign({}, process.env, { BATCHED: '1' }), stdio: 'inherit' });
if (!BATCHED) console.log('ALL PASS');
