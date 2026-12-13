const fs = require('fs');
const src = fs.readFileSync(require('path').join(__dirname, '..', 'project', 'ShellLauncher.dc.html'), 'utf8').match(/<script type="text\/x-dc"[^>]*>([\s\S]*?)<\/script>/)[1];
class DCLogic { constructor(p) { this.props = p; } setState(u) { this.state = Object.assign({}, this.state, u); } }
const Component = new Function('DCLogic', 'setTimeout', 'clearTimeout', src + '\nreturn Component;')(DCLogic, () => 1, () => {});
const assert = (c, m) => { if (!c) { console.error('FAIL:', m); process.exit(1); } console.log('ok -', m); };
const ev = (key, mods) => Object.assign({ key, preventDefault() {}, stopPropagation() {} }, mods || {});
const c = new Component({});
const type = (q) => { c.renderVals().onInput({ target: { value: q } }); return c.renderVals(); };
const titles = (v) => [].concat(...v.groups.map((g) => g.rows.map((r) => r.title)));
const groupOf = (v, t) => (v.groups.find((g) => g.title === t) || { rows: [] }).rows.map((r) => r.title);

let v = c.renderVals();
assert(v.open && v.empty && v.grid.length === 12, 'opens on the empty state with 12 apps');
assert(v.grid[0].name === 'Acervo' && v.grid[11].name === 'Text Editor', 'grid is A to Z: Acervo first, Text Editor last');
assert(v.recent.map((r) => r.name).join('|') === 'Terminal|Acervo|README.md|image.toml', 'recent strip mixes apps and files');
c.key(ev('ArrowRight')); c.key(ev('ArrowDown'));
assert(c.state.sel === 7 && c.renderVals().grid[7].selected === 'true', 'arrows move in the grid (right, then down a row of 6)');

v = type('te');
assert(groupOf(v, 'Top hit')[0] === 'Terminal', '“te” → Terminal is the top hit (ties break A to Z)');
assert(groupOf(v, 'Apps').includes('Text Editor'), '“te” also lists Text Editor');
const flat = c.flat();
const ed = flat.findIndex((r) => r.obj && r.obj.name === 'Text Editor');
c.setState({ sel: ed }); c.key(ev('Enter'));
assert(c.state.status === 'Opened Text Editor' && !c.state.open, 'Enter opens Text Editor and closes the launcher');
c.toggle(); v = type('te');
assert(groupOf(v, 'Top hit')[0] === 'Text Editor', 'after picking it, “te” → Text Editor is the top hit (learnt)');
assert(c.renderVals().grid.length === 12 && c.gridApps()[0].name === 'Acervo', 'learning never reorders the A to Z grid');

v = type('termnal');
assert(groupOf(v, 'Top hit')[0] === 'Terminal', '“termnal” (typo) → Terminal');
v = type('finder');
assert(groupOf(v, 'Top hit')[0] === 'Acervo' && v.groups[0].rows[0].sub.includes('known elsewhere as Finder'), '“finder” → Acervo, and the row says why');
v = type('control panel');
assert(groupOf(v, 'Top hit')[0] === 'Settings' && v.groups[0].rows[0].sub.includes('Control Panel'), '“control panel” → Settings');
v = type('task manager');
assert(groupOf(v, 'Top hit')[0] === 'Monitor', '“task manager” → Monitor');

