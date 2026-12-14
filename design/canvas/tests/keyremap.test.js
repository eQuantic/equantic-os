const fs = require('fs');
const src = fs.readFileSync(require('path').join(__dirname, '..', 'project', 'KeyRemap.dc.html'), 'utf8').match(/<script type="text\/x-dc"[^>]*>([\s\S]*?)<\/script>/)[1];
class DCLogic { constructor(p) { this.props = p; } setState(u) { this.state = Object.assign({}, this.state, u); } }
const Component = new Function('DCLogic', src + '\nreturn Component;')(DCLogic);
const assert = (c, m) => { if (!c) { console.error('FAIL:', m); process.exit(1); } console.log('ok -', m); };
const c = new Component({});
const v = () => c.renderVals();
const run = (label) => { v().scenarios.find((s) => s.label === label).run(); return v().outKeys.map((k) => k.label).join(', '); };
const rule = (name) => v().rules.find((r) => r.name.startsWith(name));

assert(v().activeCount === '5 of 7 on' && v().rules.length === 7 && v().because === 'Pick a sequence', 'Default profile: 5 of 7 rules on, nothing tried yet');
assert(v().rules.every((r) => r.checked === 'true' || r.checked === 'false'), 'every rule switch says on or off to a screen reader');

// Built-in keyboard, Terminal.
assert(run('Tap Caps Lock') === 'Escape' && v().because.includes('Caps Lock: Control when held'), 'a tapped Caps Lock sends Escape, and says which rule');
assert(run('Caps Lock + C') === 'Ctrl C', 'Caps Lock held with C sends Ctrl C');
assert(run('Hold Caps Lock alone') === '' && v().nothingOut && v().because.startsWith('Caps Lock held alone past 200 ms'), 'Caps Lock held alone sends nothing and says why');
assert(run('Space + H J K L') === '←, ↓, ↑, →', 'holding Space turns H J K L into arrows');
assert(run('Tap Space') === 'Space', 'a tapped Space is still a space');
assert(run('Fast typing: Space, B') === 'Space, B', 'fast typing keeps its order: the space comes before the B');
assert(run('Fast typing: Space, H') === 'Space, H', 'typing “ h” fast stays a space and an h, not an arrow');
assert(run('J + K together') === 'J, K', 'with J + K off, both letters pass');
assert(run('Right Alt + T') === 'Ctrl Alt Shift Super T', 'Right Alt is Hyper');
assert(run('Super + C') === 'Ctrl Shift C' && v().because.includes('Super C and Super V'), 'in Terminal, Super C copies with Ctrl Shift C');
assert(run('Alt + Tab') === 'Alt Tab' && v().because === 'No rule applies: keys pass as pressed', 'Alt Tab on the built-in keyboard passes as pressed');
assert(run('Top row, second key') === 'Brightness up', 'the built-in top row sends its symbols');

// Another app, another keyboard.
v().setApp({ target: { value: 'Firefox' } });
assert(v().outKeys.map((k) => k.label).join(', ') === 'Brightness up', 'changing the app runs the sequence again');
assert(run('Super + C') === 'Super C', 'outside Terminal, Super C passes as pressed');
v().setApp({ target: { value: 'Terminal' } });
v().setDevice({ target: { value: 'Keychron K2' } });
assert(run('Alt + Tab') === 'Super Tab' && v().because.includes('Swap Alt and Super'), 'on the Keychron, Alt and Super swap');
assert(run('Super + C') === 'Alt C', 'on the Keychron, Super C is Alt C, so Terminal’s rule does not fire');
assert(run('Top row, second key') === 'F2' && v().because.includes('F1–F12'), 'the Keychron’s top row sends F2');
v().devices.find((d) => d.name === 'Keychron K2').toggle();
assert(v().outKeys.map((k) => k.label).join(', ') === 'Brightness up' && c.state.status.endsWith('Brightness up'), 'turning the Keychron’s F-keys off runs it again: Brightness up');

