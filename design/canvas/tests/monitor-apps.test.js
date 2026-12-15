const fs = require('fs');
const src = fs.readFileSync(require('path').join(__dirname, '..', 'project', 'MonitorApps.dc.html'), 'utf8').match(/<script type="text\/x-dc"[^>]*>([\s\S]*?)<\/script>/)[1];
class DCLogic { constructor(p) { this.props = p; } setState(u) { this.state = Object.assign({}, this.state, u); } }
const Component = new Function('DCLogic', src + '\nreturn Component;')(DCLogic);
const assert = (c, m) => { if (!c) { console.error('FAIL:', m); process.exit(1); } console.log('ok -', m); };
const c = new Component({});
const v = () => c.renderVals();
const sim = (label) => v().sims.find((s) => s.label === label).press();
const tick = (n) => { for (let i = 0; i < (n || 1); i++) c.setState(c.step(c.state)); };
const apps = () => v().groups.find((g) => g.label.startsWith('Apps')).rows;
const row = (name) => [].concat(...v().groups.map((g) => g.rows)).find((r) => r.name === name);
const tab = (t) => v().tabs.find((x) => x.label === t).pick();

assert(v().groups.map((g) => g.label).join() === 'Apps · 6,System services · 6', 'apps and system services apart, one row each');
assert(v().cols.map((x) => x.label).join() === '% CPU,CPU time,Threads,Wake-ups,Waiting' && apps()[0].name === 'Firefox', 'the CPU tab sorts by % CPU, highest first');
assert([].concat(...v().groups.map((g) => g.rows)).every((r) => parseInt(r.vals[4].text, 10) <= parseInt(v().sumRight[2].v, 10)), 'no app waits more than the system does');

// Tabs change the columns and the summary.
const expect = { Memory: ['Memory', 'Physical memory'], Energy: ['Impact (est.)', 'Battery'], Disk: ['Read', 'Reads/s'], Network: ['Sent', 'Received'], GPU: ['% GPU', 'GPU'] };
Object.entries(expect).forEach(([t, [col, sum]]) => { tab(t); assert(v().cols[0].label === col && v().sumLeft[0].k === sum && v().tabs.find((x) => x.label === t).selected === 'true', t + ' tab: its columns and its summary'); });
tab('Energy');
assert(v().cols[0].label.includes('est.') && v().sumRight.find((s) => s.k === 'Per app').v === 'estimated', 'energy per app says it is an estimate');
assert(row('Music').vals[4].text === 'Yes' && v().sumRight.find((s) => s.k === 'Keeping it awake').v === 'Music', 'Music keeps the computer awake, from its inhibitor');
tab('CPU');

// The order holds while the pointer is over the table.
v().holdOrder();
const before = apps().map((r) => r.name).join();
v().sims.find((s) => s.label === 'Build in Terminal').press();
assert(apps().map((r) => r.name).join() === before, 'with the pointer over the table, a busy Terminal does not jump to the top');
v().releaseOrder();
assert(apps()[0].name === 'Terminal', 'when the pointer leaves, the table sorts again');
v().sims.find((s) => s.label === 'Build in Terminal').press();

// Sorting, searching, opening a row.
v().sortName();
assert(apps().map((r) => r.name).join() === 'Acervo,Calendar,Firefox,Music,System Monitor,Terminal' && v().nameSort === 'ascending', 'sorting by name, A to Z');
v().cols[0].pick();
assert(v().cols[0].sort === 'descending', 'back to % CPU, highest first');
v().setQuery({ target: { value: 'meet' } });
assert(v().groups.length === 1 && apps().map((r) => r.name).join() === 'Firefox', 'search finds an app by one of its processes');
v().setQuery({ target: { value: '' } });
row('Firefox').toggle();
assert(row('Firefox').open && row('Firefox').procs.length === 5 && row('Firefox').procs[1].name === 'Web Content · meet.example.org', 'a row opens to show its processes');
row('Firefox').select(); v().toggleDetails();
assert(v().detailsShown && v().dUnit === 'app-eqos-org.mozilla.firefox-4c1f.scope' && v().dFacts.find((f) => f.k === 'Using now').v === 'Camera, microphone', 'details show the unit and what the app uses now');

