/* The last kept readings of drive health and of what fills the system drive. This page only reads. */
window.AnimaDrives = (() => {
  const {html, notice, section, trusted} = AnimaParts;
  const health = {
    good: ['Healthy', 'good'], watch: ['Keep an eye on it', 'warning'], replace: ['Replace it soon', 'down'],
    missing: ['Not connected', 'down'], unknown: ['Not known', 'quiet'],
  };
  const reasons = {
    'smart-failed': 'The drive says it is failing. Copy anything you need off it now.',
    'not-connected': 'Anima OS knows this drive but cannot find it. Check its cable and power.',
    'bad-sectors': 'Some spots on it are damaged. Keep another copy of what is on it.',
    'damaged-data': 'Damaged data was found on it. Keep another copy of what is on it.',
    'read-write-errors': 'It has failed to read or write before. Keep another copy of what is on it.',
    'past-threshold': 'One of its own measurements is, or was, past the limit of its maker.',
    'self-test-failed': 'Its last self-test failed. Keep another copy of what is on it.',
    'too-hot': 'It is too hot. Check the fans and the airflow.',
    worn: 'It has used most of the writing it was made for. Plan to replace it.',
    asleep: 'It is asleep, and it was not woken for this check.',
    'usb-adapter': 'Its USB adapter does not pass on health readings.',
    'virtual-drive': 'It is a virtual drive, so it has no health readings.',
    'not-supported': 'It does not report its own health.',
    'partial-report': 'It answered only part of the health check.',
    'timed-out': 'It did not answer in time.',
    unreadable: 'Its answer could not be read.',
    'errors-unreadable': 'Its error counters could not be read.',
    'unknown-time': 'The time of its last reading is not known.',
  };
  const roles = {
    system: 'Holds Anima OS and your apps', data: 'Data drive', unused: 'Not used by Anima OS', missing: 'Missing drive',
  };
  const kinds = {
    'app-data': 'App data', apps: 'App programs', workspaces: 'Agent workspaces', system: 'Anima OS', other: 'Everything else',
  };
  const gaps = {
    'limits-recounting': 'still being counted', 'limits-unreadable': 'the counters could not be read',
    'docker-unavailable': 'Docker did not answer',
  };
  const known = (list, key) => Object.hasOwn(list, key) ? list[key] : undefined;
  const time = at => {
    const date = new Date(at);
    return Number.isFinite(date.getTime()) ? html`<time datetime="${date.toISOString()}">${date.toLocaleString([], {dateStyle: 'medium', timeStyle: 'short'})}</time>` : 'an unknown time';
  };
  function ago(seconds) {
    const [count, unit] = seconds >= 172_800 ? [Math.floor(seconds / 86_400), 'day']
      : seconds >= 3600 ? [Math.floor(seconds / 3600), 'hour'] : [Math.floor(seconds / 60), 'minute'];
    return `${count} ${unit}${count === 1 ? '' : 's'} ago`;
  }

  /** The system says how old its reading is. After a failed read, the last answer is old too. */
  function ageOf(read) {
    const {state, seconds} = read.value.report.age ?? {};
    if (!['known', 'stale'].includes(state) || !Number.isFinite(seconds)) return {state: 'unknown'};
    return read.failed ? {state: 'stale', seconds: seconds + (Date.now() - read.observedAt) / 1000} : {state, seconds};
  }

  /** The state to show. `earlier` marks a drive that slept, so its good answer is older than the reading. */
  function condition(entry, report, age) {
    if (age.state === 'unknown') return {state: 'unknown', reason: 'unknown-time'};
    if (!known(health, entry.health)) return {state: 'unknown', reason: undefined};
    if (entry.health !== 'good') return {state: entry.health, reason: entry.reason};
    const late = new Date(report.readAt) - new Date(entry.healthAt ?? NaN);
    return late >= 0 ? {state: 'good', earlier: late > 0} : {state: 'unknown', reason: 'unknown-time'};
  }
  const why = ({state, reason}) => state === 'good' ? '' : known(reasons, reason) ?? 'No reason was given.';

  const troubles = [
    ['replace', 'problem', 'needs replacing', 'need replacing'], ['missing', 'problem', 'is not connected', 'are not connected'],
    ['watch', 'warning', 'needs watching', 'need watching'],
  ];

  function shape(field) {
    // The machine answers null until the first reading after an install.
    return value => {
      if (value !== null && (value?.schema !== 1 || !Array.isArray(value[field]))) throw Error('Unknown reading.');
      return {report: value};
    };
  }

  /** live: what is known now about the second copy, when the reading can be older. */
  function create({call, supports, size, changed, live = () => undefined}) {
    const drives = AnimaReading.create({call, op: 'drives', accept: shape('drives'), keepOnFailure: true, changed});
    const usage = AnimaReading.create({call, op: 'usage', accept: shape('kinds'), keepOnFailure: true, changed});

    async function refresh() {
      await Promise.all([['drives', drives], ['usage', usage]].map(([op, read]) => supports(op) ? read.refresh() : undefined));
    }

    const timeless = () => ageOf(drives).state === 'unknown';

    function facts(drive) {
      const errors = drive.errors ? drive.errors.read + drive.errors.write + drive.errors.corruption : 0;
      const test = drive.lastTest;
      return [
        Number.isFinite(drive.temperatureC) && !timeless() ? `${drive.temperatureC} °C` : 'Temperature not known',
        Number.isFinite(drive.wearPercent) ? `${drive.wearPercent}% worn` : '',
        errors ? `${errors} ${errors === 1 ? 'error' : 'errors'} seen` : '',
        test ? `Last self-test: ${AnimaJobs.words(test.result).toLowerCase()}` : '',
        drive.serial ? `Serial ${drive.serial}` : '',
      ].filter(Boolean).join(' · ');
    }

    function drive(entry) {
      const age = ageOf(drives);
      const found = condition(entry, drives.value.report, age);
      const {state} = found;
      const good = state === 'good' && found.earlier ? [html`Healthy when it last answered, ${time(entry.healthAt)}`, 'quiet']
        : state === 'good' && age.state === 'stale' ? [`Healthy ${ago(age.seconds)}`, 'quiet'] : undefined;
      const [label, tone] = good ?? health[state];
      const answered = entry.reason === 'asleep' && entry.healthAt ? html` It last answered ${time(entry.healthAt)}.` : '';
      return html`<li class="drive" data-drive-health="${state}"><strong>${entry.model || 'Unnamed drive'}</strong>
        <p class="drive-state"><span class="tone-${tone}">${label}</span>${state === 'good' ? '' : html` · ${why(found)}${answered}`}</p>
        <small>${[Number.isFinite(entry.bytes) ? size(entry.bytes) : '', known(roles, entry.role) ?? ''].filter(Boolean).join(' · ')}</small>${state === 'missing' ? '' : html`<small>${facts(entry)}</small>`}</li>`;
    }

    /** What to say when there is no list of drives; undefined when there is one. */
    function absent() {
      if (!supports('drives')) return 'This version of Anima OS does not check the health of drives.';
      if (drives.value === undefined) return drives.failed ? 'Drive health could not be read.' : 'Reading drive health…';
      return drives.value.report === null ? 'Drive health has not been read yet. The first check runs a few minutes after start.' : undefined;
    }

    function aged(read) {
      const age = ageOf(read);
      if (age.state === 'known') return html`<p class="hint">Read ${time(read.value.report.readAt)}</p>`;
      return notice({tone: 'warning', title: age.state === 'stale' ? `These readings are from ${ago(age.seconds)}. They may be out of date.`
        : 'The time of these readings is not known, so they may be out of date.'});
    }

    function list() {
      const missing = absent();
      return section({title: 'Drives in this computer', attributes: {'data-drive-list': true}, children: missing
        ? html`<div class="card"><p>${missing}</p></div>`
        : [html`<p data-drive-verdict>${verdict()}</p>`, html`<ul class="card">${drives.value.report.drives.map(drive)}</ul>`, aged(drives)]});
    }

    /** What a failed drive costs. Without a reading it never says that the data is safe. */
    function risk() {
      const cover = live() ?? (absent() ? undefined : drives.value.report.protection?.state);
      if (cover === 'protected') return ['good', 'One system drive may fail', 'Anima OS and app data are on two drives. Data drives are separate: if one fails, what is on it is lost.'];
      if (cover === 'degraded') return ['down', 'A drive is missing', 'Your data is on the drive that is left. If that one fails too, you lose it.'];
      if (cover === 'converting') return ['warning', 'You can still lose data', 'The second copy is not finished. Until then, a failed drive can lose what is on it.'];
      if (cover === 'readOnly') return ['down', 'The server cannot save anything', 'What you change now is lost.'];
      if (cover === 'refilling') return ['warning', 'You can still lose data', 'The repair is not finished. Until then, your data is on one drive only.'];
      if (cover === 'comparing') return ['quiet', 'Both drives are being compared', 'Anima OS and app data are on two drives. Data drives are separate: if one fails, what is on it is lost.'];
      if (cover === 'differ') return ['warning', 'The two drives are not equal', 'If a drive fails now, you can lose some files. Keep another copy of anything you need.'];
      if (cover === 'none') return ['warning', 'A failed drive loses what is on it', 'No drive holds a copy of another. Keep another copy of anything you need.'];
      return ['warning', 'Expect a failed drive to lose what is on it', 'Anima OS cannot confirm a second copy of your data. Keep another copy of anything you need.'];
    }

    function warning() {
      const [tone, title, detail] = risk();
      return html`<div class="line" data-drive-risk><span class="dot tone-${tone}" aria-hidden="true"></span><div><strong>${title}</strong><small>${detail}</small></div></div>`;
    }

    /** The one count of drive health; Home and Drives both speak from it. Undefined without a report.
     * told: the missing system drive already has a need of its own. */
    function check({told = false} = {}) {
      if (absent()) return undefined;
      const {report} = drives.value;
      const age = ageOf(drives);
      const found = report.drives.map(entry => ({entry, ...condition(entry, report, age)}));
      const total = found.length;
      const some = count => total === 1 ? 'The drive' : `${count} of ${total} drives`;
      const needs = troubles.flatMap(([state, severity, one, many]) => {
        const hit = found.filter(each => each.state === state && !(told && state === 'missing' && each.entry.ofSystem));
        if (!hit.length) return [];
        const detail = hit.length === 1 ? `${hit[0].entry.model || 'Unnamed drive'} · ${why(hit[0])}` : 'See what was found on each';
        return [{id: `drive-${state}`, severity, title: `${some(hit.length)} ${hit.length === 1 ? one : many}`, detail}];
      });
      return {
        total, needs, some, unknown: found.filter(each => each.state === 'unknown').length,
        earlier: found.filter(each => each.earlier).length, old: age.state === 'stale' ? ago(age.seconds) : '',
      };
    }

    function verdict() {
      const {total, needs, some, unknown, earlier, old} = check();
      if (!total) return 'No drives were found.';
      const lines = [...needs.map(need => need.title), ...(unknown ? [`${some(unknown)} could not be checked`] : []),
        ...(earlier ? [`${some(earlier)} ${earlier === 1 ? 'was healthy when it' : 'were healthy when they'} last answered`] : [])];
      if (lines.length) return `${lines.join('. ')}.${old ? ` This was ${old}.` : ''}`;
      const all = total === 1 ? 'The drive' : `All ${total} drives`;
      return old ? `${all} ${total === 1 ? 'was' : 'were'} healthy ${old}.` : `${all} ${total === 1 ? 'is' : 'are'} healthy.`;
    }

    function measured() {
      const report = usage.value?.report;
      return report && report.total > 0 ? report : undefined;
    }

    function bar(storage) {
      const report = measured();
      const total = report?.total ?? storage?.total;
      if (!(total > 0)) return '';
      const parts = report ? report.kinds.filter(share => share.bytes > 0).map(share => [share.kind, share.bytes]) : [['used', storage.used]];
      return html`<div class="space-bar" aria-hidden="true">${parts.map(([kind, bytes]) =>
        trusted(`<i data-kind="${known(kinds, kind) || kind === 'used' ? kind : 'other'}" style="flex-grow:${Math.max(0, bytes / total)}"></i>`))}${
        trusted(`<i style="flex-grow:${Math.max(0, 1 - parts.reduce((sum, [, bytes]) => sum + bytes, 0) / total)}"></i>`)}</div>`;
    }

    function shares() {
      const report = measured();
      if (!report) {
        const why = !supports('usage') ? 'This version of Anima OS does not measure what fills the space.'
          : usage.value ? 'What fills the space has not been measured yet.'
            : usage.failed ? 'What fills the space could not be read.' : 'Reading what fills the space…';
        return html`<p class="hint">${why}</p>`;
      }
      const missed = report.notMeasured ?? [];
      return html`<ul class="shares">${report.kinds.map(share => html`<li><i data-kind="${known(kinds, share.kind) ? share.kind : 'other'}" aria-hidden="true"></i><span>${known(kinds, share.kind) ?? AnimaJobs.words(share.kind)}</span><b>${share.estimated ? 'About ' : ''}${size(share.bytes)}</b></li>`)}</ul>${
        missed.length ? html`<p class="hint" data-not-measured>Not measured: ${missed.map(gap => `${known(kinds, gap.kind) ?? AnimaJobs.words(gap.kind)} (${known(gaps, gap.reason) ?? 'no reason was given'})`).join(', ')}. Their space is inside “Everything else”.</p>` : ''}${aged(usage)}`;
    }

    return {
      refresh, list, warning, check, bar, shares,
      verdict: () => absent() ? '' : html`<p data-drive-verdict>${verdict()}</p>`,
      clear() { drives.clear(); usage.clear(); },
      get report() { return drives.value?.report; },
      /** How old the reading is, when that is too old to speak of now. */
      get old() { const age = drives.value?.report ? ageOf(drives) : {}; return age.state === 'stale' ? ago(age.seconds) : age.state === 'unknown' ? 'at an unknown time' : ''; },
      get listed() { return !absent(); },
      get loading() { return drives.loading || usage.loading; },
    };
  }

  return {create};
})();
