/* The one set of words for the state of the copies. Home and the Backups page both use it. */
window.AnimaBackupWords = (() => {
  // Copies are made each night; after two days without one, the last copy is not recent.
  const RECENT = 48 * 60 * 60;
  const CLOCK_SLIP = 5 * 60;
  const states = {
    not_set_up: ['Nothing is backed up yet', 'warning', 'Not copied'],
    needs_person: ['The backup drive needs you', 'warning', 'Needs you'],
    failed: ['The last copy failed', 'down', 'Failed'],
    incomplete: ['The last copy is not complete', 'warning', 'Not complete'],
    late: ['The last good copy is too old', 'warning', 'Too old'],
    target_away: ['The backup drive is not plugged in', 'warning', 'Drive not plugged in'],
    test_failed: ['The last test restore failed', 'down', 'Test failed'],
    not_tested: ['The copies are not fully tested', 'warning', 'Not tested'],
    running: ['A copy is being made', 'quiet', 'Copying now'],
    waiting: ['The first copy has not started yet', 'warning', 'Not copied yet'],
    no_copy: ['There is no good copy yet', 'warning', 'Not copied yet'],
    unknown: ['The state of the copies is not known', 'warning', 'Not known'],
  };
  const reasons = {
    internal: 'The copy program stopped with an error.',
    bad_request: 'The copy program did not accept the request.',
    busy: 'Other work was using the copies.',
    target_away: 'The drive was not plugged in.',
    key_refused: 'The key of this server does not open the copies on the drive.',
    no_space: 'There was not enough space.',
    incomplete: 'Some files could not be copied.',
    check_failed: 'The copies did not pass the check.',
    needs_person: 'The expected copies are not on the drive.',
    cancelled: 'A person stopped it.',
    clock_behind: 'The clock of this server is behind.',
    clock_not_set: 'The clock of this server is not set.',
  };
  /** The first name that has text, as the session accepts it: at most 64 characters, none that hides or turns text. */
  function nameOf(...names) {
    const clean = name => [...String(name ?? '').replace(/[\p{Cc}\u200e\u200f\u202a-\u202e\u2066-\u2069]/gu, '').trim()].slice(0, 64).join('').trim();
    return names.map(clean).find(Boolean);
  }

  const known = (map, key) => Object.hasOwn(map, key);
  const now = () => Date.now() / 1000;

  /** A clock that was wrong can give a number that no calendar has. */
  const dated = seconds => Number.isFinite(seconds) && Number.isFinite(new Date(seconds * 1000).getTime());

  /** "today, 03:15", with the day as a person says it. */
  function when(seconds) {
    if (!dated(seconds)) return 'time not known';
    const date = new Date(seconds * 1000);
    const today = new Date();
    const days = Math.round((new Date(date).setHours(12, 0, 0, 0) - new Date(today).setHours(12, 0, 0, 0)) / 86_400_000);
    const near = {'-1': 'yesterday', 0: 'today', 1: 'tomorrow'}[days];
    const year = date.getFullYear() === today.getFullYear() || Math.abs(days) < 300 ? undefined : 'numeric';
    const day = near ?? date.toLocaleDateString([], {weekday: 'short', day: 'numeric', month: 'short', year});
    return `${day}, ${date.toLocaleTimeString([], {timeStyle: 'short'})}`;
  }

  const described = (code, title) => {
    const [words, tone, short] = states[code];
    return {code, title: title ?? words, tone, short};
  };

  /** The word "ok" is believed only with the time of a recent good copy. */
  function verdict({state, copiedAt}) {
    if (state !== 'ok') return described(known(states, state) ? state : 'unknown');
    if (!Number.isFinite(copiedAt)) return described('no_copy');
    const age = now() - copiedAt;
    if (age < -CLOCK_SLIP) return described('unknown');
    if (age > RECENT) return described('late');
    return {code: 'ok', title: `Backed up ${when(copiedAt)}`, tone: 'good', short: 'Copied'};
  }

  /** After a copy that did not work, the next one is another try and can come before the night. */
  function next(code, nextAt) {
    const name = ['failed', 'incomplete'].includes(code) ? 'try' : 'copy';
    if (!Number.isFinite(nextAt)) return 'No copy is planned.';
    return nextAt <= now() ? `The next ${name} is due now.` : `Next ${name}: ${when(nextAt)}.`;
  }

  /** The times beside a verdict. The good one has the time of the copy in its title already. */
  function times({code}, {copiedAt, nextAt}) {
    if (code === 'not_set_up') return '';
    const last = Number.isFinite(copiedAt) ? `Last good copy: ${when(copiedAt)}.` : 'No good copy of everything yet.';
    return [code === 'ok' ? '' : last, next(code, nextAt)].filter(Boolean).join(' ');
  }

  /** The count of Home, always said beside the state. A null count is not known. */
  function gaps(count) {
    if (count === 0) return 'No app or agent workspace is left out.';
    if (!Number.isSafeInteger(count) || count < 0) return 'How many things are not backed up yet is not known.';
    return count === 1 ? '1 thing is not backed up yet.' : `${count} things are not backed up yet.`;
  }

  const listed = names => names.length > 1 ? `${names.slice(0, -1).join(', ')} and ${names.at(-1)}` : names[0];
  /** The kinds that Home counts. The names say more here, so each kind has its own count, or only its word. */
  const kinds = {apps: ['app', 'apps'], machines: ['virtual machine', 'virtual machines'], workspaces: ['agent workspace', 'agent workspaces']};
  function missing(entries) {
    const present = entries.filter(({kind, names}) => known(kinds, kind) && names?.length !== 0);
    if (!present.length) return gaps(0);
    const parts = present.map(({kind, names}) => names ? `${names.length} ${kinds[kind][names.length === 1 ? 0 : 1]}` : `the ${kinds[kind][1]}`);
    const line = `${listed(parts)} ${present.length === 1 && present[0].names?.length === 1 ? 'is' : 'are'} not backed up yet.`;
    return line[0].toUpperCase() + line.slice(1);
  }

  /** The size of one file or copy, also when it is small. */
  function amount(bytes, large) {
    if (bytes === 1) return '1 byte';
    if (bytes >= 1024 ** 3) return large(bytes);
    const [unit, name] = bytes >= 1024 ** 2 ? [1024 ** 2, 'MiB'] : bytes >= 1024 ? [1024, 'KiB'] : [1, 'bytes'];
    return `${unit === 1 ? bytes : (bytes / unit).toFixed(1)} ${name}`;
  }

  const reason = code => code == null ? '' : known(reasons, code) ? reasons[code] : 'The reason is not known.';
  const title = code => states[code][0];

  return {dated, nameOf, verdict, times, next, gaps, missing, listed, amount, reason, title, when, now,
    // The words of the operations when the backup program is not installed.
    ABSENT: 'This version of Anima OS does not make backups.',
    UNSUPPORTED: ['Not set up', 'Anima OS cannot make copies of your data yet. Keep another copy of anything you need.']};
})();
