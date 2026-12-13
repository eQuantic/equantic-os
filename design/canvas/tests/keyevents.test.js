const fs = require('fs');
const path = require('path');
const html = fs.readFileSync(path.join(__dirname, '..', 'project', 'KeyEvents.dc.html'), 'utf8');
const src = html.match(/<script type="text\/x-dc"[^>]*>([\s\S]*?)<\/script>/)[1];
const other = fs.readFileSync(path.join(__dirname, '..', 'project', 'KeyRemap.dc.html'), 'utf8').match(/<script type="text\/x-dc"[^>]*>([\s\S]*?)<\/script>/)[1];
class DCLogic { constructor(p) { this.props = p; } setState(u) { this.state = Object.assign({}, this.state, u); } }
const Component = new Function('DCLogic', src + '\nreturn Component;')(DCLogic);
const assert = (c, m) => { if (!c) { console.error('FAIL:', m); process.exit(1); } console.log('ok -', m); };
const engine = (s) => { const a = s.indexOf('// The rule engine.'); const z = s.indexOf('\n}\n', s.indexOf('function remap(')); return a >= 0 && z > a ? s.slice(a, z + 2) : null; };
assert(engine(src) && engine(src) === engine(other), 'Key events and Key remapping run the same rule engine, word for word');

const c = new Component({});
const v = () => c.renderVals();
let prevented = 0;
const ev = (code, t, extra) => Object.assign({ code, timeStamp: t, repeat: false, preventDefault: () => { prevented++; }, stopPropagation: () => {} }, extra || {});
const row = (i) => v().rows[i];
assert(v().rows.length === 10 && c.log.length === 10 && v().rows[2].sent[0].key === 'Ctrl Alt Shift Super T' && v().status.startsWith('Sample events'), 'it opens with sample events, newest first');
v().clear();
assert(v().empty && v().emptyText === 'No keys yet' && v().noneDown, 'Clear leaves it empty');

// Real keys from the browser.
v().onFocus();
assert(v().capTitle === 'Listening', 'focused, the capture area says it is listening');
v().onKeyDown(ev('CapsLock', 1000.4));
assert(prevented === 1, 'the key is kept in the window: the browser and the canvas do not act on it');
let r = row(0);
assert(r.pressed === '↓ Caps Lock' && r.evdev === 'KEY_CAPSLOCK · 58' && r.hid === '0x07 · 0x39', 'Caps Lock down: KEY_CAPSLOCK 58, HID 0x39');
assert(r.sent.length === 0 && r.note.startsWith('Waits: Escape if let go within 200 ms') && r.rule === 'Caps Lock tap or hold', 'a held Caps Lock waits, and the rule says so');
assert(v().downNow.map((d) => d.label).join() === 'Caps Lock', 'Caps Lock shows as down now');
v().onKeyDown(ev('CapsLock', 1050, { repeat: true }));
assert(c.log.length === 1, 'key repeats are not logged');
v().onKeyUp(ev('CapsLock', 1120));
r = row(0);
assert(r.pressed === '↑ Caps Lock' && r.sent.map((o) => o.key).join() === 'Escape' && r.time === '+120 ms', 'Escape leaves on the release, 120 ms later');
assert(v().noneDown, 'nothing is down after the release');

// The codes, against the kernel’s and the USB tables.
const codes = { KeyA: ['KEY_A · 30', '0x07 · 0x04'], KeyQ: ['KEY_Q · 16', '0x07 · 0x14'], KeyM: ['KEY_M · 50', '0x07 · 0x10'], Digit1: ['KEY_1 · 2', '0x07 · 0x1e'], Digit0: ['KEY_0 · 11', '0x07 · 0x27'], F1: ['KEY_F1 · 59', '0x07 · 0x3a'], F12: ['KEY_F12 · 88', '0x07 · 0x45'], ArrowLeft: ['KEY_LEFT · 105', '0x07 · 0x50'], MetaLeft: ['KEY_LEFTMETA · 125', '0x07 · 0xe3'], AltRight: ['KEY_RIGHTALT · 100', '0x07 · 0xe6'], Enter: ['KEY_ENTER · 28', '0x07 · 0x28'] };
let t = 2000;
Object.entries(codes).forEach(([code, [evd, hid]]) => { v().onKeyDown(ev(code, t += 300)); v().onKeyUp(ev(code, t += 50)); const x = v().rows[1]; assert(x.evdev === evd && x.hid === hid, code + ' is ' + evd + ', ' + hid); });

