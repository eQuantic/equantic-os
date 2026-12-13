const fs = require('fs');
const src = fs.readFileSync(require('path').join(__dirname, '..', 'project', 'Snapping.dc.html'), 'utf8').match(/<script type="text\/x-dc"[^>]*>([\s\S]*?)<\/script>/)[1];
class DCLogic { constructor(p) { this.props = p; } setState(u) { this.state = Object.assign({}, this.state, typeof u === 'function' ? u(this.state) : u); } }
const Component = new Function('DCLogic', src + '\nreturn Component;')(DCLogic);
const c = new Component({});
const stage = { getBoundingClientRect: () => ({ left: 0, top: 0, width: 1328, height: 600 }) };
const el = { closest: () => stage, setPointerCapture() {} };
const ev = (x, y, extra) => Object.assign({ clientX: x, clientY: y, button: 0, pointerId: 1, currentTarget: el, preventDefault() {}, stopPropagation() {} }, extra || {});
const assert = (cond, msg) => { if (!cond) { console.error('FAIL:', msg); process.exit(1); } console.log('ok -', msg); };
const win = (id) => c.state.wins.find((w) => w.id === id);

(async () => {
  // 1. drag Files by its titlebar past the left screen edge
  c.down('files', 'move')(ev(300, 85));
  c.onMove(ev(150, 300));
  c.onMove(ev(-40, 300));
  assert(c.state.preview === null, 'no preview before the 150 ms dwell');
  await new Promise((r) => setTimeout(r, 200));
  assert(c.state.preview && c.state.preview.label === 'left half', 'left-half preview arms after 150 ms');
  c.onUp();
  const f = win('files');
  assert(f.x === 0 && f.y === 24 && f.w === 664 && f.h === 576 && f.snapped, 'Files snapped to the left half');
  assert(c.state.assist && c.state.assist.x === 664, 'snap assist offers the right half');

  // 2. pick Terminal from snap assist
  const vals = c.renderVals();
  vals.assistItems.find((i) => i.title === 'Terminal').pick();
  const t = win('term');
  assert(t.x === 664 && t.w === 664 && t.snapped && !c.state.assist, 'Terminal fills the other half');

  // 3. drag the shared edge: both windows resize together
  c.down('files', 'e')(ev(664, 300));
  c.onMove(ev(800, 300));
  c.onUp();
  assert(win('files').w === 800 && win('term').x === 800 && win('term').w === 528, 'shared edge resizes both windows');

  // 4. magnetic edge: Browser dropped 5 px from Terminal's left edge aligns to it
  c.down('web', 'move')(ev(600, 265));
  const b = win('web');
  const target = 800 - b.w - 5;               // right edge 5 px short of x=800
  c.onMove(ev(600 + (target - b.x), 265));
  assert(win('web').x + win('web').w === 800 && c.state.guides.length > 0, 'magnetic pull aligns to the neighbour edge with a guide');
  c.onUp();

  // 5. Alt switches snapping off
  c.down('web', 'move')(ev(600, 265));
  const b2 = win('web');
  c.onMove(ev(600 + 3 + 1, 265, { altKey: true }));
  assert(c.state.guides.length === 0, 'Alt drag shows no magnetic guide');
  c.onUp();

  // 6. dragging a snapped window out restores its previous size
  c.down('files', 'move')(ev(200, 40));
  c.onMove(ev(300, 200));
  c.onUp();
  assert(!win('files').snapped && win('files').w === 520 && win('files').h === 330, 'drag-out restores the original size');

  // 7. z-order stays small so preview and guides stay on top
  assert(Math.max(...c.state.wins.map((w) => w.z)) <= 6, 'z-index normalised (max 6)');
  console.log('ALL PASS');
})();