// Rules on and off.
rule('J and K').toggle();
assert(v().activeCount === '6 of 7 on' && rule('J and K').checked === 'true', 'turning J + K on counts it');
assert(run('J + K together') === 'Escape' && v().because.includes('J and K together'), 'J and K within 50 ms send Escape');
assert(run('J, then K') === 'J, K', 'J then K typed at a normal pace stay letters');
rule('Hold Space').toggle();
assert(run('Fast typing: Space, B') === 'Space, B' && v().because === 'No rule applies: keys pass as pressed', 'with the Space layer off, Space is just Space');
assert(run('Space + H J K L') === 'Space, H, J, K, L', 'with the Space layer off, H J K L are letters');
assert(v().toml.includes('enabled = false') && v().toml.includes('layer = "Space"'), 'the TOML shows the selected rule, off');
rule('Hold Space').toggle();

// Profiles keep their own switches.
v().profiles.find((p) => p.label === 'Plain').pick();
assert(v().activeCount === '0 of 7 on' && run('Tap Caps Lock') === 'CapsLock', 'the Plain profile has no rules: Caps Lock is Caps Lock');
assert(v().fileName === '~/.config/equantic/keys/plain.toml', 'the Plain profile has its own file');
rule('Caps Lock').toggle();
assert(run('Tap Caps Lock') === 'Escape', 'a rule turned on in Plain works there');
v().profiles.find((p) => p.label === 'Default').pick();
assert(v().activeCount === '6 of 7 on', 'and leaves the Default profile as it was');

// The built-in keyboard can be off while the Keychron is connected.
v().toggleBuiltin();
v().setDevice({ target: { value: 'Built-in keyboard' } });
assert(run('Tap Caps Lock') === '' && v().because === 'The built-in keyboard is off while the Keychron K2 is connected', 'the built-in keyboard can be off while the Keychron is connected');
v().setDevice({ target: { value: 'Keychron K2' } });
assert(run('Tap Caps Lock') === 'Escape', 'and the Keychron still types');
v().toggleBuiltin();

// The escape hatch.
v().hatch();
assert(v().paused && v().activeCount.endsWith('paused'), 'both Shift keys and Escape pause every rule');
assert(run('Tap Caps Lock') === 'CapsLock' && v().because === 'Rules paused: keys pass as pressed', 'paused, keys pass as pressed');
v().resume();
assert(!v().paused && v().outKeys.map((k) => k.label).join(', ') === 'Escape', 'resuming runs the sequence again with the rules');

// The TOML follows the switches.
rule('Caps Lock').select();
assert(v().toml.startsWith('[[rule]]\nenabled = true') && v().toml.includes('tapped = "Escape"') && v().fileName.endsWith('default.toml'), 'the TOML shows the selected rule, on');
assert(rule('Super C').scope === 'Terminal' && TOMLHas(v, 'Super C', 'when.app = "org.equantic.Terminal"'), 'an app rule names the app by its id');
function TOMLHas(view, name, text) { rule(name).select(); return view().toml.includes(text); }

// React batches setState inside a handler: the result comes from values passed along, not read back.
class DCLogicBatched { constructor(p) { this.props = p; this._q = null; } setState(u) { if (this._q) this._q.push(u); else this.state = Object.assign({}, this.state, u); } }
const Batched = new Function('DCLogic', src + '\nreturn Component;')(DCLogicBatched);
const act = (b, fn) => { b._q = []; fn(); const q = b._q; b._q = null; q.forEach((u) => { b.state = Object.assign({}, b.state, u); }); };
const b = new Batched({});
act(b, () => b.renderVals().scenarios.find((s) => s.label === 'Tap Caps Lock').run());
act(b, () => b.renderVals().rules.find((r) => r.name.startsWith('Caps Lock')).toggle());
assert(b.state.status === 'Caps Lock: Control when held, Escape when tapped · off · Tap Caps Lock → CapsLock', 'batched: the toggle’s status names the rule and the new result');
act(b, () => b.renderVals().setDevice({ target: { value: 'Keychron K2' } }));
assert(b.state.status === 'Tap Caps Lock → CapsLock' && b.renderVals().outKeys.map((k) => k.label).join(', ') === 'CapsLock', 'batched: a changed keyboard runs the sequence again with the rule off');
console.log('ALL PASS');
