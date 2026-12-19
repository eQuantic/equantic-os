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

// 51 · Library
{
  const [c, v] = load('ImagesLibrary.dc.html');
  const thumbs = () => v().groups.flatMap((g) => g.items);
  assert(v().title === 'August 2026' && v().groups.map((g) => g.head).join() === 'Tue 4 Aug 2026,Mon 3 Aug 2026' && v().subtitle === '46 photos, 2 videos', 'opens on a month, by day, newest first');
  v().views.find((o) => o.l === 'Years').pick();
  assert(v().cards.map((k) => k.title).join() === '2026,2025,2024' && v().cards[0].sub.startsWith('25 ITEMS'), 'years: one card a year, with how many and where');
  v().cards[1].open();
  assert(v().title === '2025' && v().cards.map((k) => k.title).join() === 'Home,Edinburgh,Serra da Estrela', 'a year opens its months');
  v().cards[1].open();
  assert(v().title === 'July 2025' && v().groups.length === 2, 'a month opens its days');
  v().views.find((o) => o.l === 'All').pick();
  assert(thumbs().length === 48 && v().thumbGrid.includes('repeat(6,'), 'all: every photo, six across');
  for (let i = 0; i < 6; i++) v().zoomOut();
  assert(v().thumbGrid.includes('repeat(10,') && v().thumbGrid.includes('gap:3px'), 'zoomed out: ten across, tighter');
  for (let i = 0; i < 9; i++) v().zoomIn();
  assert(v().thumbGrid.includes('repeat(3,'), 'zoomed in: three across');
  v().viewKey(ev({ key: 'ArrowLeft' }));
  assert(c.state.view === 'days' && c.lastFocus === 'lib-view-days', 'the view group moves with the arrows');
  v().views.find((o) => o.l === 'All').pick();
  // Selection.
  thumbs()[0].click({});
  thumbs()[3].click({ shiftKey: true });
  assert(c.state.sel.length === 4 && v().infoTitle === '4 selected', 'Shift selects a range, and the panel counts it');
  thumbs()[10].click({ ctrlKey: true });
  assert(c.state.sel.length === 5, 'Ctrl adds one more');
  thumbs()[10].click({ ctrlKey: true });
  assert(c.state.sel.length === 4, 'and takes it out again');
  thumbs()[0].click({});
  v().gridKey(ev({ key: 'ArrowRight' })); v().gridKey(ev({ key: 'ArrowDown' }));
  assert(c.state.cursor === thumbs()[4].id.replace('img-', '') && c.lastFocus === 'img-' + c.state.cursor, 'arrows move by one and by a row of three');
  v().gridKey(ev({ key: 'ArrowLeft', shiftKey: true }));
  assert(c.state.sel.length === 2, 'Shift and an arrow extend from where the arrows left the anchor');
  v().nav.find((n) => n.name === 'Favourites').pick(); v().nav.find((n) => n.name === 'Library').pick();
  thumbs()[0].click({}); c.state.anchor = 'gone';
  v().gridKey(ev({ key: 'ArrowRight', shiftKey: true }));
  assert(c.state.sel.length === 2 && c.state.sel[0] === thumbs()[0].id.replace('img-', ''), 'an anchor not on screen: Shift extends from the cursor');
  v().views.find((o) => o.l === 'All').pick();
  v().gridKey(ev({ key: 'a', ctrlKey: true }));
  assert(c.state.sel.length === 48, 'Ctrl A selects all');
  v().gridKey(ev({ key: 'Escape' }));
  assert(c.state.sel.length === 0 && v().noSel, 'Escape selects nothing');
  // Favourites, information, deletion.
  thumbs()[1].click({});
  const id = c.state.sel[0];
  v().gridKey(ev({ key: 'f' }));
  assert(c.state.fav[id] && thumbs()[1].fav && v().infoRows.find((r) => r.k === 'Favourite').v === 'Yes', 'F marks a favourite, the thumbnail and the panel say so');
  v().favSel();
  assert(!c.state.fav[id] && v().favLabel === 'Add to favourites', 'the heart takes it out');
  assert(v().infoRows.map((r) => r.k).join() === 'Taken,Where,Who,With,File,Favourite' && v().infoRows[4].v.startsWith('Pictures/2026/IMG_'), 'information: when, where, who, with what, and the file in Pictures');
  v().gridKey(ev({ key: 'Delete' }));
  assert(thumbs().length === 47 && v().toastShown && v().toast === '1 photo moved to Recently deleted', 'Delete asks nothing, and offers Undo');
  v().undo();
  assert(thumbs().length === 48 && c.state.sel[0] === id && !v().toastShown, 'Undo brings it back, selected');
  thumbs()[2].click({}); v().gridKey(ev({ key: 'Delete' })); flush();
  assert(!v().toastShown && thumbs().length === 47, 'the toast leaves after 8 s');
  v().nav.find((n) => n.name === 'Recently deleted').pick();
  assert(v().title === 'Recently deleted' && thumbs().length === 1 && v().isTrash && v().nav.find((n) => n.name === 'Recently deleted').count === '1', 'Recently deleted holds it, for 30 days');
  thumbs()[0].click({}); v().recover();
  assert(v().none && v().noneTitle === 'Nothing deleted', 'Recover puts it back');
  // Places and search.
  v().nav.find((n) => n.name === 'Favourites').pick();
  assert(thumbs().every((t) => t.fav) && v().subtitle === thumbs().length + ' items', 'Favourites shows the favourites');
  v().nav.find((n) => n.name === 'Memories').pick();
  assert(c.state.status === 'Memories is on board 53', 'Memories, people and places are on board 53');
  v().nav.find((n) => n.name === 'Algarve 2026').pick();
  assert(thumbs().length === 10, 'an album shows its photos');
  v().setQ({ target: { value: 'snow' } });
  assert(v().title === 'Search' && thumbs().length === 2 && v().subtitle === '2 found for “snow”', 'search finds what a photo shows, across the library');
  v().setQ({ target: { value: 'ana lima august' } });
  assert(thumbs().length === 1, 'and people with months, together');
  v().setQ({ target: { value: 'zzz' } });
  assert(v().none && v().noneTitle === 'Nothing found', 'nothing found says what search knows');
}

