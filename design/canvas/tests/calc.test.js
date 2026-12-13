const fs = require('fs');
const src = fs.readFileSync(require('path').join(__dirname, '..', 'project', 'Calculator.dc.html'), 'utf8').match(/<script type="text\/x-dc"[^>]*>([\s\S]*?)<\/script>/)[1];
class DCLogic { constructor(p) { this.props = p; } setState(u) { this.state = Object.assign({}, this.state, u); } }
const Component = new Function('DCLogic', src + '\nreturn Component;')(DCLogic);
const assert = (c, m) => { if (!c) { console.error('FAIL:', m); process.exit(1); } console.log('ok -', m); };
const mk = (locale) => new Component({ locale });
const type = (c, seq) => { for (const k of seq) c.renderVals().onKey({ key: k, preventDefault() {} }); };
const show = (c) => { const v = c.renderVals(); return { big: v.big, small: v.small }; };

let c = mk('en-GB');
type(c, '2+3*4'); assert(show(c).small === '= 14', 'live preview follows precedence: 2 + 3 × 4 → = 14');
type(c, ['Enter']); assert(show(c).big === '14' && show(c).small === '2 + 3 × 4 =', 'Enter commits: big 14, small shows the expression');
c = mk('en-GB'); type(c, '0.1+0.2'); type(c, ['Enter']); assert(show(c).big === '0.3', '0.1 + 0.2 shows 0.3, not 0.30000000000000004');
c = mk('en-GB'); type(c, '200+10%'); type(c, ['Enter']); assert(show(c).big === '220', '200 + 10% = 220');
c = mk('en-GB'); type(c, '5/0'); type(c, ['Enter']); assert(show(c).big === 'Can’t divide by zero', 'division by zero explained in words');
type(c, '7'); assert(show(c).big === '7', 'next digit after an error starts fresh');
c = mk('en-GB'); type(c, '123'); type(c, ['Backspace']); assert(show(c).big === '12', 'Backspace deletes one digit');
c = mk('en-GB'); type(c, '9+'); type(c, '*'); assert(show(c).big === '9 ×', 'a second operator replaces the first');
c = mk('en-GB'); type(c, '1234567'); assert(show(c).big === '1,234,567', 'en-GB grouping 1,234,567');
c = mk('pt-PT'); type(c, '12345,5'); assert(show(c).big.replace(/[\s\u00a0\u202f]/g, ' ') === '12 345,5', 'pt-PT: comma decimal and space grouping (' + show(c).big + ')');
c = mk('en-GB'); type(c, '6*7'); type(c, ['Enter']); type(c, '+1'); assert(show(c).big === '42 + 1', 'operator after a result continues from it');
const v = c.renderVals(); assert(v.history.length === 1 && v.history[0].result === '42', 'history keeps the result');
type(c, ['Escape']); v.history[0].reuse(); assert(show(c).big === '42', 'clicking a history item reuses its result');
c = mk('en-GB'); type(c, '5'); c.renderVals().keys[16].press(); assert(show(c).big === '−5', '± negates the entry');
console.log('ALL PASS');
