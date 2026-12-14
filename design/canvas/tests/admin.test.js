const fs = require('fs');
const src = fs.readFileSync(require('path').join(__dirname, '..', 'project', 'AdminPrompt.dc.html'), 'utf8').match(/<script type="text\/x-dc"[^>]*>([\s\S]*?)<\/script>/)[1];
class DCLogic { constructor(p) { this.props = p; } setState(u) { this.state = Object.assign({}, this.state, u); } }
const Component = new Function('DCLogic', src + '\nreturn Component;')(DCLogic);
const assert = (c, m) => { if (!c) { console.error('FAIL:', m); process.exit(1); } console.log('ok -', m); };
const c = new Component({});
const v = () => c.renderVals();
const sim = (label) => v().sims.find((s) => s.label.startsWith(label)).press();
const type = (pw) => v().setPw({ target: { value: pw } });
const key = (k) => { let prevented = false; v().onKey({ key: k, preventDefault: () => { prevented = true; } }); return prevented; };

assert(!v().asking && v().status === 'Pick a request below', 'nothing asks at first');

// A signed app asks; the system names it from its package.
sim('Software asks');
assert(v().asking && v().idName === 'Software' && v().idNote.startsWith('✓ org.equantic.Software') && v().what === 'Install 3 packages', 'Software asks, named from its signed package');
assert(v().winBusy && v().winDone === 'Waiting for an administrator…', 'the asking window waits behind the dim');
v().blockerClick();
assert(v().asking && v().status === 'The rest of the screen waits for this answer', 'clicking outside does not dismiss it');
assert(v().allowOff, 'Allow is off until something is typed');
v().toggleDetails();
assert(v().detailsText.includes('action   org.equantic.forge.install') && v().detailsText.includes('forge install ffmpeg libvpx x265'), 'Details show the exact action and command');

// Wrong passwords: said, counted, then a wait.
type('tram29'); key('Enter');
assert(v().asking && v().msg.startsWith('Wrong password · 2 tries') && v().msgRole === 'alert' && v().pw === '' && v().shake.includes('shake'), 'a wrong password shakes, empties the field and counts');
sim('Caps Lock');
type('TRAM28'); key('Enter');
assert(v().msg.startsWith('Wrong password, and Caps Lock is on · 1 try'), 'Caps Lock is named when the password is wrong');
sim('Caps Lock');
type('x'); key('Enter');
assert(v().waiting && v().msg === 'Three wrong tries: try again in 30 s' && v().placeholder === 'Wait', 'the third wrong try waits 30 s');
type('tram28'); v().allow();
assert(v().asking && !c.state.done.software, 'nothing is accepted while waiting');
const snap = JSON.parse(JSON.stringify(c.state));
sim('5 minutes pass');
assert(!v().waiting && v().msg === '', '5 minutes also end the 30 s wait, and its message');
c.state = snap;
sim('30 seconds pass');
assert(!v().waiting && v().msg === '', 'after 30 s it can be tried again');

// The right password, kept for 5 minutes.
sim('Type “tram28”');
v().toggleKeep();
assert(v().keepStr === 'true' && v().canKeep, 'a signed app can be kept for 5 minutes');
key('Enter');
assert(!v().asking && v().winDone === 'Installed: ffmpeg, libvpx and x265' && c.state.status.endsWith('kept for 5 minutes in Software'), 'the right password allows it');
assert(v().keptShown && v().keptLabel === 'Admin · 5 min', 'the top bar marks the 5 minutes');
sim('Software asks');
assert(!v().asking && v().toast.endsWith('still within 5 minutes of your password'), 'within 5 minutes Software is not asked again');
sim('Settings asks');
assert(v().asking && v().idName === 'Settings', 'another app still asks');
key('Escape');
assert(!v().asking && c.state.status === 'Settings was told no: nothing changed' && !c.state.done.clock, 'Escape cancels and nothing changes');
v().toggleKeptMenu();
assert(v().keptMenu && v().keptText.startsWith('Software can make changes as administrator without asking for 5 more minutes'), 'the mark opens what is kept');
v().endKept();
assert(!v().keptShown, 'End now ends it');
sim('Software asks');
assert(v().asking, 'after ending it, Software asks again');
v().cancel();

