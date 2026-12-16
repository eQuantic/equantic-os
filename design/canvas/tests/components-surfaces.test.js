const fs = require('fs');
const path = require('path');
const src = fs.readFileSync(path.join(__dirname, '..', 'project', 'ComponentsSurfaces.dc.html'), 'utf8').match(/<script type="text\/x-dc"[^>]*>([\s\S]*?)<\/script>/)[1];
// The canvas runs on React, which batches setState inside a handler: run again with BATCHED=1, every handler batched.
const BATCHED = process.env.BATCHED === '1';
class DCLogic { constructor(p) { this.props = p; this._q = null; } setState(u) { if (this._q) this._q.push(u); else this.state = Object.assign({}, this.state, u); } }
const wrapFor = (inst) => { const wrap = (o) => typeof o === 'function' ? (...a) => { if (!BATCHED) return o(...a); inst._q = []; const r = o(...a); const q = inst._q; inst._q = null; q.forEach((u) => { inst.state = Object.assign({}, inst.state, u); }); return r; } : Array.isArray(o) ? o.map(wrap) : o && typeof o === 'object' ? Object.fromEntries(Object.entries(o).map(([k, x]) => [k, wrap(x)])) : o; return wrap; };
let timers = [], intervals = [];
const Component = new Function('DCLogic', 'setTimeout', 'clearTimeout', 'setInterval', 'clearInterval', src + '\nreturn Component;')(DCLogic,
  (fn) => { timers.push(fn); return timers.length; }, (id) => { if (id && timers[id - 1]) timers[id - 1] = () => {}; },
  (fn) => { intervals.push(fn); return intervals.length; }, (id) => { if (id && intervals[id - 1]) intervals[id - 1] = null; });
const flush = () => { const t = timers; timers = []; t.forEach((f) => f()); };
const tickAll = () => intervals.forEach((f) => f && f());
const assert = (c, m) => { if (!c) { console.error('FAIL:', m); process.exit(1); } console.log(BATCHED ? 'ok - [batched]' : 'ok -', m); };
const c = new Component({});
const wrap = wrapFor(c);
const v = () => wrap(c.renderVals());
const key = (k) => v().menuKey({ key: k, preventDefault: () => {} });
const active = () => v().menu.filter((m) => m.item).find((m) => m.style.startsWith('background:#1F6FD1'));

assert(v().files.length === 5 && !v().menuShown, 'five files, no menu');
v().files[1].more();
assert(v().menuShown && v().menuLabel === 'Actions for Budget 2027.ods' && v().files[1].menuOpen === 'true', '⋯ opens the menu for its row');
assert(active().label === 'Open', 'the first item is active');
key('ArrowDown'); key('ArrowDown');
assert(active().label === 'Starred', 'Down skips the separator');
key('ArrowUp');
assert(active().label === 'Open with', 'Up goes back');
key('ArrowRight');
assert(v().subShown, 'Right opens the submenu');
assert(v().sub[0].style.includes('#1F6FD1') && v().activeId === 'cs-si-0', 'and its first item takes the focus');
key('ArrowDown');
assert(v().sub[1].style.includes('#1F6FD1') && v().activeId === 'cs-si-1', 'Down moves inside the submenu');
key('ArrowLeft');
assert(!v().subShown && v().menuShown && active().label === 'Open with' && v().activeId === 'cs-mi-1', 'Left closes it, back on its parent');
key('ArrowRight'); key('Escape');
assert(!v().subShown && v().menuShown, 'Escape in the submenu closes only the submenu');
key('ArrowRight'); key('ArrowDown'); key('Enter');
assert(!v().menuShown && c.state.status === 'Opened with Images', 'Return opens with the app chosen');
v().files[1].more();
v().menu.find((m) => m.label === 'Open with').hover();
assert(v().subShown && v().sub.every((x) => x.style === '') && v().activeId === 'cs-mi-1', 'the pointer opens the submenu without choosing in it');
key('ArrowUp');
assert(v().activeId === 'cs-si-2', 'then Up takes its last item');
key('Escape'); key('Escape');
assert(!v().menuShown, 'a second Escape closes the menu');
v().files[1].more();
key('r');
assert(active().label === 'Rename…', 'a letter jumps to the item that starts with it');
key('End');
assert(active().label === 'Delete for ever…' && active().style.includes('#1F6FD1'), 'End goes to the last item');
key('Home'); key('ArrowDown'); key('ArrowDown'); key('Enter');
assert(!v().menuShown && v().files[1].meta.startsWith('★'), 'Return acts: the file is starred and the menu closes');

// A disabled item stays visible and is skipped.
v().sims.find((s) => s.label === 'Go offline').press();
assert(v().offline && v().empty === false, 'offline: a banner over the list');
v().files[0].more();
const share = v().menu.find((m) => m.label === 'Share…');
assert(share && share.disabled === 'true' && share.style.includes('opacity:.4'), 'Share is dimmed, not hidden');
key('ArrowDown'); key('ArrowDown'); key('ArrowDown'); key('ArrowDown');
assert(active().label === 'Move to Trash', 'the keys skip the disabled item');
key('Escape');
assert(!v().menuShown && c.state.status.includes('focus back'), 'Escape closes and returns focus');
v().retry();