// 52 · Viewer and editor
{
  const [c, v] = load('ImagesViewer.dc.html');
  const key = (k, extra) => v().stageKey(ev(Object.assign({ key: k }, extra)));
  assert(v().subtitle === 'Monday 3 August 2026, 10:42 · 1 of 6' && v().strip.length === 6, 'the first photo of the day, with the day as a strip');
  key('ArrowLeft');
  assert(v().subtitle.endsWith('6 of 6'), 'Left from the first goes round to the last');
  assert(v().strip[4].filter.includes('brightness') && v().strip[4].label.includes(', edited'), 'an edited photo shows its edit in the strip');
  key('ArrowLeft');
  assert(v().edited && v().photoStyle.includes('saturate(1.20)') && v().frameStyle.includes('height:428px'), 'the edited sunset: its colour and its 16:9 crop');
  key('+'); key('+');
  assert(v().zoomText === '200 %', '+ zooms in');
  key('ArrowRight');
  assert(v().zoomText === '100 %', 'the next photo starts fitted');
  key('f');
  assert(v().favStr === 'true', 'F marks a favourite');
  key('i');
  assert(!v().sideShown, 'I hides the information');
  key('i');
  assert(v().infoRows[0].v === 'Monday 3 August 2026, 20:49' && v().infoRows[1].v === 'Leo Lima', 'information: when and who');
  // Location stays here.
  v().toggleLoc();
  assert(!v().hasLoc && v().locText === 'Removed' && c.state.status.includes('the original file keeps it'), 'remove location: gone here, the original untouched');
  v().toggleLoc();
  v().openShare();
  assert(c.lastFocus === 'share-copy', 'the share sheet takes the focus on its first target');
  v().shareKey(ev({ key: 'Escape' }));
  assert(!v().shareShown && c.lastFocus === 'viewer-share', 'Escape closes it and gives the focus back to Share');
  v().openShare();
  assert(v().shareShown && v().shareLocStr === 'false' && !v().leaves.includes('location'), 'sharing leaves the location out by default');
  v().toggleShareLoc();
  assert(v().leaves.includes('the location'), 'unless switched on, and the sheet says so');
  v().sizes.find((o) => o.l === 'Small').pick();
  assert(v().leaves.includes('1024 px') && v().leaves.endsWith('names stay here'), 'size and what stays are said too');
  v().targets.find((t) => t.l === 'Export…').go();
  assert(!v().shareShown && c.state.status.startsWith('Export…: sent the picture'), 'a target sends it and closes the sheet');
  // Editing.
  key('e');
  assert(v().editing && v().editMode && v().pristine && c.state.status.startsWith('Editing: nothing is written'), 'E edits, from the original');
  v().sliders.find((s) => s.label === 'Light').change({ target: { value: '40' } });
  v().sliders.find((s) => s.label === 'Warmth').change({ target: { value: '30' } });
  assert(v().photoStyle.includes('brightness(1.20)') && v().photoStyle.includes('sepia(0.10)') && !v().pristine, 'light and warmth change the picture');
  v().compareOn();
  assert(v().photoStyle.endsWith('filter:none') && v().editedBadge === 'Original', 'holding Compare shows the original');
  v().compareOff();
  assert(v().photoStyle.includes('brightness(1.20)'), 'letting go shows the edit');
  v().tools.find((o) => o.l === 'Crop').pick();
  v().aspects.find((o) => o.l === 'Square').pick(); v().setTilt({ target: { value: '6' } });
  assert(v().cropGrid && v().frameStyle.includes('width:600px;height:600px') && v().photoStyle.includes('rotate(6deg) scale(1.210)'), 'square, straightened 6°, scaled so no corner shows');
  v().rotate();
  assert(v().photoStyle.includes('rotate(96deg)'), 'rotate turns it a quarter');
  v().doneEdit();
  assert(!v().editing && v().strip[5].label.includes(', edited') && c.state.edits[5].light === 40, 'Done keeps the recipe beside the original');
  key('e'); v().revert(); v().doneEdit();
  assert(!c.state.edits[5] && !v().edited && c.state.status.startsWith('No edits'), 'Revert and Done: the original as it was');
  key('e'); v().sliders[0].change({ target: { value: '80' } }); key('Escape');
  assert(!v().editing && !c.state.edits[5], 'Escape cancels an edit and changes nothing');
}

