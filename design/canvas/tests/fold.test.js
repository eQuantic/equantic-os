const fs = require('fs');
const src = fs.readFileSync(require('path').join(__dirname, '..', 'project', 'AcervoFolder.dc.html'), 'utf8').match(/<script type="text\/x-dc"[^>]*>([\s\S]*?)<\/script>/)[1];
class DCLogic { constructor(p) { this.props = p; } setState(u) { this.state = Object.assign({}, this.state, u); } }
const Component = new Function('DCLogic', src + '\nreturn Component;')(DCLogic);
const assert = (c, m) => { if (!c) { console.error('FAIL:', m); process.exit(1); } console.log('ok -', m); };
const c = new Component({ now: '2026-12-13T16:30' });
const names = () => c.renderVals().groups.flatMap((g) => g.items.map((f) => f.name));
const items = () => c.renderVals().groups.flatMap((g) => g.items);
const ev = (o) => Object.assign({ preventDefault() {}, stopPropagation() {}, currentTarget: { closest: () => null } }, o || {});
assert(JSON.stringify(names()) === JSON.stringify(['forge', 'images', 'out', 'recipes', 'toolbox', 'CLAUDE.md', 'eqos', 'README.md']), 'grid: folders first, then files by name: ' + names().join(', '));
let v = c.renderVals();
assert(v.statusLine === '8 items · 41 GB free', 'status line counts items');
// sort by size via the list header
c.setState({ view: 'list' }); v = c.renderVals();
v.headers.find((h) => h.label === 'Size').sort();
assert(names().slice(5).join() === 'README.md,CLAUDE.md,eqos' && c.state.sortDir === -1, 'size sorts largest first: README 6.8 KB, CLAUDE 1.2 KB, eqos 1.2 KB');
c.renderVals().headers.find((h) => h.label === 'Size').sort();
assert(c.state.sortDir === 1 && c.renderVals().headers.find((h) => h.label === 'Size').ariaSort === 'ascending', 'second click flips to ascending, aria-sort follows');
// folders first off
c.setState({ foldersFirst: false, sortKey: 'name', sortDir: 1 });
assert(names()[0] === 'CLAUDE.md', 'folders-first off mixes them by name');
c.setState({ foldersFirst: true });
// group by kind
c.setState({ groupBy: 'kind' }); v = c.renderVals();
assert(v.groups.map((g) => g.title).join('|') === 'Folders|Markdown|Shell script', 'group by kind: ' + v.groups.map((g) => g.title).join('|'));
c.setState({ groupBy: 'none', view: 'grid' });
// open a folder, real recipes
items().find((f) => f.name === 'recipes').open(ev());
assert(c.state.path === '~/equantic-os/recipes' && names().length === 19, 'recipes shows all 19 recipe folders');
assert(c.renderVals().crumbs.map((x) => x.name).join(' › ') === 'Home › equantic-os › recipes', 'breadcrumb Home › equantic-os › recipes');
items().find((f) => f.name === 'linux').open(ev());
items().find((f) => f.name === 'recipe.toml').click(ev());
v = c.renderVals();
assert(v.pvOne && v.pvText.map((t) => t.l).join('|').includes('version = "7.3.8"'), 'preview shows the real linux version');
assert(v.pvFacts.find((x) => x.k === 'Size').v === '929 B', 'preview size 929 B, the real file size');
// back / forward / Alt-up
c.renderVals().goBack(); assert(c.state.path === '~/equantic-os/recipes', 'Back returns to recipes');
c.renderVals().goFwd(); assert(c.state.path === '~/equantic-os/recipes/linux', 'Forward goes to linux');
c.renderVals().onKey(ev({ key: 'ArrowUp', altKey: true, target: { tagName: 'SECTION' } }));
assert(c.state.path === '~/equantic-os/recipes', 'Alt ↑ goes up');
// columns view
items().find((f) => f.name === 'systemd').click(ev());
c.setState({ view: 'columns' }); v = c.renderVals();
assert(v.columns.length === 2 && v.columns[1].name === 'recipes', 'columns: equantic-os, recipes');
v.columns[1].items.find((f) => f.name === 'systemd').click(ev()); v = c.renderVals();
assert(v.columns.length === 3 && v.columns[2].items[0].name === 'recipe.toml', 'clicking a folder in columns opens the next column');
v.columns[2].items[0].click(ev()); v = c.renderVals();
assert(v.pvText.map((t) => t.l).join().includes('262.2'), 'file in the last column previews systemd 262.2');
// selection: shift and ctrl
c.go('~/Pictures', { root: '~/Pictures' }); c.setState({ view: 'grid' });
const pics = () => items();
pics()[0].click(ev()); pics()[3].click(ev({ shiftKey: true }));
assert(c.state.sel.length === 4, 'Shift-click selects a range of 4');
pics()[1].click(ev({ ctrlKey: true }));
assert(c.state.sel.length === 3, 'Ctrl-click takes one out');
v = c.renderVals();
assert(v.pvMany && v.pvManyTitle === '3 items', 'preview pane summarises several');
// keyboard: arrows move by grid columns
c.setState({ sel: [] }); c.renderVals().onKey(ev({ key: 'ArrowDown', target: { tagName: 'SECTION' } }));
const first = c.state.sel[0];
c.renderVals().onKey(ev({ key: 'ArrowDown', target: { tagName: 'SECTION' } }));
const cols = c.gridCols();
assert(c.flat().map((f) => f.path).indexOf(c.state.sel[0]) === Math.min(cols, 5), '↓ moves one row: ' + cols + ' columns at size 80');
c.renderVals().onSize({ target: { value: '144' } });
assert(c.gridCols() < cols, 'bigger icons, fewer columns (' + c.gridCols() + ')');
// context menu on a file
c.setState({ sel: [] });
pics().find((f) => f.name === 'Tram 28.jpg').menu(ev());
v = c.renderVals();
assert(v.menuOpen && v.menuItems.filter((m) => m.isItem).map((m) => m.label).join('|') === 'Open|Open with|Quick look|Rename|Add to collection|Versions…|Copy|Copy path|Open in Terminal|Move to Trash', 'file menu items in order, Trash last');
assert(c.state.sel.length === 1 && c.displayName(c.state.sel[0]) === 'Tram 28.jpg', 'right-click selects the file');
v.menuItems.find((m) => m.label === 'Add to collection').act(); v = c.renderVals();
assert(v.subOpen && v.subItems.map((x) => x.label).join() === 'eqos release,Taxes 2026,Trip to Porto', 'collections submenu');
v.subItems.find((x) => x.label === 'Trip to Porto').act();
assert((c.state.colsOf['~/Pictures/Tram 28.jpg'] || []).join() === 'trip' && !c.state.menu, 'added to Trip to Porto, menu closes');
assert(c.renderVals().colNav.find((x) => x.name === 'Trip to Porto').count === '3', 'collection count updates to 3');
// rename via menu
pics().find((f) => f.name === 'Tram 28.jpg').menu(ev());
c.renderVals().menuItems.find((m) => m.label === 'Rename').act();
c.renderVals().onRename({ target: { value: 'Tram 28, Graça.jpg' } });
c.renderVals().onRenameKey(ev({ key: 'Enter' }));
assert(names().includes('Tram 28, Graça.jpg'), 'rename from the menu');
// copy and paste from the background menu
pics().find((f) => f.name === 'Azulejos.jpg').menu(ev());
c.renderVals().menuItems.find((m) => m.label === 'Copy').act();
c.renderVals().bgMenu(ev()); v = c.renderVals();
assert(v.menuItems.filter((m) => m.isItem).map((m) => m.label).join('|') === 'New folder|Paste 1 item|View as|Sort by|Group by|Preview pane|Open in Terminal', 'background menu items');
v.menuItems.find((m) => m.label === 'Paste 1 item').act();
assert(names().includes('Azulejos copy.jpg'), 'paste makes “Azulejos copy.jpg”');
// sort submenu, group submenu
c.renderVals().bgMenu(ev()); c.renderVals().menuItems.find((m) => m.label === 'Sort by').act();
c.renderVals().subItems.find((x) => x.label === 'Date modified').act();
assert(c.state.sortKey === 'date' && c.state.sortDir === -1 && names()[0] === 'Azulejos copy.jpg', 'sort by date: newest first');
c.renderVals().bgMenu(ev()); c.renderVals().menuItems.find((m) => m.label === 'Group by').act();
c.renderVals().subItems.find((x) => x.label === 'Date modified').act();
assert(c.renderVals().groups.map((g) => g.title).join('|') === 'Today|Earlier this week|Earlier', 'group by date: ' + c.renderVals().groups.map((g) => g.title).join('|'));
c.setState({ groupBy: 'none' });
// new folder + rename
c.renderVals().bgMenu(ev()); c.renderVals().menuItems.find((m) => m.label === 'New folder').act();
assert(c.state.renaming && c.state.renameDraft === 'untitled folder', 'New folder starts renaming “untitled folder”');
c.renderVals().onRename({ target: { value: 'Lisbon' } }); c.renderVals().onRenameKey(ev({ key: 'Enter' }));
assert(names()[0] === 'Lisbon', 'the new folder is named Lisbon and sorts first');
// trash + undo
const before = names().length;
pics().find((f) => f.name === 'Cascais sunset.jpg').click(ev());
c.renderVals().onKey(ev({ key: 'Delete', target: { tagName: 'SECTION' } }));
assert(names().length === before - 1 && c.renderVals().showToast, 'Delete moves to Trash with an Undo toast');
c.renderVals().undoTrash();
assert(names().length === before && names().includes('Cascais sunset.jpg'), 'Undo puts it back and keeps it selected');
// views via keyboard, gallery
c.renderVals().onKey(ev({ key: '4', ctrlKey: true, target: { tagName: 'SECTION' } }));
v = c.renderVals();
assert(c.state.view === 'gallery' && v.galleryName === 'Cascais sunset.jpg', 'Ctrl 4 opens Gallery on the selected file');
// typing in rename never triggers Delete
c.setState({ sel: ['~/Pictures/Azulejos.jpg'] });
c.renderVals().onKey(ev({ key: 'Delete', target: { tagName: 'INPUT' } }));
assert(!c.state.trashed['~/Pictures/Azulejos.jpg'], 'keys typed in a field never trash files');
// empty folder text
c.go('~/equantic-os/out', { root: '~/equantic-os' });
assert(c.renderVals().isEmpty && c.renderVals().emptyText.startsWith('Build output'), 'out/ explains why it is empty');
console.log('ALL PASS');
