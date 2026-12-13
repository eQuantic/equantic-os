const fs = require('fs');
const src = fs.readFileSync(require('path').join(__dirname, '..', 'project', 'Acervo.dc.html'), 'utf8').match(/<script type="text\/x-dc"[^>]*>([\s\S]*?)<\/script>/)[1];
class DCLogic { constructor(p) { this.props = p; } setState(u) { this.state = Object.assign({}, this.state, u); } }
const Component = new Function('DCLogic', 'setTimeout', 'clearTimeout', src + '\nreturn Component;')(DCLogic, () => 1, () => {});
const assert = (c, m) => { if (!c) { console.error('FAIL:', m); process.exit(1); } console.log('ok -', m); };
const c = new Component({ now: '2026-12-13T16:00:00' });
let v = c.renderVals();
assert(v.viewTitle === 'Timeline' && v.groups.map((g) => g.title).join('|') === 'Today|Yesterday|Earlier this week|Earlier', 'timeline groups: Today, Yesterday, Earlier this week, Earlier');
assert(v.groups[0].context === '4 files · mostly in Projects › equantic-os', 'today’s context: ' + v.groups[0].context);
assert(v.groups[0].files[0].name === 'window-chrome-notes.md' && v.groups[0].files[0].sub === 'Today 15:48', 'newest first, with time: ' + v.groups[0].files[0].sub);
// collections without copies
const pickByName = (name) => { const all = c.renderVals(); const pool = all.isGrid ? all.groups.flatMap((g) => g.files) : all.rows; pool.find((f) => f.name === name).pick(); };
pickByName('Boarding pass OPO.pdf'); v = c.renderVals();
assert(v.selWhere.startsWith('Lives in Downloads') && v.selCols.find((x) => x.name === 'Trip to Porto').on === 'true', 'inspector: lives in Downloads, in Trip to Porto');
v.selCols.find((x) => x.name === 'Taxes 2026').toggle();
c.setState({ view: 'col:tax' }); v = c.renderVals();
assert(v.groups[0].files.some((f) => f.name === 'Boarding pass OPO.pdf' && f.sub === 'in Downloads'), 'same file now also in Taxes 2026, still “in Downloads”');
c.setState({ view: 'col:trip' }); v = c.renderVals();
assert(v.groups[0].files.some((f) => f.name === 'Boarding pass OPO.pdf'), '…and still in Trip to Porto: no copy, no move');
const total = Object.keys(c.state.files).length;
assert(total === 14, 'still 14 files in total');
// versions
c.setState({ view: 'place:projects' }); pickByName('glass-tokens.json'); v = c.renderVals();
assert(v.selVersions.length === 3 && v.selVersions[0].isCurrent, 'three versions, latest current');
v.selVersions[1].restore(); v = c.renderVals();
assert(c.state.files.f2.ver === 1 && v.selVersions[1].isCurrent && v.journalCount === '2', 'restore makes the older version current and is journalled');
assert(v.noVersions === false, 'json has versions');
pickByName('base.img'); assert(c.renderVals().noVersions === true, 'disk image has no snapshots, said in words');
// rename
pickByName('forge-build.log');
c.setState({ draft: 'forge-build-2026-12-12.log' }); c.renderVals().onDraftKey({ key: 'Enter', preventDefault() {} });
assert(c.state.files.f5.name === 'forge-build-2026-12-12.log', 'rename with Enter');
// trash + toast + undo last
const press = (k, extra) => c.renderVals().onKey(Object.assign({ key: k, target: { tagName: 'SECTION' }, currentTarget: { querySelector: () => null }, preventDefault() {} }, extra || {}));
press('Delete'); v = c.renderVals();
assert(c.state.files.f5.trashed && v.showToast && v.toastText.startsWith('Moved “forge-build-2026-12-12.log” to Trash'), 'Delete moves to Trash with an Undo toast');
assert(v.nav.find((n) => n.name === 'Trash').count === '1', 'Trash count 1');
press('z', { ctrlKey: true });
assert(!c.state.files.f5.trashed, 'Ctrl Z puts it back');
// undo an older entry out of order: the restore
const restoreJ = c.state.journal.find((j) => j.op === 'restore');
c.undo(restoreJ.id);
assert(c.state.files.f2.ver === 0, 'undoing the older restore entry alone brings back the latest version');
assert(c.state.files.f5.name === 'forge-build-2026-12-12.log', '…without touching the later rename');
const colJ = c.state.journal.find((j) => j.op === 'col');
c.undo(colJ.id);
assert(c.state.files.f7.cols.join() === 'trip', 'undoing the collection change takes it out of Taxes 2026 only');
v = c.renderVals();
assert(v.journal.filter((j) => j.done).length === 3 && v.journalCount === '1', 'history shows 3 undone, 1 still undoable');
// trash view and put back
pickByName('forge-build-2026-12-12.log'); press('Delete');
c.setState({ view: 'trash' }); v = c.renderVals();
assert(v.isList && v.rows.length === 1, 'Trash lists the deleted file');
c.state.sel = 'f5'; v = c.renderVals();
assert(v.selPrimaryLabel === 'Put back', 'inspector offers Put back');
v.selPrimary(); assert(!c.state.files.f5.trashed && c.state.journal[0].op === 'putback', 'Put back is journalled');
// search
c.setState({ view: 'timeline', q: 'jpg' }); v = c.renderVals();
assert(v.groups.flatMap((g) => g.files).length === 2, 'search “jpg” finds the two photos');
// typing in the search box does not trash
c.setState({ q: '', sel: 'f1' }); c.renderVals().onKey({ key: 'Backspace', target: { tagName: 'INPUT' }, preventDefault() {} });
assert(!c.state.files.f1.trashed, 'Backspace while typing never deletes a file');
console.log('ALL PASS');
