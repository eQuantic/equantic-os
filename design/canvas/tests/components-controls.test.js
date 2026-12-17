const fs = require('fs');
const path = require('path');
const src = fs.readFileSync(path.join(__dirname, '..', 'project', 'ComponentsControls.dc.html'), 'utf8').match(/<script type="text\/x-dc"[^>]*>([\s\S]*?)<\/script>/)[1];
// The canvas runs on React, which batches setState inside a handler: run again with BATCHED=1, every handler batched.
const BATCHED = process.env.BATCHED === '1';
class DCLogic { constructor(p) { this.props = p; this._q = null; } setState(u) { if (this._q) this._q.push(u); else this.state = Object.assign({}, this.state, u); } }
const wrapFor = (inst) => { const wrap = (o) => typeof o === 'function' ? (...a) => { if (!BATCHED) return o(...a); inst._q = []; const r = o(...a); const q = inst._q; inst._q = null; q.forEach((u) => { inst.state = Object.assign({}, inst.state, u); }); return r; } : Array.isArray(o) ? o.map(wrap) : o && typeof o === 'object' ? Object.fromEntries(Object.entries(o).map(([k, x]) => [k, wrap(x)])) : o; return wrap; };
let timers = [];
const Component = new Function('DCLogic', 'setTimeout', 'clearTimeout', src + '\nreturn Component;')(DCLogic, (fn) => { timers.push(fn); return timers.length; }, (id) => { if (id && timers[id - 1]) timers[id - 1] = () => {}; });
const flush = () => { const t = timers; timers = []; t.forEach((f) => f()); };
const assert = (c, m) => { if (!c) { console.error('FAIL:', m); process.exit(1); } console.log(BATCHED ? 'ok - [batched]' : 'ok -', m); };
const lum = (rgb) => { const f = (c) => (c /= 255) <= 0.03928 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4); return 0.2126 * f(rgb[0]) + 0.7152 * f(rgb[1]) + 0.0722 * f(rgb[2]); };
const hex = (h) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16));
const ratio = (a, b) => { const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p); return (x + 0.05) / (y + 0.05); };
const blend = (rgba, base) => { const m = /rgba\((\d+),(\d+),(\d+),([\d.]+)\)/.exec(rgba); const a = Number(m[4]); return [1, 2, 3].map((i, k) => Number(m[i]) * a + base[k] * (1 - a)); };
const c = new Component({});
const wrap = wrapFor(c);
const v = () => wrap(c.renderVals());
const height = (style) => Number(/height:(\d+)px/.exec(style)[1]);
const radius = (style) => Number(/border-radius:([\d.]+)px/.exec(style)[1]);

// Buttons: three sizes, radius a quarter of the height, in both densities.
assert(v().buttonRows.map((r) => r.size).join() === 'Small 24,Regular 32,Large 40', 'pointer: buttons 24, 32 and 40');
assert(v().buttonRows.every((r) => r.items.every((b) => radius(b.style) === height(b.style) / 4)), 'every button’s radius is a quarter of its height');
v().densities[1].pick();
assert(v().buttonRows.map((r) => r.size).join() === 'Small 36,Regular 44,Large 52' && v().specTitle === 'Button · touch', 'touch: 36, 44 and 52, and the spec follows');
assert(v().buttonRows[0].items[0].style.includes('margin:4px 0'), 'a small touch button keeps a 44 px hit area around it');
assert(v().swTrack.includes('width:52px;height:32px'), 'the touch switch is 52 × 32');
v().densities[0].pick();

// Kinds and their contrast.
const kinds = v().buttonRows[1].items;
assert(kinds.map((b) => b.label).join() === 'Primary,Secondary,Plain,Delete,Remove', 'five kinds');
assert(kinds[0].style.includes('background:#1F6FD1;color:#fff') && ratio([255, 255, 255], hex('#1F6FD1')) >= 4.5, 'primary: white on accent-500, 4.5 : 1 or more');
assert(kinds[3].style.includes('background:#C8322B;color:#fff') && ratio([255, 255, 255], hex('#C8322B')) >= 4.5 && ratio([255, 255, 255], hex('#FF5A52')) < 4.5, 'delete: #C8322B passes where the close red fails');

// Every control edge reaches 3 : 1, dark and light.
const edgeDark = /background:(rgba\([^)]*\))/.exec(v().swOffDisabled)[1];
assert(ratio(blend(edgeDark, hex('#141A2C')), hex('#141A2C')) >= 3, 'dark: the off track reaches 3 : 1 on ink-850');
assert(v().emailStyle.includes('border:1px solid #FF8A84'), 'an invalid field takes the error colour');
v().setEmail({ target: { value: 'ana@example.org' } });
assert(v().emailStyle.includes('border:1px solid ' + edgeDark) && v().searchStyle.includes('border:1px solid ' + edgeDark), 'a valid field and the search take the switch’s edge token');
v().setEmail({ target: { value: 'ana@example' } });
v().themes[1].pick();
const edgeLight = /background:(rgba\([^)]*\))/.exec(v().swOffDisabled)[1];
assert(ratio(blend(edgeLight, [255, 255, 255]), [255, 255, 255]) >= 3, 'light: the off track reaches 3 : 1 on white');
v().themes[0].pick();

