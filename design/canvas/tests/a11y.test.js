const fs = require('fs');
const path = require('path');
// The canvas runs on React, which batches setState inside a handler: run again with BATCHED=1, every handler batched.
const BATCHED = process.env.BATCHED === '1';
class DCLogic { constructor(p) { this.props = p; this._q = null; } setState(u) { if (this._q) this._q.push(u); else this.state = Object.assign({}, this.state, u); } }
const wrapFor = (inst) => { const wrap = (o) => typeof o === 'function' ? (...a) => { if (!BATCHED) return o(...a); inst._q = []; const r = o(...a); const q = inst._q; inst._q = null; q.forEach((u) => { inst.state = Object.assign({}, inst.state, u); }); return r; } : Array.isArray(o) ? o.map(wrap) : o && typeof o === 'object' ? Object.fromEntries(Object.entries(o).map(([k, x]) => [k, wrap(x)])) : o; return wrap; };
const assert = (c, m) => { if (!c) { console.error('FAIL:', m); process.exit(1); } console.log(BATCHED ? 'ok - [batched]' : 'ok -', m); };
let timers = [];
const flush = () => { const t = timers; timers = []; t.forEach((f) => f()); };
const load = (f) => {
  const src = fs.readFileSync(path.join(__dirname, '..', 'project', f), 'utf8').match(/<script type="text\/x-dc"[^>]*>([\s\S]*?)<\/script>/)[1];
  const C = new Function('DCLogic', 'setTimeout', 'clearTimeout', src + '\nreturn Component;')(DCLogic, (fn) => { timers.push(fn); return timers.length; }, (id) => { if (id && timers[id - 1]) timers[id - 1] = () => {}; });
  const c = new C({}); const wrap = wrapFor(c);
  return [c, () => wrap(c.renderVals())];
};
const ev = (extra) => Object.assign({ preventDefault: () => {} }, extra);

// 46 · Overview
{
  const [c, v] = load('A11yOverview.dc.html');
  const rows = () => v().columns.flatMap((col) => col.groups.flatMap((g) => g.rows));
  assert(rows().length === 19 && v().columns.map((col) => col.groups.map((g) => g.name).join('|')).join(' / ') === 'Vision|Hearing / Physical and motor|Speech|General', '19 rows in five groups, two columns, grouped by need');
  const find = (q) => { v().setQ({ target: { value: q } }); return rows().map((r) => r.label); };
  assert(find('blind').join() === 'Screen reader,Colour filters', '“blind” finds the screen reader and the colour filters');
  assert(find('shaky').join() === 'Keyboard,Pointer & clicking', '“shaky” finds the keyboard filters and dwell click');
  assert(find('deaf').join() === 'Visual alerts,Audio,Live captions', '“deaf” finds what helps without sound');
  assert(find('zzz').length === 0 && v().none, 'nothing found says what to search for instead');
  find('');
  const later = rows().filter((r) => r.state === 'After 1.0');
  assert(later.map((r) => r.label).join() === 'Live captions,Voice control,Switch access,Type to speak' && later.every((r) => r.stateStyle.includes('#F5B83D')), 'what comes later is said, in amber, not hidden');
  rows().find((r) => r.label === 'Colour filters').open();
  assert(v().openTitle === 'Colour filters' && v().openText.startsWith('Board 47'), 'a row says where it is designed');
  v().togglePanel();
  assert(v().panelShown && v().quick.map((k) => k.label).join() === 'Screen reader,Zoom,Invert colours,Colour filters,Sticky keys', 'Super U shows the switches chosen for it');
  v().quick.find((k) => k.label === 'Zoom').toggle();
  assert(rows().find((r) => r.label === 'Zoom').state === 'On', 'a switch from the panel shows in Settings: one set of settings');
  v().quick.find((k) => k.label === 'Invert colours').toggle();
  assert(rows().find((r) => r.label === 'Display & text').state === 'Inverted', 'and Display & text says what is on');
  v().choices.find((x) => x.label === 'Reduce motion').toggle();
  assert(v().quick.some((k) => k.label === 'Reduce motion'), 'a switch can be added to the panel');
  ['Screen reader', 'Zoom', 'Invert colours', 'Colour filters', 'Sticky keys', 'Reduce motion'].forEach((l) => v().choices.find((x) => x.label === l).toggle());
  assert(v().quick.length === 1 && c.state.status === 'The panel keeps at least one switch', 'the panel keeps at least one switch');
  v().panelKey(ev({ key: 'Escape' }));
  assert(!v().panelShown, 'Escape closes the panel');
  v().toggleTop();
  assert(!v().topIcon && rows().find((r) => r.label === 'Show in the top bar').state === 'Off', 'the top bar icon goes, and its row says so');
}

