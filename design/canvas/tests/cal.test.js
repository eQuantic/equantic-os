const fs = require('fs');
const src = fs.readFileSync(require('path').join(__dirname, '..', 'project', 'Calendar.dc.html'), 'utf8').match(/<script type="text\/x-dc"[^>]*>([\s\S]*?)<\/script>/)[1];
class DCLogic { constructor(p) { this.props = p; } setState(u) { this.state = Object.assign({}, this.state, u); } }
const Component = new Function('DCLogic', src + '\nreturn Component;')(DCLogic);
const assert = (c, m) => { if (!c) { console.error('FAIL:', m); process.exit(1); } console.log('ok -', m); };
const c = new Component({ today: '2026-12-13' });
const key = (v) => v; const ev = (k) => c.eventsOn(k).map((e) => e.title);
let v = c.renderVals();
assert(v.title === 'December 2026', 'month title December 2026');
assert(v.cells.length === 42 && v.cells[0].n === 30 && v.cells[1].n === 1, 'grid starts on Monday 30 Nov, 42 cells');
assert(ev('2026-12-01').includes('Restoration of Independence') && ev('2026-12-08').includes('Immaculate Conception') && ev('2026-12-25').includes('Christmas Day'), 'December holidays in Portugal');
assert(ev('2026-04-05').includes('Easter Sunday') && ev('2026-04-03').includes('Good Friday') && ev('2026-06-04').includes('Corpus Christi'), 'Easter-based holidays 2026: 3 Apr, 5 Apr, 4 Jun');
assert(ev('2027-03-28').includes('Easter Sunday'), 'Easter 2027 is 28 March');
assert(JSON.stringify(ev('2026-12-13')) === JSON.stringify(['Trip to Porto', 'Boot test review']), 'today: all-day trip first, then the 16:30 review');
assert(v.selTitle === 'Sunday 13 December' && v.selSub === 'Today · 2 events', 'agenda header for today');
const todayCell = v.cells.find((x) => x.n === 13 && x.numStyle.includes('#0050A0'));
assert(todayCell && todayCell.style.includes('inset 0 0 0 2px'), 'today in brand blue and selected');
// quick add
c.setState({ quick: 'Lunch with Ana 13:00' }); c.addQuick(); v = c.renderVals();
const lunch = c.state.added[0];
assert(lunch.start === '13:00' && lunch.end === '14:00' && lunch.title === 'Lunch with Ana' && !lunch.allDay, 'quick add reads “Lunch with Ana 13:00” as 13:00–14:00');
c.setState({ quick: 'Pay rent' }); c.addQuick();
assert(c.state.added[1].allDay === true && c.state.added[1].title === 'Pay rent', 'no time means all day');
c.setState({ quick: 'Coffee 9h30' }); c.addQuick();
assert(c.state.added[2].start === '09:30', 'accepts 9h30 as well');
v = c.renderVals();
const cell13 = v.cells.find((x) => x.n === 13 && x.numStyle.includes('#0050A0'));
assert(cell13.chips.length === 2 && cell13.hasMore && cell13.more === '+ 3 more', 'busy day shows 2 chips and “+ 3 more”');
// calendars toggle
const work = v.cals.find((x) => x.name === 'Work'); work.toggle();
assert(!ev('2026-12-14').includes('Stand-up'), 'hiding Work removes the stand-ups');
c.renderVals().cals.find((x) => x.name === 'Work').toggle();
assert(ev('2026-12-14').includes('Stand-up'), 'showing Work brings them back');
// keyboard
const press = (k) => c.renderVals().onKey({ key: k, target: { tagName: 'SECTION' }, preventDefault() {} });
press('ArrowRight'); assert(c.state.sel === '2026-12-14', 'ArrowRight moves to Monday 14');
press('ArrowDown'); assert(c.state.sel === '2026-12-21', 'ArrowDown moves a week');
press('PageDown'); assert(c.state.sel === '2027-01-21' && c.state.y === 2027 && c.state.m === 0, 'PageDown goes to January 2027');
c.renderVals().onKey({ key: 'ArrowLeft', target: { tagName: 'INPUT' }, preventDefault() {} });
assert(c.state.sel === '2027-01-21', 'typing in the quick-add field does not move the day');
press('t'); assert(c.state.sel === '2026-12-13' && c.state.m === 11, 'T returns to today');
// week view
press('ArrowLeft'); press('ArrowLeft'); press('ArrowLeft'); press('w'); v = c.renderVals();
assert(v.title === '7 – 13 December 2026', 'week title 7 – 13 December 2026');
const thu = v.weekCols[3];
assert(thu.timed.length === 3, 'Thursday has 3 timed events (' + thu.timed.map((t) => t.title).join(', ') + ')');
const lunchBlock = thu.timed.find((t) => t.title === 'Team lunch'), call = thu.timed.find((t) => t.title === 'Call with the bank');
assert(lunchBlock.style.includes('width:calc(50.00%') && call.style.includes('left:calc(50.00%'), 'overlapping events split into two lanes');
assert(v.weekCols[5].allDay.length === 1 && v.weekCols[5].allDay[0].text === 'Trip to Porto', 'Saturday all-day row shows the trip');
c.state.sel = '2026-12-28'; v = c.renderVals();
assert(v.title === '28 Dec – 3 Jan 2027', 'cross-month week title: ' + v.title);
console.log('ALL PASS');
// claims printed on the research board
const q = new Component({ today: '2026-12-13' });
const P = (t) => q.parseQuick(t);
const g = P('Gym at 7'), cof = P('Coffee 9h30'), bad = P('Call 25:00'), ana = P('Lunch with Ana 13:00');
if (!(g.title === 'Gym' && g.start === '07:00' && g.end === '08:00')) { console.error('FAIL: Gym at 7', g); process.exit(1); }
if (!(cof.title === 'Coffee' && cof.start === '09:30' && cof.end === '10:30')) { console.error('FAIL: Coffee 9h30', cof); process.exit(1); }
if (!(bad.allDay && bad.title === 'Call 25:00')) { console.error('FAIL: Call 25:00', bad); process.exit(1); }
if (!(ana.title === 'Lunch with Ana' && ana.end === '14:00')) { console.error('FAIL: Lunch with Ana', ana); process.exit(1); }
console.log('ok - research board quick-add table matches parseQuick');
