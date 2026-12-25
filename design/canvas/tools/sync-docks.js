// Every app icon board shows the other app icons in its dock, and a board can import nothing, so each holds copies.
// This rewrites those copies from the boards that keep the icons (D91). Run it after an icon changes or joins APPS:
//
//   node design/canvas/tools/sync-docks.js
//
// tests/iconfamily.test.js reads the same APPS and fails when a copy is not its source.
const fs = require('fs');
const path = require('path');

const PROJECT = path.join(__dirname, '..', 'project');
// The name in the dock and the board that keeps the icon, in the dock's order.
const APPS = [['Acervo', 'IconAcervo'], ['Calculator', 'IconCalculator'], ['Calendar', 'IconCalendar'], ['Clock', 'IconClock'], ['Settings', 'IconSettings'], ['Monitor', 'IconMonitor'], ['Terminal', 'IconTerminal'], ['Software', 'IconSoftware'], ['Text Editor', 'IconTextEditor'], ['Images', 'IconImages'], ['Screenshot', 'IconScreenshot']];

class DCLogic { constructor(p) { this.props = p; } setState(u) { this.state = Object.assign({}, this.state, u); } }
const file = (board) => path.join(PROJECT, board + '.dc.html');
// The icon a board keeps: the glyph it opens on, in its default appearance.
const iconOf = (board) => {
  const src = fs.readFileSync(file(board), 'utf8').match(/<script type="text\/x-dc"[^>]*>([\s\S]*?)<\/script>/)[1];
  const Component = new Function('DCLogic', src + '\nreturn Component;')(DCLogic);
  return new Component({}).renderVals().selParts;
};

const quote = (s) => "'" + String(s).replace(/\\/g, '\\\\').replace(/'/g, "\\'") + "'";
const part = (q) => {
  if (q.isText) throw new Error('a word in an app icon: ' + q.text);
  const o = [];
  if (q.stroke && q.stroke !== 'none') o.push('stroke: ' + quote(q.stroke));
  if (q.sw) o.push('sw: ' + q.sw);
  if (q.op != null && q.op !== 1) o.push('op: ' + q.op);
  if (q.filter && q.filter !== 'none') o.push('filter: ' + quote(q.filter));
  return 'p(' + quote(q.layer) + ", '', " + quote(q.d) + ', ' + quote(q.fill) + (o.length ? ', { ' + o.join(', ') + ' }' : '') + ')';
};

function sync() {
  // Every board is read and rewritten in memory first, so one that cannot be read changes none.
  const icons = APPS.map(([name, board]) => [name, iconOf(board)]);
  const next = APPS.map(([own, board]) => {
    const t = fs.readFileSync(file(board), 'utf8');
    const a = t.indexOf('const NEIGHBOURS = [\n'), z = t.indexOf('\n];\n', a);
    if (a < 0 || z < 0) throw new Error('no NEIGHBOURS in ' + board);
    // Acervo's dock ends with the Downloads folder, an object and not an app: it stays.
    const kept = t.slice(a, z).split('\n').filter((l) => l.startsWith("  { name: 'Downloads'")).map((l) => l.replace(/,$/, ''));
    const lines = icons.filter(([name]) => name !== own).map(([name, parts]) => '  { name: ' + quote(name) + ', parts: [' + parts.map(part).join(', ') + '] }').concat(kept);
    return [board, t, t.slice(0, a) + 'const NEIGHBOURS = [\n' + lines.join(',\n') + t.slice(z)];
  });
  next.forEach(([board, before, after]) => { if (after !== before) fs.writeFileSync(file(board), after); console.log((after === before ? 'same     ' : 'updated  ') + board); });
}

module.exports = { APPS };
if (require.main === module) sync();