// 53 · Memories, people and places
{
  const [c, v] = load('ImagesMemories.dc.html');
  assert(v().memories.length === 6 && v().subtitle === '6 memories', 'six memories, made here');
  v().memories[2].play();
  assert(v().playing && v().playLabel === 'Memory: Edinburgh' && v().slideStyle.includes('imgDrift') && c.lastFocus === 'mem-pause', 'a memory plays, drifting, with the focus on Pause');
  flush();
  assert(v().slideText === '2 of 3' && v().slideB, 'after 6 s it moves to the next photo by itself');
  flush();
  assert(v().slideText === '3 of 3', 'and on again');
  v().prevSlide();
  assert(v().slideB && !v().slideA && v().slideText === '2 of 3', 'the previous slide mounts fresh');
  v().togglePause();
  assert(v().slideStyle.includes('paused') && v().pauseText === 'Play', 'Pause holds the drift');
  flush();
  assert(v().slideText === '2 of 3', 'and the slides stay put while paused');
  v().toggleReduce();
  assert(v().slideStyle.includes('imgFade') && !v().slideStyle.includes('imgDrift'), 'with Reduce motion it crossfades and stays still');
  v().playKey(ev({ key: 'Escape' }));
  assert(!v().playing, 'Escape closes it');
  v().memories[0].less();
  assert(v().memories.length === 5 && v().toastShown && v().toast === 'Algarve will come back less often', 'Show less hides it, with Undo');
  v().undo();
  assert(v().memories.length === 6 && !v().toastShown, 'Undo brings it back');
  // People: asked first.
  v().tabs.find((o) => o.l === 'People & pets').pick();
  assert(v().askFaces && !v().facesOn && v().subtitle === 'Faces are not grouped', 'faces are not grouped until you say yes');
  v().notNow();
  assert(v().askFaces, 'Not now keeps them ungrouped');
  v().allowFaces();
  assert(v().facesOn && v().faces.length === 7 && v().faces.filter((f) => f.name === 'Add a name').length === 2, 'grouped: four named, two to name, one pet');
  v().faces.find((f) => f.name === 'Add a name').pick();
  assert(v().unnamed && v().personTitle === 'Who is this?', 'an unnamed group asks who it is');
  v().saveName();
  assert(c.state.status === 'Type a name first', 'an empty name is refused');
  v().setNameDraft({ target: { value: 'Inês Rocha' } }); v().nameKey(ev({ key: 'Enter' }));
  assert(v().personTitle === 'Inês Rocha' && v().subtitle === '6 named · 1 to name', 'named in place');
  assert(v().noPick, 'Not this person waits for a photo');
  v().personPhotos[2].pick(); v().notThem();
  assert(v().personPhotos.length === 7 && c.state.status.startsWith('Taken out of Inês Rocha'), 'Not this person takes it out');
  v().turnOff();
  assert(v().askFaces && Object.keys(c.state.names).length === 0, 'turning it off deletes the groups and the names');
  // Places.
  v().tabKey(ev({ key: 'ArrowRight' }));
  assert(v().isPlaces && c.lastFocus === 'mem-tab-places', 'the tabs move with the arrows');
  assert(v().pins.length === 6 && v().placeTitle === 'Algarve' && v().placeSub === '10 photos', 'zoomed in: a pin a place');
  v().mapOut();
  assert(v().pins.map((p) => p.name + ' ' + p.count).join() === 'Scotland 6,Portugal 23,Spain 4' && v().placeTitle === 'Portugal', 'zoomed out: places gather by region, the choice follows');
  v().pins.find((p) => p.name === 'Spain').key(ev({ key: 'Enter' }));
  assert(v().placeTitle === 'Spain' && v().placePhotos.length === 3, 'a pin opens with Return too');
  v().mapIn();
  assert(v().placeTitle === 'Seville' && v().pins.length === 6, 'zooming in again lands on a place in that region');
}
if (!BATCHED) require('child_process').execFileSync(process.execPath, [__filename], { env: Object.assign({}, process.env, { BATCHED: '1' }), stdio: 'inherit' });
if (!BATCHED) console.log('ALL PASS');
