/*
 * A synthetic backup program for the console. Its answers are the samples of crates/anima-os-backup, which the
 * runner adds as fixture.backupSamples, moved to the present. It refuses arguments that the contract does not name.
 * Its work is made from the sample of crates/anima-os-session, which a test of the session compares with its answer.
 */
(() => {
  const SAMPLE_COPY = 1798514100;
  const SAMPLE_RETRY = 1798515000;
  // The program does not have `first` and `next` of the copies yet: the page needs them for a list that is cut.
  // The arguments of each operation. Their kinds are in operations.json.
  const operations = {
    'backup-status': [], 'backup-jobs': [], 'backup-places': [], 'backup-plan': ['thing'],
    'backup-copies': ['thing', 'newest', 'first'], 'backup-files': ['copy', 'path', 'first'],
    'backup-place-add': ['fileSystem', 'name'], 'backup-place-forget': ['place', 'confirmed'],
    'backup-key-create': ['place'], 'backup-key-check': ['place', 'recoveryKey'],
    'backup-run-all': ['place'], 'backup-cancel': ['job'],
    'backup-restore': ['copy', 'thing', 'path'], 'backup-test': ['place'],
    'backup-adopt': ['fileSystem', 'name', 'recoveryKey'], 'backup-take-over': ['place', 'confirmed'],
    'backup-cleanup-agree': ['place', 'confirmed'], 'backup-people': ['copy'], 'backup-people-restore': ['copy'],
  };

  const now = () => Math.floor(Date.now() / 1000);
  /** The last quarter past three of this computer is the time of the newest sample copy. */
  function shift() {
    const night = new Date();
    night.setHours(3, 15, 0, 0);
    if (night > new Date()) night.setDate(night.getDate() - 1);
    return Math.floor(night / 1000) - SAMPLE_COPY;
  }
  /** Between the hour of the copies and the time of the sample, the next copy is the one of tomorrow. */
  const later = at => Number.isInteger(at) && at < now() ? at + 86400 : at;
  function present(value, delta = shift()) {
    if (Array.isArray(value)) return value.map(entry => present(entry, delta));
    if (value && typeof value === 'object') return Object.fromEntries(Object.entries(value).map(([key, entry]) => [key, key === 'nextAt' ? later(present(entry, delta)) : present(entry, delta)]));
    if (value === SAMPLE_RETRY) return now() + 900;
    return Number.isInteger(value) && value > 1.79e9 && value < 1.81e9 ? value + delta : value;
  }
  const sample = name => present(structuredClone(fixture.backupSamples[name].data));

  const sent = fixture.sessionSamples['backup-jobs'];
  /** Sets members of a row. The session sends only the members of its sample, so another one is a mistake of the test. */
  function change(row, rest) {
    const strange = Object.keys(rest).filter(name => !Object.hasOwn(sent.jobs[0], name));
    if (strange.length) throw Error(`The session does not send: ${strange.join(', ')}`);
    return Object.assign(row, rest);
  }
  let work = 0;
  const job = (kind, subject, rest = {}) => change(structuredClone(sent.jobs.find(row => row.kind === kind && row.state === 'running')),
    {id: `0199b1c2-9f40-7d11-a2b3-${String(++work).padStart(12, '0')}`, subject, createdAt: now(), updatedAt: now(), ...rest});
  const end = (row, state, error = null) => change(row, {state, error, active: state === 'failed', canCancel: false, progress: null, updatedAt: now()});
  // The recovery key is held as numbers, so that a search for its text finds only what the console kept.
  const secret = () => String.fromCharCode(...fixture.backups.keyCodes);
  const codes = text => [...text].map(letter => letter.charCodeAt(0));

  const counting = done => ({done, total: fixture.backups.status.things.length, unit: 'things'});
  /** A copy that did not fit means a drive that is nearly full. The samples keep one size for each state. */
  function fillDrives({status, places}) {
    const full = new Set(status.things.filter(entry => entry.reason === 'no_space').map(entry => entry.place));
    const drives = new Set(status.places.filter(place => full.has(place.id)).map(place => place.drive.fileSystem));
    for (const drive of [...status.places.map(place => place.drive), ...places.places.map(place => place.drive), ...places.candidates]) {
      if (drives.has(drive.fileSystem)) drive.freeBytes = 3_100_000_000;
    }
  }

  fixture.useBackups = name => {
    const status = sample('status-' + name);
    fixture.backups = {status, plan: sample('plan'), places: sample('place-list'), copies: {...sample('copies'), more: 0}, files: sample('files'), people: sample('people'),
      jobs: [], calls: [], keyCodes: codes('ANMA-0000-SAMP-1E00-N0TA-REA1-KEY0-0000')};
    // The sample names places that no status has.
    const known = id => status.places.some(place => place.id === id);
    const {copies} = fixture.backups;
    Object.assign(copies, {away: copies.away.filter(known), unreachable: copies.unreachable.filter(entry => known(entry.place))});
    fillDrives(fixture.backups);
    const running = status.things.findIndex(entry => entry.job);
    if (running >= 0) fixture.backups.jobs.push(job('backup', status.places[0].name, {id: status.things[running].job, step: 'copying', progress: counting(running)}));
  };
  /** The work exactly as the session sends it. */
  fixture.sampleWork = () => { fixture.backups.jobs = present(structuredClone(sent.jobs)); };
  // One row for each thing here, so its copy is its newest one.
  fixture.homeBackups = () => {
    const {status, plan} = fixture.backups;
    const times = status.things.map(entry => entry.copiedAt);
    const kinds = plan.notCovered.filter(entry => entry.kind !== 'folders');
    return {state: 'known', at: now(), value: {state: status.state === 'not_tested' && status.places.some(place => place.test.state === 'failed') ? 'test_failed' : status.state, copiedAt: times.every(Boolean) ? Math.min(...times) : null, nextAt: status.schedule.nextAt,
      notCovered: kinds.some(entry => entry.names === null) ? null : kinds.reduce((sum, entry) => sum + entry.names.length, 0)}};
  };
  /** One thing of the job ends. The next one follows in the same job, and a reason of any makes the job fail. */
  fixture.finishThing = (reason = null) => {
    const {status, jobs} = fixture.backups;
    const at = status.things.findIndex(row => row.job);
    const entry = status.things[at];
    const mine = jobs.find(row => row.id === entry.job);
    const next = status.things[at + 1];
    Object.assign(entry, {state: reason ?? 'ok', job: null, reason, copiedAt: reason ? entry.copiedAt : now()});
    mine.progress = counting(at + 1);
    if (next) return Object.assign(next, {state: 'running', job: mine.id});
    const bad = status.things.find(row => row.reason);
    end(mine, bad ? 'failed' : 'succeeded', bad?.reason.replaceAll('_', '-'));
    status.state = bad?.state ?? 'ok';
  };
  /** The restore ends and its files are in a new folder. */
  fixture.finishRestore = () => {
    const {jobs, status} = fixture.backups;
    const done = jobs.find(entry => entry.kind === 'backup-restore');
    end(done, 'succeeded');
    const server = fixture.backups.restoring === 'server';
    const folder = '0199b1d0-3333-7aaa-8bbb-000000000003';
    status.restored.push({job: done.id, thing: fixture.backups.restoring, folder: server ? null : folder, name: server ? null : `${done.subject} (restored 2026-12-29)`,
      path: server ? `/persist/anima-backup/restores/${done.id}` : `/persist/folders/${folder}/data`, at: now()});
  };

  const refuse = text => { throw Error(text); };
  const placeOf = args => fixture.backups.status.places.find(entry => entry.id === args.place) ?? refuse('This place is not known.');
  const agreed = args => args.confirmed === true || refuse('This was not confirmed.');
  const opens = args => args.recoveryKey === secret() || refuse('This key does not open the copies.');

  const answers = {
    'backup-status': () => fixture.backups.status, 'backup-places': () => fixture.backups.places, 'backup-plan': () => fixture.backups.plan,
    'backup-copies'({thing, newest, first = 0}) {
      const {copies, part = 1000} = fixture.backups;
      const all = copies.copies.filter((entry, at, list) => (!thing || entry.thing === thing) && (!newest || list.findIndex(other => other.thing === entry.thing) === at));
      const left = Math.max(0, all.length - first - part);
      return {...copies, copies: all.slice(first, first + part), ...left ? {more: left, next: first + part} : {}};
    },
    'backup-files': ({path, first}) => first ? {...fixture.backups.files, path, entries: [{name: 'zebra.jpg', path: '/zebra.jpg', kind: 'file', bytes: 9}], next: null}
      : {...fixture.backups.files, path, entries: path === '/' ? [{name: '2026', path: '/2026', kind: 'dir', bytes: 0}] : fixture.backups.files.entries, next: path === '/' ? 1000 : null},
    'backup-place-add'({name}) {
      const {forgotten} = fixture.backups;
      if (forgotten) {
        Object.assign(fixture.backups, {status: forgotten, forgotten: null});
        return {place: Object.assign(forgotten.places[0], {name})};
      }
      fixture.backups.places.places = [];
      fixture.backups.status = sample('status-needs-key');
      const [place] = fixture.backups.status.places;
      place.name = name;
      return {place};
    },
    'backup-key-create'(args) {
      const {recoveryKey} = placeOf(args);
      if (['checked', 'ask_again'].includes(recoveryKey.state)) recoveryKey.pending = true;
      else recoveryKey.state = 'not_checked';
      return {place: args.place, recoveryKey: secret(), warning: ''};
    },
    'backup-key-check'(args) {
      opens(args);
      const {status} = fixture.backups;
      Object.assign(placeOf(args), {state: 'ready', recoveryKey: {state: 'checked', checkedAt: now(), pending: false}});
      if (status.state !== 'not_set_up') return {place: args.place, checkedAt: now(), nextAt: status.schedule.nextAt, warning: ''};
      status.state = 'waiting';
      status.schedule.nextAt = sample('status-healthy').schedule.nextAt;
      for (const entry of status.things) Object.assign(entry, {state: 'waiting', nextAt: status.schedule.nextAt});
      return {place: args.place, checkedAt: now(), nextAt: status.schedule.nextAt, warning: ''};
    },
    'backup-run-all'(args) {
      const {status, jobs} = fixture.backups;
      if (status.things.some(entry => entry.job)) refuse('Another job is using these copies.');
      const started = job('backup', placeOf(args).name, {step: 'copying', progress: counting(0)});
      jobs.push(started);
      Object.assign(status.things.find(entry => entry.place === args.place), {state: 'running', job: started.id});
      status.state = 'running';
      return {job: started.id};
    },
    'backup-cancel'({job: id}) {
      const {status, jobs} = fixture.backups;
      change(end(jobs.find(entry => entry.id === id), 'cancelled'), {cancelRequested: true});
      // Between two things of the job, no thing has it.
      const entry = status.things.find(row => row.job === id);
      if (entry) Object.assign(entry, {state: 'failed', job: null, reason: 'cancelled'});
      if (entry && !status.things.some(row => row.job)) status.state = 'failed';
      return {job: id, cancelRequested: true};
    },
    'backup-restore'({thing}) {
      const started = job('backup-restore', fixture.backups.status.things.find(entry => entry.thing === thing)?.name ?? 'Shared folder');
      fixture.backups.restoring = thing;
      fixture.backups.jobs.push(started);
      return {job: started.id};
    },
    'backup-test'(args) {
      const {test, cleanup} = sample('status-healthy').places[0];
      Object.assign(placeOf(args), {test: {state: 'files_checked', at: now(), nextAt: now() + 30 * 86400, things: test.things.map(entry => ({...entry, at: now()}))}, cleanup});
      if (fixture.backups.status.state === 'not_tested') fixture.backups.status.state = 'ok';
      return {job: '0199b1c2-9f40-7d11-a2b3-1c2d3e4f5a6b'};
    },
    'backup-adopt'(args) {
      opens(args);
      const found = sample('adopt');
      const known = fixture.backups.status.places.find(place => place.access === 'read_only' && place.drive.fileSystem === args.fileSystem);
      if (known) return {...found, place: Object.assign(known, {state: 'ready'})};
      fixture.backups.status.places = [found.place];
      return found;
    },
    'backup-take-over'(args) {
      agreed(args);
      placeOf(args).access = 'read_write';
      return {place: placeOf(args)};
    },
    'backup-place-forget'(args) {
      agreed(args);
      fixture.backups.forgotten = fixture.backups.status;
      Object.assign(fixture.backups.places.candidates[0], {holdsCopies: true, problem: null});
      fixture.backups.places.places = [];
      fixture.backups.status = sample('status-no-place');
      return {forgotten: true};
    },
    'backup-cleanup-agree'(args) {
      agreed(args);
      placeOf(args).cleanup.state = 'scheduled';
      return {job: '0199b1c2-9f40-7d11-a2b3-1c2d3e4f5a6b'};
    },
    'backup-people': ({copy}) => fixture.backups.peopleProblem ? refuse(fixture.backups.peopleProblem) : {...fixture.backups.people, copy},
    'backup-people-restore'() {
      const {people} = fixture.backups;
      if (people.present) refuse('This server has people already. Remove them first, or add the others by hand.');
      people.present = people.people.length;
      const state = fixture.sharing.network ? 'on' : 'no_network';
      return {state, words: fixture.sharingWords[state]};
    },
    'backup-jobs': () => ({...sent, jobs: fixture.backups.jobs.filter(row => row.active || row.kind === 'backup-restore' && row.state === 'succeeded')}),
  };

  /** Null for an operation of another part. The record of the calls never holds the key. */
  fixture.answerBackup = (op, args) => {
    if (!fixture.backups || !Object.hasOwn(answers, op)) return null;
    const {recoveryKey, ...rest} = args;
    fixture.backups.calls.push({op, args: rest});
    try {
      if (fixture.failBackups?.includes(op)) refuse(fixture.backupsAbsent ? 'This version of Anima OS does not make backups.' : 'The backups are unavailable.');
      const extra = Object.keys(args).filter(name => !(operations[op] ?? []).includes(name));
      if (extra.length) refuse(`Unknown argument: ${extra.join(', ')}`);
      return {value: structuredClone(answers[op](args))};
    } catch (error) {
      return {error: error.message};
    }
  };
})();