// 47 · Vision
{
  const [c, v] = load('A11yVision.dc.html');
  const row = (label) => v().cards.flatMap((k) => k.rows).find((r) => r.label === label);
  const parse = (s) => { const n = s.split(' ').map(Number); return [[n[0], n[1], n[2]], [n[5], n[6], n[7]], [n[10], n[11], n[12]]]; };
  const apply = (m, x) => m.map((r) => r[0] * x[0] + r[1] * x[1] + r[2] * x[2]);
  const lin = (hex) => [1, 3, 5].map((i) => { const c2 = parseInt(hex.slice(i, i + 2), 16) / 255; return c2 <= 0.04045 ? c2 / 12.92 : Math.pow((c2 + 0.055) / 1.055, 2.4); });
  const dist = (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);
  assert(v().screenStyle.endsWith('filter:none') && v().cfValues === '1.0000 0.0000 0.0000 0 0 0.0000 1.0000 0.0000 0 0 0.0000 0.0000 1.0000 0 0 0 0 0 1 0', 'at the defaults nothing is filtered');
  row('Invert colours').opts.find((o) => o.l === 'Smart').pick();
  assert(v().screenStyle.includes('invert(1) hue-rotate(180deg)') && v().photoStyle.includes('filter:invert(1) hue-rotate(180deg)'), 'smart invert inverts the screen and turns the photo back');
  row('Invert colours').opts.find((o) => o.l === 'Classic').pick();
  assert(v().screenStyle.includes('filter:invert(1)') && !v().photoStyle.includes('filter'), 'classic inverts every pixel, the photo too');
  row('Invert colours').segKey(ev({ key: 'ArrowRight' }));
  assert(row('Invert colours').opts[0].checked === 'true' && c.lastFocus === 'av-inv-off', 'the invert group moves with the arrows, one Tab stop');
  row('Increase contrast').toggle();
  assert(v().told[0].text.endsWith('1  more contrast') && v().winStyle.includes('border:2px solid'), 'more contrast: apps are told through the portal, edges get stronger');
  row('Reduce motion').toggle();
  v().openDialog();
  assert(v().told[1].text.endsWith('1  reduce') && v().dialogStyle.includes('a11yFade'), 'reduce motion: apps are told, the dialog fades instead of zooming');
  row('Reduce motion').toggle(); v().openDialog(); v().openDialog();
  assert(v().dialogStyle.includes('a11yZoomIn'), 'without it, the dialog zooms in');
  row('Reduce transparency').toggle();
  assert(!v().winStyle.includes('backdrop-filter') && v().drawn[2].includes('solid'), 'reduce transparency: glass becomes solid and the blur pass goes');
  row('Text size').change({ target: { value: '150' } });
  assert(v().bodyText.startsWith('font-size:19.5px') && v().told[2].text.endsWith('1.50'), 'text at 150 %: text grows and the toolkits are told');
  row('Differentiate without colour').toggle();
  assert(v().chips.every((k) => k.mark !== '') && v().bars.filter((b) => b.style.includes('#FF5A52')).every((b) => b.style.includes('repeating-linear-gradient')), 'without colour: every state gets a shape, losses a pattern');
  row('Pointer size').change({ target: { value: '4' } });
  assert(v().cursorPx === '96' && v().told[3].text.endsWith('96'), 'the pointer at 96 px, and apps are told');
  v().shake();
  assert(v().cursorPx === '288', 'shaking grows it three times');
  flush();
  assert(v().cursorPx === '96', 'and it shrinks once it stops');
  row('Shake to find').toggle(); v().shake();
  assert(v().cursorPx === '96' && c.state.status.startsWith('Shake to find is off'), 'with shake to find off, it stays');
  row('Fill colour').opts.find((o) => o.l === 'White').pick();
  assert(v().warn && v().warnText.startsWith('Outline and fill are the same colour'), 'an outline the colour of the fill is warned about');
  row('Outline colour').opts.find((o) => o.l === 'Ink').pick();
  assert(!v().warn && v().cursorFill === '#FFFFFF' && v().cursorEdge === '#0E1324', 'a white pointer with an ink outline');
  // Colour filters, judged by the eye they are for.
  row('Colour filters').toggle();
  const red = lin('#FF5A52'), green = lin('#2FBF5B');
  ['protan', 'deutan'].forEach((type) => {
    v().cards.flatMap((k) => k.rows).find((r) => r.label === 'Filter').change({ target: { value: type } });
    v().eyes.find((o) => o.l === (type === 'protan' ? 'Protanopia' : 'Deuteranopia')).pick();
    const cf = parse(v().cfValues), eye = parse(v().eyeValues);
    const before = dist(apply(eye, red), apply(eye, green));
    const after = dist(apply(eye, apply(cf, red)), apply(eye, apply(cf, green)));
    assert(after > before * 1.2, type + ': the filter pulls red and green apart for the eye it is for (' + before.toFixed(3) + ' → ' + after.toFixed(3) + ')');
  });
  assert(v().screenStyle.includes('url(#a11y-cf) url(#a11y-eye)'), 'the system filter first, then the eye that sees it');
  row('Intensity').change({ target: { value: '0' } });
  assert(v().cfValues.startsWith('1.0000 0.0000 0.0000'), 'intensity 0 is no filter');
  v().cards.flatMap((k) => k.rows).find((r) => r.label === 'Filter').change({ target: { value: 'grey' } });
  row('Intensity').change({ target: { value: '100' } });
  const g = parse(v().cfValues);
  assert(g[0].join() === g[1].join() && g[1].join() === g[2].join() && !row('Tint'), 'greyscale: every channel the same luminance, and no tint slider');
  v().cards.flatMap((k) => k.rows).find((r) => r.label === 'Filter').change({ target: { value: 'tint' } });
  assert(row('Tint') && row('Tint').valText === '30°', 'colour tint shows its hue');
  v().eyeKey(ev({ key: 'ArrowRight' }));
  assert(v().eyes[3].checked === 'true', 'the eye group moves with the arrows');
}

