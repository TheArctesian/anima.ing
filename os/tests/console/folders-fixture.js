/*
 * Synthetic shared folders and copies from old drives and servers. The names of the members come from
 * crates/anima-os-folders and crates/anima-os-session, and folder-answers.mjs compares them with real answers. An argument that the session does not know is refused.
 */
(() => {
  const GIB = 1024 ** 3;
  const operations = {
    folders: [], 'folder-details': ['folder'], 'folder-files': ['folder', 'path', 'after'], 'folder-create': ['name', 'limitBytes', 'requestId'],
    'folder-rename': ['folder', 'name'], 'folder-set-limit': ['folder', 'limitBytes'], 'folder-undelete': ['folder'], 'folder-point-add': ['folder'],
    'folder-point-restore': ['folder', 'point', 'name', 'requestId'], 'folder-make-directory': ['folder', 'path'], 'folder-move-file': ['folder', 'from', 'to'],
    'folder-remove': ['folder', 'confirm', 'confirmed'], 'folder-purge': ['folder', 'confirm', 'confirmed'],
    'folder-point-remove': ['folder', 'point', 'confirm', 'confirmed'], 'folder-file-remove': ['folder', 'path', 'kind', 'confirm', 'confirmed'],
    'bring-status': [], 'bring-sources': [], 'bring-probe': ['address'], 'bring-browse': ['source', 'path', 'after'],
    'bring-start': ['requestId', 'source', 'items', 'folder'], 'bring-approve': ['job'], 'bring-pause': ['job'], 'bring-resume': ['job'],
    'bring-cancel': ['job'], 'bring-dismiss': ['job'],
  };
  const now = () => Math.floor(Date.now() / 1000);
  const today = hours => Math.floor(new Date().setHours(0, 0, 0, 0) / 1000) + hours * 3600 - 86400;
  let made = 0;
  const identity = () => `0199b200-0000-7000-8000-${String(++made).padStart(12, '0')}`;
  const refuse = text => { throw Error(text); };
  const file = (name, bytes, changedAt = today(12)) => ({name, kind: 'file', bytes, changedAt});
  const directory = (name, entries = {}) => ({name, kind: 'folder', bytes: null, changedAt: today(9), entries});
  const tree = list => Object.fromEntries(list.map(entry => [entry.name, entry]));

  const folder = (name, limit, used, rest = {}) => ({id: identity(), name, limitBytes: limit * GIB, usedBytes: used === null ? null : Math.round(used * GIB), createdAt: today(-900),
    removed: null, list: [], top: directory('', {}), ...rest});
  const point = (hours, kind = 'manual', complete = true) => ({id: identity(), createdAt: hours === null ? null : today(hours), kind, complete});
  const photos = () => folder('Family photos', 500, 212.4, {list: [point(20), point(-60), point(-400)], top: directory('', tree([
    directory('2024', tree([file('beach.jpg', 4_200_000)])), directory('2025', tree([directory('Summer', tree([file('lake.jpg', 3_900_000)]))])), directory('Scans'),
    file('Album list.txt', 2_048), file('Grandma at the lake.jpg', 5_812_331), file('Wedding film.mp4', 3_812_331_520), {name: 'old link', kind: 'other', bytes: null, changedAt: null}]))});

  const job = (state, rest = {}) => ({id: identity(), state, from: {kind: 'server', name: '192.168.1.20'}, folder: null, items: ['photos', 'films'], skipped: ['photos/cache'], placed: [],
    check: null, changed: null, cut: false, cancelling: false, done: null, error: null, createdAt: now() - 600, endedAt: null, ...rest});
  const checked = rest => ({files: 48_210, bytes: Math.round(182.6 * GIB), freeBytes: Math.round(287.6 * GIB), fits: true, leftCount: 3,
    left: [{path: 'photos/old.sock', code: 'special'}, {path: 'photos/Desktop link', code: 'link'}, {path: 'photos/a:b.txt', code: 'bad_path'}],
    warnings: [], words: {special: 'It is not an ordinary file.', link: 'It is a link to another place.', bad_path: 'Its name or its place cannot be used here.'}, ...rest});

  fixture.useFolders = (name = 'few') => {
    const few = [photos(), folder('Films', 2000, 1912.5, {list: [point(4, 'daily')]}), folder('Papers', 50, 1.2)];
    const old = folder('Old scans', 100, 14.2, {removed: {at: today(-200), lastDay: null, days: 0, eraseBegan: false}});
    const lists = {few: [...few, old], none: [], busy: [...few, folder('Music', 200, 61.9, {list: [point(-30, 'daily')]}), old],
      many: Array.from({length: 100}, (_, at) => folder(`Folder ${String(at + 1).padStart(3, '0')}`, 100, at % 7 ? at : null))};
    delete fixture.lateFolders;
    fixture.folders = {all: lists[name], calls: [], jobs: [], signIns: [], page: 200, signIn: true, goes: 0, changeSeconds: null,
      room: {state: 'enough', since: today(-300), freeBytes: Math.round(1287.6 * GIB), lowBelowBytes: 50 * GIB, enoughAboveBytes: Math.round(62.5 * GIB)}, passwordCodes: [],
      drives: [{id: 'usb-1', name: 'Red drive', filesystem: 'ntfs', bytes: 2000 * GIB, model: 'WD Elements', usable: true, reason: null},
        {id: 'usb-2', name: '', filesystem: 'exfat', bytes: 64 * GIB, model: null, usable: true, reason: null},
        {id: 'usb-3', name: 'Backup', filesystem: 'apfs', bytes: 1000 * GIB, model: 'Samsung T7', usable: false, reason: 'This server cannot read a drive that a Mac formatted this way.'}],
      source: directory('', tree([directory('photos', tree([directory('2023'), directory('2024'), directory('cache')])), directory('films', tree([directory('Comedy')])), directory('homes')]))};
    if (name === 'busy') fixture.folders.jobs.push(job('copying', {folder: few[0].id, check: checked(), done: {files: 20_100, bytes: Math.round(76.7 * GIB)}}));
  };
  /** One copy in a state, for the pages that only show it. */
  fixture.folderJob = (state, rest = {}) => {
    const next = job(state, {folder: fixture.folders.all[0].id, ...state === 'checking' ? {} : {check: checked()}, ...rest});
    fixture.folders.jobs = [next];
    return next;
  };
  fixture.checkedCopy = checked;

  const folderOf = id => fixture.folders.all.find(entry => entry.id === id) ?? refuse('This is no longer there. Refresh the page.');
  const jobOf = id => fixture.folders.jobs.find(entry => entry.id === id) ?? refuse('This is no longer there. Refresh the page.');
  const newest = list => Math.max(0, ...list.map(entry => entry.createdAt ?? 0)) || null;
  const view = ({list, top, requestId, daily, ...entry}) => ({...entry, path: `/persist/folders/${entry.id}/data`, filesId: 60600, access: [], points: list.length,
    ...fixture.folders.oldList ? {} : {lastPointAt: newest(list), daily: {lastAt: newest(list.filter(entry => entry.kind === 'daily')), missed: null, removedForSpace: 0, removedForSpaceAt: null, ...daily}}});
  const confirmed = (args, name) => args.confirmed === true && args.confirm === name || refuse('The typed name is not the same. Type it again.');
  /** A large folder can need more than one go. */
  const unfinished = words => { if (fixture.folders.goes-- > 0) refuse(`Part of it is erased. ${words} again to go on.`); };
  const free = (name, own) => fixture.folders.all.some(entry => entry.id !== own && !entry.removed && entry.name.toLowerCase() === name.toLowerCase()) && refuse('Something else already has this name. Choose another name.');
  const enter = (top, path) => path.split('/').filter(Boolean).reduce((at, name) => at.entries?.[name] ?? refuse('This is no longer there. Refresh the page.'), top);
  const split = path => [path.slice(0, Math.max(0, path.lastIndexOf('/'))), path.slice(path.lastIndexOf('/') + 1)];
  const add = (requestId, name, limitBytes, rest = {}) => {
    const before = requestId && fixture.folders.all.find(entry => entry.requestId === requestId);
    if (before) return {id: before.id};
    free(name);
    const next = {...folder(name, 1, 0, rest), limitBytes, createdAt: now(), requestId};
    fixture.folders.all.push(next);
    return {id: next.id};
  };
  const typed = () => String.fromCharCode(...fixture.folders.passwordCodes);
  const listed = entry => ({name: entry.name, kind: entry.kind, bytes: entry.bytes, changedAt: entry.changedAt});
  const ordered = at => Object.values(at.entries ?? {}).sort((a, b) => (a.kind !== 'folder') - (b.kind !== 'folder') || (a.name < b.name ? -1 : 1));

  /** An old server lets a person in with the name and the password only. */
  function signedIn(source) {
    if (source.kind !== 'server' || !fixture.folders.signIn) return;
    fixture.folders.signIns.push({name: source.name, password: source.password === null ? null : source.password === typed()});
    if (source.name !== 'sam' || source.password !== typed()) refuse('The old server did not accept this name and password.');
  }
  const notNow = () => refuse('This work cannot do that now. Refresh the page.');
  const move = (state, rest = {}) => args => { if (jobOf(args.job).cancelling) notNow(); Object.assign(jobOf(args.job), {state, ...rest}); return {}; };

  const answers = {
    // While a change runs, the list has the folders as they were before it.
    folders: () => ({folders: (fixture.folders.shown ?? fixture.folders.all).map(view), ...fixture.folders.oldList ? {} : {room: fixture.folders.room, changeSeconds: fixture.folders.changeSeconds}}),
    'folder-details': args => ({folder: view(folderOf(args.folder)), points: folderOf(args.folder).list}),
    'folder-files'({folder: id, path, after}) {
      const at = enter(folderOf(id).top, path);
      const all = ordered(at);
      const start = after == null ? 0 : all.findIndex(entry => `at/${entry.name}` === after) + 1;
      const part = all.slice(start, start + fixture.folders.page);
      return {entries: part.map(listed), next: start + part.length < all.length ? `at/${part.at(-1).name}` : null, unreadable: at.unreadable ?? 0, hidden: at.hidden === undefined ? 0 : at.hidden};
    },
    'folder-create': args => add(args.requestId, args.name, args.limitBytes),
    'folder-rename'(args) { free(args.name, args.folder); folderOf(args.folder).name = args.name; return {}; },
    'folder-set-limit'(args) {
      const entry = folderOf(args.folder);
      if (args.limitBytes < entry.usedBytes) refuse('There is not enough space.');
      entry.limitBytes = args.limitBytes;
      return {};
    },
    'folder-undelete'(args) { if (folderOf(args.folder).removed.eraseBegan) refuse('Part of this folder is erased already, so it cannot be put back.'); free(folderOf(args.folder).name, args.folder); folderOf(args.folder).removed = null; return {}; },
    'folder-point-add'(args) { const next = {...point(0), createdAt: now()}; folderOf(args.folder).list.push(next); return {id: next.id}; },
    'folder-point-restore': args => add(args.requestId, args.name, folderOf(args.folder).limitBytes, {usedBytes: folderOf(args.folder).usedBytes}),
    'folder-make-directory'(args) {
      const [above, name] = split(args.path);
      const at = enter(folderOf(args.folder).top, above);
      if (at.entries[name]) refuse('Something else already has this name. Choose another name.');
      at.entries[name] = directory(name);
      return {};
    },
    'folder-move-file'(args) {
      const {top} = folderOf(args.folder);
      const [[from, old], [to, name]] = [split(args.from), split(args.to)];
      if (enter(top, to).entries[name]) refuse('Something else already has this name. Choose another name.');
      enter(top, to).entries[name] = {...enter(top, args.from), name};
      delete enter(top, from).entries[old];
      return {};
    },
    'folder-remove'(args) { confirmed(args, folderOf(args.folder).name); folderOf(args.folder).removed = {at: now(), lastDay: null, days: 0, eraseBegan: false}; return {}; },
    'folder-purge'(args) { confirmed(args, folderOf(args.folder).name); folderOf(args.folder).removed.eraseBegan = true; unfinished('Choose Erase now'); fixture.folders.all = fixture.folders.all.filter(entry => entry.id !== args.folder); return {}; },
    'folder-point-remove'(args) { const entry = folderOf(args.folder); confirmed(args, entry.name); entry.list = entry.list.filter(other => other.id !== args.point); return {}; },
    'folder-file-remove'(args) {
      const [above, name] = split(args.path);
      confirmed(args, name);
      const {entries} = enter(folderOf(args.folder).top, above);
      if (args.kind !== entries[name]?.kind) refuse('This changed since you looked. Look at it again before you remove it.');
      unfinished('Remove it');
      delete entries[name];
      return {};
    },
    'bring-status'() {
      // The program accepts a cancel at once and stops later, so the first reading after it still has the job.
      for (const entry of fixture.folders.jobs) if (entry.cancelling && entry.stopping-- <= 0) Object.assign(entry, {state: 'cancelled', cancelling: false, endedAt: now(), done: entry.placed.length ? entry.done : null});
      return {jobs: fixture.folders.jobs.map(({stopping, ...entry}) => entry), unreadable: fixture.folders.lost === undefined ? 0 : fixture.folders.lost};
    },
    'bring-sources': () => ({drives: fixture.folders.drives}),
    'bring-probe': args => args.address.startsWith('192.168.') ? {address: args.address, services: ['smb']} : refuse('This address is not on your home network. Enter the address that the old server has at home.'),
    'bring-browse'(args) {
      signedIn(args.source);
      const rest = ordered(enter(fixture.folders.source, args.path)).filter(({name}) => !args.after || name > args.after);
      const part = rest.slice(0, fixture.folders.page);
      return {entries: part.map(({name}) => ({name, kind: 'folder', bytes: null})), next: rest.length > part.length ? part.at(-1).name : null, unreadable: enter(fixture.folders.source, args.path).unreadable ?? 0};
    },
    'bring-start'(args) {
      signedIn(args.source);
      if (!args.items.length || args.items.some(({path, skip}) => path === '' && (args.source.kind !== 'drive' || args.items.length > 1) || skip.some(part => !part || path && !part.startsWith(`${path}/`)))) refuse('This name or place cannot be used.');
      const drive = fixture.folders.drives.find(entry => entry.id === args.source.id);
      const next = job('checking', {id: args.requestId, folder: args.folder, items: args.items.map(({path}) => path), skipped: args.items.flatMap(({skip}) => skip), from: {kind: args.source.kind, name: drive ? drive.name : args.source.address}, createdAt: now()});
      fixture.folders.jobs.push(next);
      return {job: next.id};
    },
    'bring-approve': move('copying', {changed: null, error: null, done: null}), 'bring-pause': move('paused'), 'bring-resume'(args) { if (!['paused', 'interrupted'].includes(jobOf(args.job).state)) notNow(); return move('copying')(args); },
    'bring-cancel'(args) { const entry = jobOf(args.job); if (['done', 'failed', 'cancelled'].includes(entry.state)) notNow(); Object.assign(entry, {cancelling: true, stopping: 1}); return {}; },
    'bring-dismiss'(args) { fixture.folders.jobs = fixture.folders.jobs.filter(entry => entry !== jobOf(args.job)); return {}; },
  };

  /** Null for an operation of another part. The record of the calls says that there was a password, and never which. */
  fixture.answerFolders = (op, args) => {
    if (!Object.hasOwn(answers, op)) return null;
    const {source, ...rest} = args;
    fixture.folders.calls.push({op, args: source ? {...rest, source: {...source, ...'password' in source ? {password: source.password !== null} : {}}} : rest});
    const delay = fixture.folderDelays?.[op];
    try {
      if (fixture.failFolders?.[op]) refuse(fixture.failFolders[op]);
      const extra = Object.keys(args).filter(name => !operations[op].includes(name));
      if (extra.length) refuse(`Unknown argument: ${extra.join(', ')}`);
      const value = structuredClone(answers[op](args));
      if (fixture.lateFolders?.[op]) refuse(fixture.lateFolders[op]); // The change is made, and its answer came too late.
      return {delay, value};
    } catch (error) {
      return {delay, error: error.message};
    }
  };
  fixture.folderOperations = Object.keys(operations);
  fixture.useFolders();
})();