// The Trash undoes; for ever asks.
v().files[2].more(); key('End'); key('ArrowUp'); key('Enter');
assert(v().files.length === 4 && v().toastShown && v().toast === 'Lisbon trip.jpg moved to the Trash' && v().toastLeft === '8 s', 'Move to Trash asks nothing and offers Undo for 8 s');
v().undo();
assert(v().files.length === 5 && v().files[2].name === 'Lisbon trip.jpg' && !v().toastShown, 'Undo puts it back where it was');
v().files[3].more(); key('End'); key('Enter');
assert(v().dialogShown && v().dlgTitle === 'Delete “Meeting notes.md” for ever?', 'Delete for ever asks first, naming the file');
v().dlgKey({ key: 'Enter', preventDefault: () => {} });
assert(!v().dialogShown && v().files.length === 5 && c.state.status.startsWith('Return is Cancel'), 'Return is Cancel in a destructive alert');
v().files[3].more(); key('End'); key('Enter'); v().dlgDelete();
assert(v().files.length === 4 && !v().files.some((f) => f.name === 'Meeting notes.md'), 'the destructive button deletes');
v().files[0].more(); key('End'); key('ArrowUp'); key('Enter');
for (let i = 0; i < 8; i++) tickAll();
assert(!v().toastShown && v().files.length === 3, 'the toast leaves after 8 s and the file stays in the Trash');

// Tooltip, popover, tabs, empty states.
v().tipOn();
assert(!v().tipShown, 'no tooltip at once on hover');
flush();
assert(v().tipShown && v().tipId === 'tip-new' && c.state.spec === 'tooltip', 'the tooltip after 600 ms, linked to its button');
v().tipOff();
assert(!v().tipShown, 'and gone when the pointer leaves');
v().togglePop();
assert(v().popShown && v().popText.startsWith('3 items'), 'the popover tells about the folder');
v().tabs[1].pick();
assert(v().files.every((f) => f.meta.startsWith('★')), 'Starred shows starred files only');
v().tabs[2].pick();
assert(v().empty && v().emptyTitle === 'Nothing shared yet' && v().emptyButton === 'Share a file…', 'an empty tab says what belongs there');
v().tabs[0].pick();
v().sims.find((s) => s.label === 'Empty the folder').press();
assert(v().empty && v().emptyTitle === 'This folder is empty' && v().emptyButton === 'New folder', 'an empty folder offers the one action that fills it');
// Focus: into the menu, back to its ⋯, into the alert, back again.
v().sims.find((x) => x.label === 'Reset').press();
v().files[0].more();
assert(c.lastFocus === 'cs-menu', 'opening the menu puts the focus in it');
key('Escape');
assert(c.lastFocus === 'cs-more-brief', 'Escape gives it back to the row’s ⋯');
v().files[1].more(); key('End'); key('Enter');
assert(v().dialogShown && c.lastFocus === 'cs-dlg-cancel', 'the alert takes the focus, on Cancel');
v().dlgKey({ key: 'Tab', target: { id: 'cs-dlg-cancel' }, preventDefault: () => {} });
assert(v().dialogShown && c.lastFocus === 'cs-dlg-delete', 'Tab stays in the alert: Cancel to Delete for ever');
v().dlgKey({ key: 'Tab', target: { id: 'cs-dlg-delete' }, preventDefault: () => {} });
assert(c.lastFocus === 'cs-dlg-cancel', 'and back to Cancel');
v().dlgKey({ key: 'Escape', preventDefault: () => {} });
assert(!v().dialogShown && c.lastFocus === 'cs-more-budget', 'and gives it back when it closes');
// Tabs: one Tab stop, the arrows move and select.
const tabKey = (k) => v().tabKey({ key: k, preventDefault: () => {} });
assert(v().tabs.map((t) => t.tab).join() === '0,-1,-1', 'only the selected tab is a Tab stop');
tabKey('ArrowLeft');
assert(v().tabs[2].selected === 'true' && c.lastFocus === 'cs-tab-Shared', 'Left on the first tab wraps to the last, and the focus follows');
tabKey('Home'); tabKey('ArrowRight');
assert(v().tabs[1].selected === 'true', 'Home, then Right: Starred');
// On Starred the menu opens by the row as it is shown.
v().files[1].more();
assert(v().files[1].name === 'Lisbon trip.jpg' && v().menuStyle.includes('top:160px'), 'on Starred the menu opens by its shown row');
key('Escape');
// Tab or a click outside closes the menu.
v().files[0].more(); key('Tab');
assert(!v().menuShown, 'Tab closes the menu');
v().files[0].more(); key('ArrowDown'); key('ArrowRight'); key('Tab');
assert(!v().menuShown && !v().subShown, 'even with its submenu open');
v().files[0].more(); v().closeMenu();
assert(!v().menuShown, 'so does a click outside it');
// Undo puts a file back before the one that followed it, even after another deletion.
tabKey('Home');
v().files[2].more(); key('End'); key('ArrowUp'); key('Enter');
v().files[0].more(); key('End'); key('Enter'); v().dlgDelete();
v().undo();
assert(v().files.map((f) => f.name).join() === 'Budget 2027.ods,Lisbon trip.jpg,Meeting notes.md,Scan 0042.pdf', 'Undo after another deletion: back before Meeting notes');
// Reset goes back to the whole start.
v().togglePop(); v().files[3].select();
v().sims.find((x) => x.label === 'Reset').press();
assert(!v().popShown && v().files[0].selected === 'true' && v().files.length === 5 && v().specTitle === 'Menu', 'Reset closes the popover and brings back selection and spec');
// Escape hides a tooltip.
v().tipOn(); flush();
v().tipKey({ key: 'Escape' });
assert(!v().tipShown, 'Escape hides the tooltip');
if (!BATCHED) require('child_process').execFileSync(process.execPath, [__filename], { env: Object.assign({}, process.env, { BATCHED: '1' }), stdio: 'inherit' });
if (!BATCHED) console.log('ALL PASS');