v = type('2+3*4');
assert(groupOf(v, 'Answer')[0] === '14', '2+3*4 = 14 (precedence)');
assert(!titles(v).some((t) => t.startsWith('Search Acervo')), 'a sum does not offer to search Acervo');
v = type('(1+2)/0');
assert(groupOf(v, 'Answer')[0] === 'Can’t divide by zero', 'division by zero says so');
v = type('1/3');
assert(groupOf(v, 'Answer')[0] === '0.3333333333', '1/3 = 0.3333333333');
v = type('200*15%');
assert(groupOf(v, 'Answer')[0] === '30', '200*15% = 30');
c.key(ev('Enter'));
assert(c.state.status === 'Copied 30 to the clipboard', 'Enter on an answer copies it');
c.toggle();
v = type('5 km in mi');
assert(groupOf(v, 'Answer')[0] === '3.11 mi', '5 km in mi = 3.11 mi');
v = type('100 f in c');
assert(groupOf(v, 'Answer')[0] === '37.78 °C', '100 f in c = 37.78 °C');
v = type('time in tokyo');
assert(groupOf(v, 'Answer')[0] === 'Tokyo 05:40' && v.groups[0].rows[0].sub.includes('Mon 14 Dec') && v.groups[0].rows[0].sub.includes('+9 h'), 'time in tokyo → 05:40 Mon 14 Dec, +9 h');
v = type('sao paulo time');
assert(groupOf(v, 'Answer')[0] === 'São Paulo 17:40' && v.groups[0].rows[0].sub.includes('−3 h'), '“sao paulo time” matches São Paulo without the accent');

v = type('dark');
assert(groupOf(v, 'Actions')[0] === 'Switch to light appearance' && groupOf(v, 'Settings').includes('Appearance'), '“dark” finds the action and the setting');
const act = c.flat().findIndex((r) => r.kind === 'act');
c.setState({ sel: act }); c.key(ev('Enter'));
assert(c.state.theme === 'light' && c.renderVals().sceneStyle.includes('#e9eef7'), 'running it switches the whole scene to light');
c.toggle(); v = type('dark');
assert(groupOf(v, 'Top hit')[0] === 'Switch to dark appearance', 'the action now offers the way back, as the top hit');
c.toggle(); v = type('do not disturb');
c.setState({ sel: c.flat().findIndex((r) => r.kind === 'act') }); c.key(ev('Enter'));
assert(c.state.dnd && c.renderVals().dnd, 'Turn on Do Not Disturb shows the moon in the top bar');

c.toggle(); v = type('readme');
assert(groupOf(v, 'Top hit')[0] === 'README.md', '“readme” → README.md');
c.key(ev('Enter', { ctrlKey: true }));
assert(c.state.status.startsWith('Showed README.md in Acervo'), 'Ctrl Enter shows the file in Acervo');
c.toggle(); type('eqos'); c.key(ev('Enter'));
assert(c.state.status.includes('never run'), 'Enter on the eqos script opens it, never runs it');
c.toggle(); type('budget'); c.key(ev('Enter'));
assert(c.state.status.startsWith('No app opens .ods'), 'a file with no app says so and points to Software');
c.toggle(); v = type('compositor');
assert(groupOf(v, 'Files').some((t) => t === 'main.rs'), '“compositor” finds the new compositor sources by folder');

type('');
c.key(ev('4', { ctrlKey: true })); v = c.renderVals();
assert(c.state.scope === 'act' && v.groups[0].rows.length === 11, 'Ctrl 4 lists all 11 actions');
c.key(ev('Escape'));
assert(c.state.open && c.state.scope === 'all', 'Esc first returns to All');
c.key(ev('Escape'));
assert(!c.state.open, 'Esc again closes');

c.toggle(); v = type('xyzzy');
assert(v.groups[0].title === 'No matches' && titles(v).includes('Search Acervo for “xyzzy”'), 'no matches still offers a way out');
v = type('setings');
assert(groupOf(v, 'Top hit')[0] === 'Settings', '“setings” → Settings');
v = type('calcualtor');
assert(groupOf(v, 'Top hit')[0] === 'Calculator', '“calcualtor” (swapped letters) → Calculator');
v = type('scren');
const sugg = titles(v);
assert(sugg[0] === 'Screenshot' || sugg.includes('Screenshot'), '“scren” → Screenshot');
v = type('restart');
assert(groupOf(v, 'Top hit')[0] === 'Restart' && groupOf(v, 'Actions').includes('Restart into the previous image'), '“restart” → Restart, then the previous image');
c.toggle(); type('restart into'); c.key(ev('Enter'));
assert(c.state.status.startsWith('Would ask first'), 'the previous image asks before restarting');

v = new Component({}).renderVals();
v.dock[0].press({ stopPropagation() {} });
console.log('ALL PASS');