// Tab stays inside the prompt.
sim('Settings asks');
const el = (n) => ({ n, focused: 0, focus() { this.focused++; } });
const first = el('details'), mid = el('pw'), last = el('allow');
const box = { querySelectorAll: () => [first, mid, last] };
let stopped = 0;
v().onKey({ key: 'Tab', shiftKey: false, target: last, currentTarget: box, preventDefault: () => { stopped++; } });
assert(first.focused === 1 && stopped === 1, 'Tab past the last control comes back to the first');
v().onKey({ key: 'Tab', shiftKey: true, target: first, currentTarget: box, preventDefault: () => { stopped++; } });
assert(last.focused === 1 && stopped === 2, 'Shift Tab before the first goes to the last');
v().onKey({ key: 'Tab', shiftKey: false, target: mid, currentTarget: box, preventDefault: () => { stopped++; } });
assert(stopped === 2, 'Tab between controls moves as usual');
v().cancel();

// One prompt at a time.
sim('Settings asks');
sim('A script from Downloads asks');
assert(v().idName === 'Settings' && c.state.status === 'Steam Installer waits: Settings is being answered first', 'a second request waits instead of replacing the first');
v().cancel();

// Kept access ends by itself.
sim('Software asks'); sim('Type “tram28”'); v().toggleKeep(); v().allow();
sim('5 minutes pass');
assert(!v().keptShown, 'the access ends after 5 minutes');
sim('Software asks');
assert(v().asking, 'and Software asks again');
v().finger();
assert(!v().asking && c.state.status === 'Allowed with Ana’s fingerprint', 'the fingerprint reader allows it');

// An app nobody can vouch for.
sim('A script from Downloads asks');
assert(v().idName === 'Unverified: says it is “Steam Installer”' && v().idNote.startsWith('⚠') && v().ringColor === '#F5B83D', 'a script is unverified and ringed in amber');
assert(!v().canKeep && v().allowLabel === 'Allow anyway' && v().cancelStyle.includes('#1F6FD1'), 'it can never be kept, and Cancel is the default');
key('Enter');
assert(!v().asking && !c.state.done.script, 'Enter with nothing typed cancels an unverified request');
sim('A script from Downloads asks'); sim('Type “tram28”'); v().toggleKeep(); key('Enter');
assert(!v().asking && c.state.done.script && !v().keptShown, 'with the password it runs, and nothing is kept even if asked');

// A standard account.
sim('Signed in as Ana');
sim('Settings asks');
assert(v().whoLine.startsWith('Rui can’t do this alone'), 'a standard account asks an administrator');
key('Escape');

// React batches setState inside a handler: the wrong-password count must come from values passed along.
class DCLogicBatched { constructor(p) { this.props = p; this._q = null; } setState(u) { if (this._q) this._q.push(u); else this.state = Object.assign({}, this.state, u); } }
const Batched = new Function('DCLogic', src + '\nreturn Component;')(DCLogicBatched);
const act = (b, fn) => { b._q = []; fn(); const q = b._q; b._q = null; q.forEach((u) => { b.state = Object.assign({}, b.state, u); }); };
const b = new Batched({});
act(b, () => b.renderVals().sims[0].press());
['a', 'b', 'c'].forEach((pw) => { act(b, () => b.renderVals().setPw({ target: { value: pw } })); act(b, () => b.renderVals().allow()); });
assert(b.renderVals().waiting, 'batched: three wrong tries still wait');
act(b, () => b.renderVals().sims.find((s) => s.label === '30 seconds pass').press());
act(b, () => b.renderVals().setPw({ target: { value: 'tram28' } }));
act(b, () => b.renderVals().allow());
assert(!b.renderVals().asking && b.state.done.software, 'batched: the right password allows it');
console.log('ALL PASS');
