// Every board's content must fit the height the board declares: the canvas cuts what does not fit,
// and a cut board looks complete. This renders each board outside the canvas, in headless Chrome,
// from its own renderVals() (holes, sc-for and sc-if; events are left out), lets its height grow to
// fit, and fails when the content needs more than it declares.
//
// Usage: node layout.js            all boards, exit 1 if one is cut
//        CHROME=/path/to/chrome     another browser binary
// Without a browser it says so and exits 2, so run.js can report the check as skipped, out loud.
const fs = require('fs');
const os = require('os');
const path = require('path');
const { execFileSync } = require('child_process');

const project = path.join(__dirname, '..', 'project');
const CANDIDATES = [process.env.CHROME, '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome', '/usr/bin/google-chrome', '/usr/bin/google-chrome-stable', '/usr/bin/chromium', '/usr/bin/chromium-browser'].filter(Boolean);
const chrome = CANDIDATES.find((c) => fs.existsSync(c));
if (!chrome) { console.log('layout: no Chrome or Chromium found, set CHROME to check it'); process.exit(2); }

// The renderer that runs inside each board's frame.
const RENDERER = `
class DCLogic { constructor(p) { this.props = p; } setState(u) { this.state = Object.assign({}, this.state, u); } }
try {
  const Component = (new Function('DCLogic', document.getElementById('src').textContent + '\\nreturn Component;'))(DCLogic);
  const vals = new Component({}).renderVals();
  const get = (ctx, p) => p.split('.').reduce((o, k) => (o == null ? undefined : o[k]), ctx);
  const one = /^\\{\\{\\s*([\\w.]+)\\s*\\}\\}$/;
  const value = (ctx, s) => { const m = one.exec(s.trim()); if (m) return m[1] === 'true' ? true : m[1] === 'false' ? false : get(ctx, m[1]); return s.replace(/\\{\\{\\s*([\\w.]+)\\s*\\}\\}/g, (_, p) => { const v = get(ctx, p); return v == null ? '' : String(v); }); };
  const SVG = 'http://www.w3.org/2000/svg';
  const render = (node, ctx, parent, svg) => {
    if (node.nodeType === 3) { parent.appendChild(document.createTextNode(String(value(ctx, node.textContent)))); return; }
    if (node.nodeType !== 1) return;
    const tag = node.localName === 'template' && node.hasAttribute('data-sc') ? 'sc-' + node.getAttribute('data-sc') : node.localName;
    // Inside an svg the parser makes a template an svg element, with no content of its own.
    const kids = node.localName === 'template' && node.content ? node.content.childNodes : node.childNodes;
    if (tag === 'sc-for') { const as = node.getAttribute('as'); (value(ctx, node.getAttribute('list')) || []).forEach((item) => kids.forEach((c) => render(c, Object.assign({}, ctx, { [as]: item }), parent, svg))); return; }
    if (tag === 'sc-if') { if (value(ctx, node.getAttribute('value'))) kids.forEach((c) => render(c, ctx, parent, svg)); return; }
    const inSvg = svg || tag === 'svg';
    const el = inSvg ? document.createElementNS(SVG, tag) : document.createElement(tag);
    for (const a of node.attributes) {
      if (/^on/i.test(a.name) || a.name.startsWith('hint-')) continue;
      const v = value(ctx, a.value);
      if (v === false || v == null) continue;
      el.setAttribute(a.name, v === true ? '' : String(v));
    }
    node.childNodes.forEach((c) => render(c, ctx, el, inSvg));
    parent.appendChild(el);
  };
  const host = document.getElementById('host');
  document.getElementById('tpl').content.childNodes.forEach((c) => render(c, vals, host, false));
  const root = host.querySelector('div');
  const declared = root.getBoundingClientRect().height;
  root.style.height = 'auto';
  window.result = { declared: Math.round(declared), needs: Math.round(root.getBoundingClientRect().height) };
} catch (e) { window.result = { error: String(e && e.message || e) }; }
`;

const boards = fs.readdirSync(project).filter((f) => f.endsWith('.dc.html')).sort();
const frames = boards.map((f) => {
  const t = fs.readFileSync(path.join(project, f), 'utf8');
  const x = t.slice(t.indexOf('<x-dc>') + 6, t.indexOf('</x-dc>'));
  const helmet = (/<helmet>([\s\S]*?)<\/helmet>/.exec(x) || [, ''])[1];
  const markup = x.replace(/<helmet>[\s\S]*?<\/helmet>/, '');
  // sc-for and sc-if become templates: the HTML parser keeps a template where it stands, even inside a table.
  const tpl = markup.replace(/<sc-(for|if)\b/g, '<template data-sc="$1"').replace(/<\/sc-(for|if)>/g, '</template>');
  const src = /<script type="text\/x-dc"[^>]*>([\s\S]*?)<\/script>/.exec(t)[1];
  return '<!doctype html><html><head><meta charset="utf-8">' + helmet + '</head><body style="margin:0"><template id="tpl">' + tpl + '</template><div id="host"></div>' +
    '<script id="src" type="text/plain">' + src.replace(/<\/script/gi, '<\\/script') + '</script><script>' + RENDERER + '</script></body></html>';
});
// One page holds every board in its own frame, so styles never mix, and Chrome starts once.
const page = '<!doctype html><html><body>' + frames.map((html, i) => '<iframe id="f' + i + '" width="1600" height="400" srcdoc="' + html.replace(/&/g, '&amp;').replace(/"/g, '&quot;') + '"></iframe>').join('') +
  '<pre id="out">pending</pre><script>window.addEventListener("load", () => { const r = []; for (let i = 0; i < ' + frames.length + '; i++) { const w = document.getElementById("f" + i).contentWindow; r.push(w && w.result ? w.result : { error: "no result" }); } document.getElementById("out").textContent = JSON.stringify(r); });</script></body></html>';
const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'canvas-layout-'));
const file = path.join(dir, 'boards.html');
fs.writeFileSync(file, page);
let dom = '';
try {
  dom = execFileSync(chrome, ['--headless=new', '--disable-gpu', '--hide-scrollbars', '--allow-file-access-from-files', '--virtual-time-budget=15000', '--dump-dom', 'file://' + file], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'], timeout: 180000, maxBuffer: 64 * 1024 * 1024 });
} catch (e) { dom = e.stdout || ''; }
fs.rmSync(dir, { recursive: true, force: true });
const m = /<pre id="out">([^<]*)<\/pre>/.exec(dom);
if (!m || !m[1].startsWith('[')) { console.error('layout: Chrome gave no result'); process.exit(1); }
const results = JSON.parse(m[1].replace(/&quot;/g, '"').replace(/&amp;/g, '&'));
let cut = 0;
results.forEach((r, i) => {
  if (r.error) { console.error('LAYOUT   project/' + boards[i] + ': ' + r.error); cut++; return; }
  if (r.needs > r.declared) { console.error('CUT      project/' + boards[i] + ': needs ' + r.needs + ' px, declares ' + r.declared); cut++; }
});
console.log('layout: ' + (cut ? cut + ' board(s) cut or not rendered' : 'all ' + boards.length + ' boards fit their height'));
process.exit(cut ? 1 : 0);