// Separate key events, each its own handler under React’s batching, all reach the log.
class DCLogicBatched { constructor(p) { this.props = p; this._q = null; } setState(u) { if (this._q) this._q.push(u); else this.state = Object.assign({}, this.state, u); } }
const Batched = new Function('DCLogic', src + '\nreturn Component;')(DCLogicBatched);
const act = (b, fn) => { b._q = []; fn(); const q = b._q; b._q = null; q.forEach((u) => { b.state = Object.assign({}, b.state, u); }); };
const b = new Batched({});
act(b, () => b.renderVals().clear());
['KeyH', 'KeyI'].forEach((code, i) => { act(b, () => b.renderVals().onKeyDown(ev(code, 100 + i * 40))); act(b, () => b.renderVals().onKeyUp(ev(code, 120 + i * 40))); });
assert(b.log.length === 4 && b.renderVals().rows.filter((x) => x.sent.length).map((x) => x.sent[0].key).reverse().join('') === 'HI', 'batched: fast keys all reach the log, in order');
act(b, () => b.renderVals().sims.find((s) => s.label === 'Tap Caps Lock').press());
assert(b.log.length === 6 && b.renderVals().rows[0].sent.map((o) => o.key).join() === 'Escape', 'batched: a simulated sequence lands whole');

// Simulated sequences, and history that keeps its own context.
const sim = (label) => v().sims.find((s) => s.label === label).press();
v().clear();
assert(v().empty && c.log.length === 0 && v().status === 'Cleared: the events are gone', 'Clear forgets every event');
sim('Super + C');
assert(row(2).pressed === '↓ C' && row(2).sent.map((o) => o.key).join() === 'Ctrl Shift C' && row(2).rule === 'Terminal copy and paste', 'standing in for Terminal, Super C arrives as Ctrl Shift C');
assert(row(3).note === 'Super, sent with the next key', 'Super down is held for the next key');
v().setApp({ target: { value: 'Firefox' } });
sim('Super + C');
assert(row(2).sent.map((o) => o.key).join() === 'Super C' && row(2).rule === '', 'standing in for Firefox, Super C arrives as pressed');
assert(row(6).sent.map((o) => o.key).join() === 'Ctrl Shift C', 'the earlier row keeps what Terminal got');
v().setApp({ target: { value: 'Terminal' } });
v().setDevice({ target: { value: 'Keychron K2' } });
sim('Super + C');
assert(row(2).sent.map((o) => o.key).join() === 'Alt C' && row(2).dev === 'Keychron K2' && row(3).note === 'Super is Alt, sent with the next key', 'from the Keychron, Super is Alt');
v().setDevice({ target: { value: 'Built-in keyboard' } });

// Only what rules changed.
v().clear();
sim('Type “ab”'); sim('Right Alt + T');
assert(v().rows.length === 8, 'all eight events show');
v().toggleOnly();
assert(v().rows.length === 2 && v().rows[0].sent[0].key === 'Ctrl Alt Shift Super T' && v().rows[1].note === 'Hyper, sent with the next key', 'only the Hyper rows show when filtering');
v().toggleOnly();

// The escape hatch.
v().clear();
sim('Both Shift + Escape');
assert(v().paused && row(3).note === 'Escape hatch: kept from the app, every rule paused' && row(3).sent.length === 0, 'both Shift keys and Escape: the app gets nothing and rules pause');
sim('Tap Caps Lock');
assert(row(1).sent.map((o) => o.key).join() === 'CapsLock' && row(1).rule === '' && row(0).note === 'release', 'paused, Caps Lock is Caps Lock, sent as it goes down');
v().resume();
sim('Tap Caps Lock');
assert(row(0).sent.map((o) => o.key).join() === 'Escape' && row(3).sent.map((o) => o.key).join() === 'CapsLock', 'resumed, Caps Lock is Escape again, and the paused rows stay as they were');