// States.
v().states.find((s) => s.label === 'Disabled').pick();
assert(v().buttonRows.every((r) => r.items.every((b) => b.disabled && b.style.includes('opacity:.4'))), 'disabled buttons are 40 % and inert');
v().states.find((s) => s.label === 'Focus').pick();
assert(kinds.length && v().buttonRows[1].items[0].style.includes('outline:2px solid #66A9EA;outline-offset:2px'), 'one focus ring, 2 px at 2 px');
v().states.find((s) => s.label === 'Rest').pick();
v().buttonRows[1].items[0].press();
assert(v().buttonRows[1].items[0].busy === 'true' && v().buttonRows[1].items[0].label === '' && v().buttonRows[1].items[0].style.includes('min-width:'), 'a busy button shows a spinner and keeps its width');
v().buttonRows[1].items[0].press();
assert(v().buttonRows[1].items[0].busy === 'true' && timers.filter((f) => f.toString() !== '() => {}').length === 1, 'pressing a busy button does nothing more');
flush();
assert(v().buttonRows[1].items[0].busy === 'false' && v().buttonRows[1].items[0].label === 'Primary', 'busy ends on its own and the label comes back');

// Switch, checkbox, radio.
v().toggleSw();
assert(v().swStr === 'false' && c.state.status.includes('at once'), 'a switch acts at once');
const mixed = v().checks.find((k) => k.aria === 'mixed');
assert(mixed && mixed.mark === '–', 'a checkbox can be mixed');
mixed.toggle();
assert(v().checks.find((k) => k.label === 'All of them').aria === 'true' && v().checks.every((k) => k.aria === 'true'), 'mixed becomes checked, and checks both it stands for');
v().checks[0].toggle();
assert(v().checks[2].aria === 'mixed', 'unchecking one makes it mixed again');
v().checks[1].toggle();
assert(v().checks[2].aria === 'false', 'and unchecking both unchecks it');
v().checks[2].toggle();
assert(v().checks.every((k) => k.aria === 'true'), 'checking it checks both');
v().radios[1].pick();
const arrow = (h, k) => h({ key: k, preventDefault: () => {} });
assert(v().radios.map((r) => r.tab).join() === '-1,0,-1', 'a radio group is one Tab stop: the checked radio');
arrow(v().radioKey, 'ArrowRight');
assert(v().radios[2].aria === 'true' && c.lastFocus === 'cc-radio-Auto', 'Right selects the next radio and the focus follows');
arrow(v().radioKey, 'ArrowDown');
assert(v().radios[0].aria === 'true', 'and wraps from the last to the first');
arrow(v().radioKey, 'ArrowUp');
arrow(v().stateKey, 'ArrowLeft');
assert(c.state.shown === 'Disabled' && c.lastFocus === 'cc-shown-Disabled', 'the toolbar groups answer the arrows too');
arrow(v().stateKey, 'ArrowRight');
arrow(v().radioKey, 'ArrowLeft');
assert(v().radios.map((r) => r.aria).join() === 'false,true,false', 'one radio at a time');

// Segmented, stepper, slider.
arrow(v().segKey, 'ArrowLeft');
assert(v().segs[2].checked === 'true' && v().segs.map((x) => x.tab).join() === '-1,-1,0', 'segments: Left from the first wraps to the last, one Tab stop');
v().segs[2].pick();
assert(v().segs[2].checked === 'true' && height(v().segs[2].style) === 28 && radius(v().segs[2].style) === 14, 'segments: 28 tall, round, inside a 32 capsule');
for (let i = 0; i < 12; i++) v().inc();
assert(v().count === '9' && v().incOff, 'the stepper stops at its maximum, and its + is disabled there');
const key = (k) => v().volKey({ key: k, preventDefault: () => {} });
key('Home'); assert(v().vol === '0', 'Home: 0');
key('ArrowRight'); key('PageUp'); assert(v().vol === '15', 'arrows by 5, Page keys by 10');
key('End'); key('ArrowUp'); assert(v().vol === '100', 'End: 100, and it stays in range');
v().volClick({ clientX: 150, currentTarget: { getBoundingClientRect: () => ({ left: 100, width: 200 }) } });
assert(v().vol === '25' && v().volText === '25 %', 'a click sets the value where it lands, and says it as text');

// Fields.
assert(v().emailInvalid === 'true' && v().emailHelp.startsWith('An email needs'), 'an invalid email says what it needs');
v().setEmail({ target: { value: 'ana@example.org' } });
assert(v().emailInvalid === 'false' && v().emailHelp === 'Used to sign your commits', 'a valid one shows its help again');
assert(v().pwType === 'password', 'a password is hidden by default');
v().toggleReveal();
assert(v().pwType === 'text' && v().revealLabel === 'Hide the password', 'Show reveals it, and the button says Hide');
v().setQ({ target: { value: 'mesa' } });
assert(v().hasQ, 'a search with text gets a clear button');
v().clearQ();
assert(!v().hasQ && v().q === '', 'clearing empties it');

// The spec panel.
v().showField();
assert(v().specTitle === 'Text field · pointer' && v().specRows.some((r) => r.k === 'Border' && r.v.includes('3.3 : 1')), 'the spec shows the field and its border contrast');
v().showRange();
assert(v().specKeys.includes('Home'), 'each spec lists its keys');
if (!BATCHED) require('child_process').execFileSync(process.execPath, [__filename], { env: Object.assign({}, process.env, { BATCHED: '1' }), stdio: 'inherit' });
if (!BATCHED) console.log('ALL PASS');