// 48 · Zoom and screen reader
{
  const [c, v] = load('A11yZoomReader.dc.html');
  const move = (x, y) => v().onMove({ clientX: 100 + x, clientY: 50 + y, currentTarget: { getBoundingClientRect: () => ({ left: 100, top: 50 }) } });
  move(300, 200);
  assert(v().lensShown && v().lensStyle.includes('left:204px;top:104px') && v().lensInner.includes('translate(-804px,-504px) scale(3)'), 'the lens sits on the pointer and magnifies what is under it');
  v().modes.find((o) => o.l === 'Full screen').pick();
  move(0, 0);
  assert(v().baseStyle.includes('translate(0px,0px) scale(3)') && !v().lensShown, 'full screen zoom stops at the screen’s edges');
  v().zoomKey(ev({ key: '+' }));
  assert(v().zText === '3.5×', 'Super Alt = zooms in by half a step');
  for (let i = 0; i < 12; i++) v().zoomKey(ev({ key: '+' }));
  assert(v().zText === '8.0×', 'and stops at 8×');
  for (let i = 0; i < 20; i++) v().zoomKey(ev({ key: '-' }));
  assert(v().zText === '1.0×', 'and out, down to 1×');
  v().setZ({ target: { value: '3' } });
  v().modes.find((o) => o.l === 'Lens').pick();
  v().tabNext();
  assert(v().lensInner.includes('translate(-396px,-351px)') && v().focusText === 'Focus: name (followed)', 'following the focus, the zoom goes to the Name field');
  v().toggleFollow();
  assert(v().lensInner.includes('translate(-804px,-504px)') === false && v().focusText.endsWith('(not followed)'), 'without it, the zoom stays with the pointer');
  v().modes.find((o) => o.l === 'Docked').pick();
  assert(v().dockShown && v().baseStyle.includes('scale(0.625)'), 'docked: a magnified strip above, the screen below it');
  v().toggleZoom();
  assert(v().baseStyle.endsWith('transform:none') && !v().dockShown && !v().lensShown, 'zoom off draws the screen as it is');
  v().modeKey(ev({ key: 'ArrowLeft' }));
  assert(c.state.mode === 'lens' && c.lastFocus === 'zr-mode-lens', 'the mode group moves with the arrows');
  // The screen reader.
  const last = () => v().said[v().said.length - 1].text;
  v().srTab();
  assert(last() === 'Save as, edit, Budget 2027.ods', 'Tab: the field first, role then value, brief');
  v().srTab();
  assert(last() === 'Don’t save, button', 'then the first button');
  v().details.find((o) => o.l === 'Detailed').pick();
  v().srTab();
  assert(last() === 'Cancel, button, 2 of 3. Press Space to go back to the document.', 'detailed adds where it is and what Space does');
  v().srTab(); v().srActivate();
  assert(last() === 'Save pressed. Saved', 'Space presses the focused button');
  v().srBack();
  assert(last().startsWith('Save, button, 3 of 3'), 'Shift Tab goes back round');
  v().srTitle();
  assert(last().startsWith('Save changes? Dialog.'), 'Orca T reads the window');
  v().setName({ target: { value: 'Budget 2027.ods final' } });
  v().setName({ target: { value: 'Budget 2027.ods final ' } });
  assert(last() === 'final', 'speak typed: a word when it ends');
  v().echoes.find((o) => o.l === 'Letters').pick();
  v().setName({ target: { value: 'Budget 2027.ods final x' } });
  assert(last() === 'x', 'or every letter');
  v().echoes.find((o) => o.l === 'Nothing').pick();
  const n = v().said.length;
  v().setName({ target: { value: 'Budget 2027.ods final xy' } });
  assert(v().said.length === n && last() === 'x', 'or nothing');
  assert(v().said.length <= 5, 'the viewer keeps the last five');
  v().toggleSr();
  assert(last() === 'Screen reader off', 'turning it off is said once');
  v().srTab();
  assert(last() === 'Screen reader off' && c.state.status.startsWith('Nothing spoken'), 'then nothing is spoken');
  v().readAloud();
  assert(last().startsWith('Read aloud: Books can be renewed'), 'read aloud works with the screen reader off');
  v().toggleHear();
  assert(v().hearStr === 'true', 'the browser can speak it, when asked');
}