// One Shift let go while the other is still down keeps Shift held.
v().clear();
[['ShiftLeft', 1], ['ShiftRight', 1], ['ShiftRight', 0], ['KeyA', 1], ['KeyA', 0], ['ShiftLeft', 0]].forEach(([code, d], i) => (d ? v().onKeyDown : v().onKeyUp)(ev(code, 5000 + i * 30)));
assert(v().rows.find((x) => x.pressed === '↓ A').sent[0].key === 'Shift A', 'with Left Shift still down, A arrives as Shift A');

// The Space typed before a fast letter leaves with that letter, and a quick hold still opens the layer.
v().clear();
[['Space', 1], ['KeyB', 1], ['Space', 0], ['KeyB', 0]].forEach(([code, d], i) => (d ? v().onKeyDown : v().onKeyUp)(ev(code, 6000 + i * 30)));
assert(v().rows.find((x) => x.pressed === '↓ B').sent.map((o) => o.key).join() === 'Space,B' && v().rows.find((x) => x.pressed === '↓ Space').sent.length === 0, 'a typed Space shows on the row of the key that let it go');
v().clear();
[['Space', 1, 0], ['KeyH', 1, 100], ['KeyH', 0, 150], ['Space', 0, 300]].forEach(([code, d, dt]) => (d ? v().onKeyDown : v().onKeyUp)(ev(code, 7000 + dt)));
assert(v().rows.find((x) => x.pressed === '↓ H').sent.map((o) => o.key).join() === '←', 'H let go while Space is held is an arrow, even within 200 ms');

// A key held across a change of settings still counts.
v().clear();
v().onKeyDown(ev('CapsLock', 8000));
v().setApp({ target: { value: 'Firefox' } });
v().onKeyDown(ev('KeyC', 8100)); v().onKeyUp(ev('KeyC', 8150)); v().onKeyUp(ev('CapsLock', 8300));
assert(v().rows.find((x) => x.pressed === '↓ C').sent[0].key === 'Ctrl C', 'Caps Lock held while the settings change still makes Ctrl C');
v().setApp({ target: { value: 'Terminal' } });

// A key's state ends when it goes up, even if its rule was turned off meanwhile.
v().clear();
v().onKeyDown(ev('CapsLock', 10000));
v().setProfile({ target: { value: 'Plain' } });
v().onKeyUp(ev('CapsLock', 10400));
v().onKeyDown(ev('KeyC', 10500)); v().onKeyUp(ev('KeyC', 10550));
assert(v().rows.find((x) => x.pressed === '↓ C').sent[0].key === 'C', 'Caps Lock let go after switching to Plain leaves nothing stuck: C is C');
v().setProfile({ target: { value: 'Default' } });

// Leaving the window lets go of what is held, without sending it.
v().clear(); v().onFocus();
v().onKeyDown(ev('AltLeft', 11000));
v().onKeyDown(ev('CapsLock', 11050));
v().onBlur({ timeStamp: 11100 });
assert(v().noneDown && v().rows.filter((x) => x.note === 'Let go by the system: the window lost the keyboard').length === 2, 'leaving the window lets go of Alt and Caps Lock, marked as the system’s');
assert(v().rows.every((x) => x.sent.every((o) => o.key !== 'Escape')), 'a Caps Lock let go by the system sends no Escape');
v().onFocus();
v().onKeyDown(ev('KeyC', 11500)); v().onKeyUp(ev('KeyC', 11550));
assert(v().rows.find((x) => x.pressed === '↓ C').sent[0].key === 'C', 'back in the window, C is C: nothing held stuck');

// A swapped modifier comes up as what it went down as, even if the rules change meanwhile.
v().clear();
v().setDevice({ target: { value: 'Keychron K2' } });
v().onKeyDown(ev('AltLeft', 14000));
v().setProfile({ target: { value: 'Plain' } });
v().onKeyUp(ev('AltLeft', 14100));
v().onKeyDown(ev('KeyC', 14200)); v().onKeyUp(ev('KeyC', 14250));
assert(v().rows.find((x) => x.pressed === '↓ C').sent[0].key === 'C', 'Alt held as Super on the Keychron, let go after a profile change, leaves no Super stuck');
v().setProfile({ target: { value: 'Default' } });
v().setDevice({ target: { value: 'Built-in keyboard' } });

