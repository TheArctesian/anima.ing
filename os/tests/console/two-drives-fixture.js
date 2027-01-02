// Two-drive protection: the answers of `drives`, `drive-job`, `drive-plan` and the changes, with the members of
// crates/anima-os-storage (drives.rs, protection/plan, protection/job/status.rs) and crates/anima-os-session (storage/protection.rs).
(() => {
  const TB = 1000 ** 4;
  const MIB = 1024 ** 2;
  /** The system partition, as plan/space.rs makes it: the installer takes everything, a new drive keeps one percent free. */
  const whole = bytes => Math.floor(bytes / MIB) - 1026;
  const added = (bytes, least) => Math.max(whole(bytes) - Math.floor(bytes / 100 / MIB), least);
  const PLAN = 'ab'.repeat(32);
  const one = (rest = {}) => driveReading('5f0c2a9be1d34786', 'Samsung SSD 870', {serial: 'S5Y1NJ0R4417A', role: 'system', ...rest});
  const two = (rest = {}) => driveReading('0a1b2c3d4e5f6071', 'WD Red SA500', {serial: 'WD-22A0F81C9E3', role: 'system', ...rest});
  const spare = (rest = {}) => two({role: 'unused', bytes: TB, ...rest});
  const gone = () => two({role: 'missing', health: 'missing', reason: 'not-connected', ofSystem: true, temperatureC: null});
  const old = (rest = {}) => spare({id: '0a1b2c3d4e5f6072', bytes: 128 * GB, ...rest});
  const work = (kind, phase, rest = {}) => ({id: '019b0000-0000-7000-8000-000000000001', kind, phase, percent: null, startedAt: iso(1200), endedAt: null, error: null, corrected: 0, ...rest});
  const stopped = (kind, phase, code, message = 'text of the program') => work(kind, phase, {endedAt: iso(120), error: {code, message}});
  /** New objects each time, so that no check changes the drives of a later one. */
  const scenes = () => ({
    single: ['none', [one()], 'single'],
    off: ['none', [one(), spare({model: 'Small stick', bytes: 8e9})], 'single'],
    ready: ['none', [one(), spare()], 'single'],
    working: ['converting', [one(), two()], 'single', work('protect', 'balancing', {percent: 38})],
    protected: ['protected', [one(), two()], 'both'],
    alone: ['degraded', [one(), gone()], 'alone'],
    returned: ['degraded', [one(), old(), gone()], 'alone'],
    replaceable: ['degraded', [one(), spare({id: '77aa77aa77aa77aa', model: 'Crucial <MX500>', serial: '2230E64A9B1C', bytes: 2 * TB}), gone()], 'alone'],
    repairing: ['repairing', [one(), two()], 'alone', work('replace', 'joining', {percent: 62})],
    comparing: ['repairing', [one(), two()], 'both', work('check', 'checking', {percent: 12})],
    differ: ['degraded', [one(), two()], 'both'],
    unfinished: ['converting', [one(), two()], 'both'],
    unknown: ['unknown', [one(), two()], 'unknown'],
    failed: ['converting', [one(), two()], 'joining', stopped('protect', 'balancing', 'not-mirrored')],
    readonly: ['repairing', [one(), two()], 'alone', stopped('replace', 'joining', 'server-read-only', 'The new drive was lost, and the server cannot save anything until it restarts.')],
    lost: ['degraded', [one(), gone()], 'alone', stopped('replace', 'joining', 'new-drive-lost')],
  });

  fixture.useTwoDrives = name => {
    const [state, drives, start, operation = null] = scenes()[name];
    fixture.drives = driveReport(drives);
    fixture.drives.protection = {state, canLose: state === 'protected' ? 1 : 0};
    if (name === 'readonly') fixture.drives.readOnly = true;
    fixture.twoDrives = {job: {schema: 1, operation, start}, calls: [], refuse: {}, erase: {}, warnings: [], holds: 'files'};
  };
  fixture.driveWork = {work, stopped, PLAN};

  function plan({kind, drive: id}) {
    const drive = fixture.drives.drives.find(entry => entry.id === id);
    const first = whole(fixture.drives.drives.find(entry => entry.role === 'system').bytes);
    const second = added(drive.bytes, kind === 'replace' ? first : 0);
    const unused = Math.abs(first - second) * MIB;
    return {schema: 1, plan: PLAN, expiresAt: iso(-600), erase: [{model: drive.model, serial: drive.serial, bytes: drive.bytes, holds: fixture.twoDrives.holds}],
      usableAfter: Math.min(first, second) * MIB, unused, warnings: [...fixture.twoDrives.warnings, ...unused ? ['space-unused'] : []]};
  }
  const begin = kind => {
    fixture.twoDrives.job.operation = work(kind, 'marking');
    return {schema: 1, operation: fixture.twoDrives.job.operation};
  };
  const answers = {
    'drive-job': () => fixture.twoDrives.job,
    'drive-look'() { fixture.twoDrives.found?.(); fixture.drives.readAt = iso(); return {}; },
    'drive-plan': plan,
    'drive-erase': ({kind}) => begin(kind),
    'drive-resume': () => begin(fixture.twoDrives.job.operation?.kind ?? 'check'),
  };

  fixture.answerDrives = (op, args) => {
    if (!Object.hasOwn(answers, op)) return undefined;
    if (!fixture.twoDrives) return op === 'drive-job' ? {value: {schema: 1, operation: null, start: 'single'}} : {value: {}};
    fixture.twoDrives.calls.push({op, args: JSON.parse(JSON.stringify(args))});
    const code = (typeof fixture.twoDrives.refuse[op] === 'function' ? fixture.twoDrives.refuse[op](args) : fixture.twoDrives.refuse[op])
      ?? (op === 'drive-erase' && !args.drive.serial.toLowerCase().endsWith(args.lastFour.trim().toLowerCase()) ? 'last-four' : undefined);
    if (code !== undefined) return {error: 'text of the program', code: code || undefined};
    return {value: JSON.parse(JSON.stringify(answers[op](args))), delay: fixture.twoDrives.delay};
  };
})();