// 49 · Hearing, motor and speech
{
  const [c, v] = load('A11yHearingMotor.dc.html');
  const key = (label) => v().keys.find((k) => k.text === label);
  const press = (label, t0, t1) => { key(label).down({ timeStamp: t0 }); key(label).up({ timeStamp: t1 }); };
  const last = () => v().log[v().log.length - 1].text;
  press('Ctrl', 0, 80);
  assert(v().mods === 'Ctrl', 'sticky keys: Ctrl is set for the next key');
  press('C', 200, 280);
  assert(last() === 'Ctrl+C: copied' && v().mods === 'No modifier set', 'Ctrl, then C, is Ctrl+C, and Ctrl is let go');
  press('Ctrl', 300, 380); press('Ctrl', 400, 480);
  assert(v().mods === 'Ctrl (locked)', 'twice locks it');
  press('S', 500, 580); press('A', 600, 680);
  assert(last() === 'Ctrl+A: all selected' && v().mods === 'Ctrl (locked)', 'a locked modifier stays for every key');
  press('Ctrl', 700, 780);
  assert(v().mods === 'No modifier set', 'a third press unlocks it');
  v().toggleSticky();
  press('Ctrl', 800, 880);
  assert(last() === 'Ctrl pressed and released alone: nothing', 'without sticky keys a modifier alone does nothing');
  v().realDown(ev({ key: 'Control', timeStamp: 900 })); v().realDown(ev({ key: 'v', timeStamp: 910 })); v().realUp(ev({ key: 'v', timeStamp: 960 }));
  assert(last() === 'Ctrl+V: pasted', 'your own keys: Ctrl held with V is Ctrl+V');
  const n = v().log.length;
  v().realUp(ev({ key: 'Control', timeStamp: 990 }));
  assert(v().log.length === n && last() === 'Ctrl+V: pasted', 'and letting go of Ctrl after it adds nothing');
  v().toggleSlow();
  press('C', 1000, 1200);
  assert(last().startsWith('C held 200 ms: not typed'), 'slow keys: a short press does not count');
  press('C', 1300, 1900);
  assert(last() === 'typed “c”', 'held 600 ms, it counts');
  v().toggleSlow(); v().toggleBounce();
  press('A', 2000, 2050);
  press('A', 2200, 2250);
  assert(last().startsWith('A again after 200 ms: ignored'), 'bounce keys: a second press 200 ms later is ignored');
  press('A', 2400, 2450);
  assert(last() === 'typed “a”', '400 ms later it counts');
  // Mouse keys.
  for (let i = 0; i < 8; i++) v().mkRight();
  for (let i = 0; i < 3; i++) v().mkDown();
  v().mkClick();
  assert(c.state.status === 'Mouse keys clicked OK', 'mouse keys move the pointer onto OK and click it');
  v().mkKey(ev({ key: '4' }));
  assert(v().mkPtr.includes('left:138px'), 'the number keys move it too');
  v().toggleMouse(); v().mkRight();
  assert(c.state.status.startsWith('Mouse keys is off'), 'with mouse keys off they type numbers');
  // Dwell click.
  v().targets[1].enter();
  assert(v().targets[1].ring && v().targets[1].ringStyle.includes('1200ms'), 'resting on Save starts the ring, 1.2 s');
  flush();
  assert(c.state.status === 'Dwell: click on Save' && !v().targets[1].ring, 'then it clicks');
  v().dwellTypes.find((o) => o.l === 'Double').pick();
  v().targets[0].enter(); v().targets[0].leave(); flush();
  assert(c.state.dwellType === 'double' && !v().targets[0].ring, 'moving away cancels it');
  v().targets[2].enter(); flush();
  assert(c.state.status.startsWith('Dwell: double on Print') && c.state.dwellType === 'left', 'a double dwell, then back to a plain click');
  // Hearing.
  v().playTest();
  assert(v().meterL.includes('height:100%') && v().meterR.includes('height:0%'), 'a left-only sound, left ear only');
  v().toggleMono();
  assert(v().meterL.includes('height:50%') && v().meterR.includes('height:50%'), 'mono: both ears hear it');
  v().setBal({ target: { value: '100' } });
  assert(v().meterL.includes('height:0%') && v().balText === '100 % right', 'balance all the way right silences the left');
  flush();
  assert(v().meterR.includes('height:0%'), 'and the test sound ends');
  v().playAlert();
  assert(v().flashWinA && !v().flashWinB, 'the alert flashes the window');
  v().playAlert();
  assert(v().flashWinB && !v().flashWinA, 'and flashes again on the next alert, from a fresh layer');
  v().flashes.find((o) => o.l === 'The whole screen').pick();
  v().playAlert();
  assert(v().flashScreenA && !v().flashWinA && !v().flashWinB, 'or the whole screen');
  v().toggleAlerts(); v().playAlert();
  assert(!v().flashScreenA && !v().flashScreenB && c.state.status === 'Alert: a sound only', 'off: a sound only');
}
if (!BATCHED) require('child_process').execFileSync(process.execPath, [__filename], { env: Object.assign({}, process.env, { BATCHED: '1' }), stdio: 'inherit' });
if (!BATCHED) console.log('ALL PASS');