// The third Escape can also be the escape hatch: both take effect.
v().clear(); v().onFocus();
const tg = { blur: () => {} };
v().onKeyDown(ev('Escape', 15000, { currentTarget: tg })); v().onKeyUp(ev('Escape', 15040, { currentTarget: tg }));
v().onKeyDown(ev('Escape', 15200, { currentTarget: tg })); v().onKeyUp(ev('Escape', 15240, { currentTarget: tg }));
v().onKeyDown(ev('ShiftLeft', 15300)); v().onKeyDown(ev('ShiftRight', 15350));
v().onKeyDown(ev('Escape', 15500, { currentTarget: tg }));
assert(v().paused && !c.state.focused && c.state.status.startsWith('Both Shift keys + Escape'), 'a third Escape with both Shift keys pauses the rules and leaves');
v().resume();

// Terminal’s copy is Super C alone; other modifiers keep their meaning.
v().clear();
[['MetaLeft', 1], ['ShiftLeft', 1], ['KeyC', 1], ['KeyC', 0], ['ShiftLeft', 0], ['MetaLeft', 0]].forEach(([code, d], i) => (d ? v().onKeyDown : v().onKeyUp)(ev(code, 12000 + i * 40)));
assert(v().rows.find((x) => x.pressed === '↓ C').sent[0].key === 'Shift Super C', 'Super Shift C in Terminal stays Super Shift C');
v().clear();
[['CapsLock', 1], ['MetaLeft', 1], ['KeyC', 1], ['KeyC', 0], ['MetaLeft', 0], ['CapsLock', 0]].forEach(([code, d], i) => (d ? v().onKeyDown : v().onKeyUp)(ev(code, 13000 + i * 30)));
assert(v().rows.find((x) => x.pressed === '↓ C').sent[0].key === 'Ctrl Super C' && v().rows.every((x) => x.sent.every((o) => o.key !== 'Escape')), 'Caps Lock with Super C is Ctrl Super C, and no stray Escape');

// Escape three times leaves the capture area; nothing traps a keyboard.
v().clear(); v().onFocus();
let blurred = 0;
const tgt = { blur: () => { blurred++; } };
[0, 200, 400].forEach((dt) => { v().onKeyDown(ev('Escape', 9000 + dt, { currentTarget: tgt })); v().onKeyUp(ev('Escape', 9050 + dt, { currentTarget: tgt })); });
assert(blurred === 1 && !c.state.focused && v().capTitle === 'Click here, then press keys', 'Escape three times within a second leaves the capture area');
v().toggleCapture();
prevented = 0; v().onKeyDown(ev('Tab', 9800));
assert(prevented === 0, 'while capture is paused, Tab moves on as usual');
v().toggleCapture();

// Pausing capture, leaving the window.
const LOGN = c.log.length + 0;
v().toggleCapture();
sim('Tap Caps Lock'); v().onKeyDown(ev('KeyZ', 9000));
assert(c.log.length === LOGN && v().captureLabel === 'Resume' && v().capTitle === 'Capture paused', 'paused capture logs nothing');
v().toggleCapture();
v().onKeyDown(ev('KeyZ', 9100));
v().onBlur();
assert(v().noneDown && v().capTitle === 'Click here, then press keys', 'leaving the window forgets the keys held');

// Memory only, the last 500.
for (let i = 0; i < 300; i++) sim('Tap Caps Lock');
assert(c.log.length === 500 && v().footer.startsWith('500 of the last 500 events, in memory only'), 'it keeps the last 500 events and no more');

// The other tabs.
v().tabs.find((x) => x.label === 'Keyboards').pick();
assert(v().showKeyboards && !v().showEvents && v().keyboards.find((k) => k.name === 'Keychron K2').cond === 'when.keyboard = "Keychron K2"', 'Keyboards gives the condition for a rule');
v().tabs.find((x) => x.label === 'Apps').pick();
assert(v().apps.find((a) => a.name === 'Terminal').cond === 'when.app = "org.equantic.Terminal"', 'Apps gives the app id as a condition');
sim('Type “ab”');
assert(v().showEvents, 'a simulated key brings the Events tab back');
console.log('ALL PASS');
