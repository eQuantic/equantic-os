const fs = require('fs');
const src = fs.readFileSync(require('path').join(__dirname, '..', 'project', 'AppPermissions.dc.html'), 'utf8').match(/<script type="text\/x-dc"[^>]*>([\s\S]*?)<\/script>/)[1];
class DCLogic { constructor(p) { this.props = p; } setState(u) { this.state = Object.assign({}, this.state, u); } }
const Component = new Function('DCLogic', src + '\nreturn Component;')(DCLogic);
const assert = (c, m) => { if (!c) { console.error('FAIL:', m); process.exit(1); } console.log('ok -', m); };
const c = new Component({});
const v = () => c.renderVals();
const sim = (label) => v().sims.find((s) => s.label === label).press();
const answer = (label) => v().answers.find((a) => a.label === label).pick();
const row = (label) => v().privacy.find((p) => p.label === label);

assert(!v().asking && !v().anyInUse && v().privacy.every((p) => p.state === 'Not asked yet' && p.fresh), 'nothing asked, nothing in use');

// The camera: a preview before anything is sent.
sim('Browser asks for the camera');
assert(v().asking && v().askCamera && v().askTitle === 'Use the camera?' && v().askWho.includes('the site, as Browser says'), 'Browser asks for the camera, and the site is only what Browser says');
assert(v().answers.map((a) => a.label).join() === 'Don’t allow,Allow once,Always allow', 'three answers: no, once, always');
v().setCam({ target: { value: 'USB camera' } });
answer('Allow once');
assert(!v().asking && v().camLive && v().marks.map((m) => m.label).join() === 'Camera' && row('Browser · Camera').state === 'Once, in use now', 'allowed once: the camera is on and marked green');
assert(v().marksAria === 'In use: camera by Browser', 'the mark says who uses what');

row('Browser · Camera').reset();
assert(!c.state.inUse.camera && !v().camLive && c.state.status.startsWith('Camera stopped.'), 'resetting the camera in Settings stops it now');
sim('Browser asks for the camera'); answer('Allow once');

// The microphone, refused twice.
sim('Browser asks for the microphone');
assert(v().askMic && v().level.length === 16 && !v().askedBefore, 'the microphone shows its level');
answer('Don’t allow');
assert(row('Browser · Microphone').state === 'Not allowed · may ask once more', 'a first no lets it ask once more');
sim('Browser asks for the microphone');
assert(v().askedBefore, 'the second prompt says a second no stops the asking');
v().onKey({ key: 'Escape', preventDefault: () => {} });
assert(!v().asking && row('Browser · Microphone').state === 'Not allowed · can’t ask again', 'Escape is a no, and the second no ends the asking');
sim('Browser asks for the microphone');
assert(!v().asking && v().toast.startsWith('Browser can’t ask again'), 'a third request shows no prompt');
row('Browser · Microphone').reset();
sim('Browser asks for the microphone');
assert(v().asking && !v().askedBefore, 'Reset in Settings lets it ask again');
answer('Always allow');

// The screen: picked each time, notifications held.
sim('Browser asks to share the screen');
assert(v().askScreen && v().answers.map((a) => a.label).join() === 'Cancel,Share' && v().targets.length === 4, 'the screen is picked from four targets');
v().targets.find((t) => t.label === 'Terminal').pick();
v().toggleSound();
answer('Share');
assert(v().stageText === 'Presenting Terminal to the call' && v().marks.map((m) => m.label).join() === 'Camera,Microphone,Sharing', 'sharing Terminal, with all three marks');
sim('A message arrives'); sim('A message arrives');
assert(v().heldShown && v().held === '2 notifications held while sharing' && !v().bannerShown, 'messages wait while sharing');
v().toggleMarks();
assert(v().marksOpen && v().uses.length === 3, 'the marks open a list of what is in use');
v().uses.find((u) => u.what.startsWith('Screen')).stop();
assert(!c.state.inUse.screen && v().toast === '2 notifications held while sharing, now in the centre', 'stopping the share from the top bar lets the messages through');
sim('Browser asks to share the screen');
assert(v().askScreen, 'the screen is asked again: no app keeps it');
answer('Cancel');
sim('Browser asks to share the screen'); v().onKey({ key: 'Escape', preventDefault: () => {} });
sim('Browser asks to share the screen');
assert(v().askScreen && !c.state.noes['Browser.screen'], 'cancelling the picker twice is not a refusal: Browser can still ask');
sim('Maps asks for your location');
assert(v().askScreen && c.state.status === 'Maps waits: the screen question comes first', 'a second request waits instead of replacing the first');
answer('Cancel');

// Once ends with the use; always stays.
sim('End the call');
assert(!v().anyInUse && row('Browser · Camera').state === 'Not asked yet' && row('Browser · Microphone').state === 'Always', 'ending the call ends once, always stays');
sim('Browser asks for the microphone');
assert(!v().asking && c.state.inUse.mic && c.state.status.startsWith('Microphone allowed before, always'), 'always: the microphone starts without a prompt');
sim('Browser asks for the camera');
assert(v().asking, 'once: the camera asks again');
answer('Don’t allow');

// After two noes, not even a notification.
sim('Maps asks for your location'); answer('Don’t allow');
sim('Maps asks for your location'); answer('Don’t allow');
c.setState({ banner: null });
sim('Maps asks from the background');
assert(!v().bannerShown && c.state.status === 'Maps asked again: no prompt, no notification', 'two noes end background asking too');
row('Maps · Location').reset();

// Location: approximate unless asked otherwise; background requests do not interrupt.
sim('Maps asks from the background');
assert(!v().asking && v().bannerShown && v().bannerTitle === 'Maps wants your location', 'from the background, a notification instead of a prompt');
sim('Maps asks for your location');
assert(v().askLocation && v().front === 'Maps' && v().locNote.startsWith('approximate') && v().preciseStr === 'false', 'location is approximate unless Precise is on');
assert(v().answers[2].label === 'Allow while using Maps', 'location is allowed while using the app, not always');
answer('Allow while using Maps');
assert(c.state.inUse.location.detail === 'approximate' && row('Maps · Location').state === 'While using', 'Maps gets the approximate location');
sim('Close Maps');
assert(!c.state.inUse.location && row('Maps · Location').state === 'While using', 'closing Maps stops it, the answer stays');

// React batches setState inside a handler: an answer reads only values passed along.
class DCLogicBatched { constructor(p) { this.props = p; this._q = null; } setState(u) { if (this._q) this._q.push(u); else this.state = Object.assign({}, this.state, u); } }
const Batched = new Function('DCLogic', src + '\nreturn Component;')(DCLogicBatched);
const act = (b, fn) => { b._q = []; fn(); const q = b._q; b._q = null; q.forEach((u) => { b.state = Object.assign({}, b.state, u); }); };
const b = new Batched({});
act(b, () => b.renderVals().sims[2].press());
act(b, () => b.renderVals().targets[1].pick());
act(b, () => b.renderVals().answers[1].pick());
assert(b.state.inUse.screen && b.state.inUse.screen.detail === 'Slides — Q3 review', 'batched: the picked window is what is shared');
console.log('ALL PASS');
