const fs = require('fs');
const src = fs.readFileSync(require('path').join(__dirname, '..', 'project', 'Clock.dc.html'), 'utf8').match(/<script type="text\/x-dc"[^>]*>([\s\S]*?)<\/script>/)[1];
let T = Date.UTC(2026, 11, 13, 16, 0, 0), P = 0;
class FakeDate extends Date { constructor(...a) { super(...(a.length ? a : [T])); } static now() { return T; } }
const perf = { now: () => P };
class DCLogic { constructor(p) { this.props = p; } setState(u) { this.state = Object.assign({}, this.state, u); } }
const Component = new Function('DCLogic', 'Date', 'performance', 'setInterval', 'clearInterval', src + '\nreturn Component;')(DCLogic, FakeDate, perf, () => 0, () => {});
const assert = (c, m) => { if (!c) { console.error('FAIL:', m); process.exit(1); } console.log('ok -', m); };
const c = new Component({ clock24: true });
let v = c.renderVals();
assert(v.homeTime === '16:00' && v.homeDate === 'Sunday 13 December', 'home is Lisbon: 16:00, Sunday 13 December (' + v.homeDate + ')');
const byName = Object.fromEntries(v.cities.map((x) => [x.name, x]));
assert(byName['São Paulo'].time === '13:00' && byName['São Paulo'].rel === 'Today · −3 h', 'São Paulo 13:00, Today · −3 h');
assert(byName['New York'].time === '11:00' && byName['New York'].rel === 'Today · −5 h', 'New York 11:00, Today · −5 h');
assert(byName['Tokyo'].time === '01:00' && byName['Tokyo'].rel === 'Tomorrow · +9 h', 'Tokyo 01:00, Tomorrow · +9 h');
assert(v.hRot === 'rotate(120 100 100)' && v.mRot === 'rotate(0 100 100)', 'analog hands at 4 o’clock');
assert(v.nextAlarm === 'Next alarm in 15 h 0 min · Mon 07:00 · Wake up', 'next alarm: ' + v.nextAlarm);
v.alarms[0].toggle(); v = c.renderVals();
assert(v.nextAlarm.startsWith('Next alarm in 21 h 45 min · Mon 13:45'), 'with Wake up off, Stand-up is next: ' + v.nextAlarm);
assert(v.alarms[0].checked === 'false', 'switch reports aria-checked false');
// stopwatch
c.setState({ tab: 'stopwatch' }); P = 1000; c.renderVals().swRight();
P = 3500; c.tick(); v = c.renderVals();
assert(v.swTime === '00:02.50' && v.swRightLabel === 'Stop', 'stopwatch shows 00:02.50 while running');
v.swLeft(); P = 4000; c.tick(); c.renderVals().swLeft(); P = 6000; c.tick(); c.renderVals().swLeft();
v = c.renderVals();
const tags = Object.fromEntries(v.laps.map((l) => [l.name, l.tag]));
assert(tags['Lap 2'] === 'Fastest' && tags['Lap 1'] === 'Slowest' && v.laps[0].name === 'Lap 3', 'laps newest first, fastest and slowest labelled in words');
P = 6500; c.renderVals().swRight(); P = 9000; c.tick(); v = c.renderVals();
assert(v.swTime === '00:05.50' && v.swRightLabel === 'Resume' && v.swLeftLabel === 'Reset', 'stopped stopwatch holds 00:05.50');
v.swLeft(); v = c.renderVals();
assert(v.swTime === '00:00.00' && v.noLaps && v.swLeftDisabled === true, 'reset clears time and laps');
// monotonic: a jump in wall-clock time does not move the stopwatch
c.renderVals().swRight(); P = 10000; T += 3600000; c.tick(); v = c.renderVals();
assert(v.swTime === '00:01.00', 'wall-clock jump of 1 h leaves the stopwatch at 00:01.00');
// timer
c.setState({ tab: 'timer' }); v = c.renderVals();
assert(v.tmTime === '0:10' && v.tmRightLabel === 'Start' && v.ringOffset === '0.00', 'timer ready at 0:10, ring full');
P = 20000; v.tmRight(); P = 25000; c.tick(); v = c.renderVals();
assert(v.tmTime === '0:05' && Math.abs(parseFloat(v.ringOffset) - 301.6) < 0.1, 'halfway: 0:05 and ring half empty');
P = 30001; c.tick(); v = c.renderVals();
assert(v.tmTime === 'Time’s up' && v.announce.indexOf('Time’s up') >= 0 && v.tmRightLabel === 'Repeat', 'finish says Time’s up and announces it');
v.tmLeft(); v = c.renderVals();
assert(v.tmTime === '0:10' && v.tmSub === 'Ready', 'Stop returns to ready');
// 12 h
const c12 = new Component({ clock24: false });
assert(c12.fmtClock(13, 45) === '1:45 PM' && c12.fmtClock(0, 5) === '12:05 AM', '12 h tweak formats 1:45 PM and 12:05 AM');
console.log('ALL PASS');