// A runaway tab, and efficiency mode.
sim('A tab runs away');
assert(parseFloat(row('Firefox').vals[0].text) > 300 && row('Firefox').vals[0].style.includes('#FF8A84') && v().sumRight[2].v === '22 %', 'a runaway tab: Firefox over 300 %, and work waits for the CPU');
v().toggleEff();
assert(row('Firefox').eff && parseFloat(row('Firefox').vals[0].text) < 150 && v().sumRight[2].v === '4 %' && c.state.status.includes('CPUWeight'), 'efficiency mode lowers its weight, and others wait less');
v().toggleEff(); sim('A tab runs away');

// Close and force quit.
row('Calendar').select(); v().closeSel();
assert(!row('Calendar') && c.state.status === 'Asked Calendar to close: it saved and quit', 'Close asks the app, and it goes');
sim('Acervo stops responding');
assert(row('Acervo').hung, 'Acervo is marked Not responding');
row('Acervo').select(); v().closeSel();
assert(row('Acervo') && c.state.status.includes('cannot answer a close request'), 'a stuck app cannot be closed politely');
v().forceSel();
assert(v().confirmShown && v().confirmTitle === 'Force quit Acervo?' && v().confirmText.includes('2 processes end without saving'), 'Force quit says what is lost first');
v().cancelForce();
assert(row('Acervo') && !v().confirmShown, 'cancelling ends nothing');
v().forceSel(); v().doForce();
assert(!row('Acervo') && c.state.status.startsWith('Force quit Acervo: app-eqos-org.equantic.Acervo-2b70.scope stopped'), 'Force quit ends the app’s unit');
row('Journal').select(); v().forceSel();
assert(!v().confirmShown && c.state.status.includes('administrator'), 'a system service asks for an administrator');

// A leak, pressure, and the system ending the app.
tab('Memory');
sim('Music leaks memory');
tick(9);
assert(v().sumRight.find((s) => s.k === 'Pressure').v !== 'Low', 'the leak raises memory pressure');
tick(8);
assert(!row('Music') && v().bannerShown && v().banner.startsWith('The system ended Music: memory ran out') && c.state.status.startsWith('systemd-oomd ended'), 'pressure held high: systemd-oomd ends Music, and the monitor says why');
assert(row('Firefox') && row('Terminal'), 'nothing else was touched');
v().dismissBanner();
assert(!v().bannerShown, 'the notice can be dismissed');

// The summary draws the last 60 seconds as they were: a spike starts where it started.
const d = new Component({});
const dv = () => d.renderVals();
const firstY = (pts) => Number(pts.split(' ')[1].split(',')[1]);
const lastY = (pts) => { const p = pts.split(' '); return Number(p[p.length - 2].split(',')[1]); };
dv().sims.find((s) => s.label === 'A tab runs away').press();
for (let i = 0; i < 5; i++) d.setState(d.step(d.state));
assert(d.state.samples.length === 60 && lastY(dv().graphA) < firstY(dv().graphA) - 40 && dv().graphTitle === 'CPU load · scale 0–50 %', 'the graph keeps the quiet minute and rises only where the tab ran away, on a scale that fits');

// Graph points stay inside the drawing.
const inside = (s) => s.split(' ').every((p) => { const [x, y] = p.split(',').map(Number); return x >= 0 && x <= 600 && y >= 0 && y <= 120; });
assert(inside(v().graphA) && inside(v().graphB), 'the summary graph stays inside its box');

// React batches setState inside a handler: a second's step is computed from the state given, never read back.
class DCLogicBatched { constructor(p) { this.props = p; this._q = null; } setState(u) { if (this._q) this._q.push(u); else this.state = Object.assign({}, this.state, u); } }
const Batched = new Function('DCLogic', src + '\nreturn Component;')(DCLogicBatched);
const act = (b, fn) => { b._q = []; fn(); const q = b._q; b._q = null; q.forEach((u) => { b.state = Object.assign({}, b.state, u); }); };
const b = new Batched({});
act(b, () => b.renderVals().sims.find((s) => s.label === 'Music leaks memory').press());
act(b, () => b.renderVals().sims.find((s) => s.label === '10 seconds pass').press());
act(b, () => b.renderVals().sims.find((s) => s.label === '10 seconds pass').press());
assert(b.state.gone['org.equantic.Music'] === 'oom' && b.state.t === 20, 'batched: twenty seconds pass in two clicks, and the leak ends the same way');
console.log('ALL PASS');
