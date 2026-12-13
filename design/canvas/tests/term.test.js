const fs = require('fs');
const src = fs.readFileSync(require('path').join(__dirname, '..', 'project', 'Terminal.dc.html'), 'utf8').match(/<script type="text\/x-dc"[^>]*>([\s\S]*?)<\/script>/)[1];
class DCLogic { constructor(p) { this.props = p; } setState(u) { this.state = Object.assign({}, this.state, u); } }
let q = [], nowT = 0;
const fakeSet = (fn, ms) => { q.push({ fn, at: nowT + ms }); return q.length; };
const fakeClear = (id) => { if (q[id - 1]) q[id - 1].fn = null; };
const flush = (ms) => { nowT += ms; q.filter((x) => x.fn && x.at <= nowT).sort((a, b) => a.at - b.at).forEach((x) => { const f = x.fn; x.fn = null; f(); }); };
const Component = new Function('DCLogic', 'setTimeout', 'clearTimeout', 'navigator', src + '\nreturn Component;')(DCLogic, fakeSet, fakeClear, {});
const assert = (c, m) => { if (!c) { console.error('FAIL:', m); process.exit(1); } console.log('ok -', m); };
const t = new Component({});
const type = (txt) => { const v = t.renderVals(); v.onInput({ target: { value: txt } }); };
const key = (k, extra) => t.renderVals().onKeyDown(Object.assign({ key: k, target: { selectionStart: t.cur().input.length }, preventDefault() {} }, extra || {}));
const last = () => t.renderVals().blocks[0];
type('ls recipes'); key('Enter');
assert(last().lines.map((l) => l.text).join(' ').includes('linux/') && last().status === '✓ exit 0 · 4 ms', 'ls recipes lists the real recipes, exit 0');
type('cat recipes/linux/recipe.toml'); key('Enter');
assert(last().lines[1].text === 'version = "7.3.8"', 'cat recipe shows linux 7.3.8');
type('cat images/base/image.toml'); key('Enter');
assert(last().lines[1].text.includes('"systemd"'), 'base image lists its packages');
type('./eqos list'); key('Enter');
assert(last().lines.length === 19 && last().lines.some((l) => l.text.startsWith('gnupg') && l.text.includes('2.5.24')), './eqos list shows all 19 recipes with versions');
type('sl'); key('Enter');
assert(last().status === '✕ exit 127 · not found' && last().lines[1].text === 'did you mean ls?', 'typo: exit 127 in words and a suggestion');
// suggestions
type('./eqos t'); let v = t.renderVals();
assert(v.ghost === 'est base', 'ghost text completes ./eqos test base');
key('Tab'); assert(t.cur().input === './eqos test base', 'Tab takes the suggestion, nothing runs yet');
assert(t.cur().blocks.length === 5, 'still 5 blocks, Tab did not run');
type('cd rec'); assert(t.renderVals().ghost === 'ipes/', 'path completion for cd rec → recipes/');
type('cd recipes'); key('Enter');
assert(t.cur().cwd === '~/equantic-os/recipes' && t.renderVals().tabs[0].title === 'recipes', 'cd moves, tab is named after the folder');
type('cd ../..'); key('Enter'); assert(t.cur().cwd === '~', 'cd ../.. goes home');
type('cd nowhere'); key('Enter'); assert(last().status === '✕ exit 1 · failed', 'cd to a missing folder fails in words');
type('cd equantic-os'); key('Enter');
// history
key('ArrowUp'); assert(t.cur().input === 'cd equantic-os', '↑ recalls the last command');
key('ArrowUp'); key('ArrowUp'); assert(t.cur().input === 'cd ../..', '↑↑↑ walks further back');
key('ArrowDown'); assert(t.cur().input === 'cd nowhere', '↓ walks forward');
// streaming boot test
type('./eqos test base'); key('Enter');
assert(last().status.startsWith('running') && t.renderVals().tabs[0].dot.includes('#F5C76B'), 'boot test runs, tab shows a running dot');
type('ls'); key('Enter'); assert(t.cur().blocks[t.cur().blocks.length - 1].cmd === './eqos test base', 'Enter while running does not start another command');
flush(5000);
assert(last().status.startsWith('✓ exit 0') && last().lines.some((l) => l.text.startsWith('PASS')), 'boot test streams to PASS and exit 0');
// stop with Ctrl C
type('./eqos test base'); key('Enter'); flush(500);
key('c', { ctrlKey: true });
assert(last().status === '■ interrupted · exit 130' && last().lines[last().lines.length - 1].text === '^C', 'Ctrl C interrupts: exit 130 in words');
flush(5000); assert(last().status === '■ interrupted · exit 130', 'no late output after the stop');
// tabs
t.renderVals().newTab(); assert(t.state.tabs.length === 2 && t.cur().cwd === '~', '+ opens a second tab at home');
type('pwd'); key('Enter'); assert(last().lines[0].text === '/home/you', 'second tab has its own folder');
t.renderVals().tabs[0].pick(); assert(t.cur().cwd === '~/equantic-os', 'first tab kept its folder');
type('exit'); key('Enter'); assert(t.state.tabs.length === 1, 'exit closes a tab when there are two');
type('exit'); key('Enter'); assert(t.state.tabs.length === 1 && last().lines[0].text.startsWith('This is the last tab'), 'the last tab stays open and says why');
key('l', { ctrlKey: true }); assert(t.cur().blocks.length === 0, 'Ctrl L clears');
console.log('ALL PASS');
