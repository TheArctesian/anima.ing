/* The Backups page as markup. It gets the readings and holds no state. No recovery key ever comes here. */
window.AnimaBackupPage = (() => {
  const {action, html, linkRow, notice, pageHeader, pageLink, row, section} = AnimaParts;
  const words = AnimaBackupWords;
  const {when} = words;
  const SHOWN = 8;
  const DAY = 24 * 60 * 60;
  const WEEK = 7 * DAY;
  const gapTitles = {apps: 'Apps', machines: 'Virtual machines', workspaces: 'Agent workspaces', folders: 'Shared folders'};

  const keyReady = place => ['checked', 'ask_again'].includes(place.recoveryKey.state);
  /** A place that takes a new copy now. */
  const usable = place => place.state === 'ready' && place.access === 'read_write' && keyReady(place);
  /** The key of an earlier server is held until a restart only. */
  const lostKey = place => place.access === 'read_only' && place.state === 'needs_person';
  const CLOCK = ['clock_behind', 'clock_not_set'];
  const clockHolds = place => place.cleanup.state === 'held' && CLOCK.includes(place.cleanup.reason);
  /** A failed test or the clock holds the cleanup too, and then there is nothing for a person to agree to. */
  const changedALot = place => place.cleanup.state === 'held' && place.cleanup.reason !== 'test_failed' && !clockHolds(place);
  const KEPT = 'Old copies are not cleaned up until the clock of this server is set.';
  const own = status => status.places.filter(place => place.access === 'read_write');
  /** The copies that run now. Between two things of one job, only the list of work has it. */
  const copying = ({status, jobs}) => [...new Set([...status.things.map(entry => entry.job).filter(Boolean),
    ...(jobs?.jobs ?? []).filter(job => job.kind === 'backup' && ['queued', 'running'].includes(job.state)).map(job => job.id)])];
  const button = (label, name, data, tone) => action({label, action: name, glyph: null, data, tone});
  const dot = tone => html`<span class="dot tone-${tone}" aria-hidden="true"></span>`;

  /** As the home read counts it: a thing has its newest copy at any place, and the list its oldest thing. */
  function copiedAt(status) {
    const newest = new Map();
    for (const {thing, copiedAt: at} of status.things) newest.set(thing, Math.max(newest.get(thing) ?? 0, at ?? 0));
    return Math.min(...newest.values(), Infinity) || null;
  }

  const summary = status => ({state: status.state, copiedAt: copiedAt(status), nextAt: status.schedule.nextAt});

  /** A test that failed is worse than one that is missing. The status has one word for both, the home read has two. */
  function judged(status) {
    const verdict = words.verdict(summary(status));
    return ['ok', 'not_tested'].includes(verdict.code) && own(status).some(place => place.test.state === 'failed') ? words.verdict({state: 'test_failed'}) : verdict;
  }

  /** Why a good state is not shown as good. */
  function doubts(status, plan) {
    const missed = (plan?.things ?? []).flatMap(thing => thing.leftOut.filter(part => !part.intended).map(part => `${part.name} of ${thing.name}`));
    return [
      status.things.some(entry => !['ok', 'running'].includes(entry.state)) ? 'Not everything has a recent good copy.' : '',
      missed.length ? `Left out by accident: ${missed.join(', ')}.` : '',
      own(status).some(place => changedALot(place)) ? 'A lot changed at once. Look at it below.' : '',
    ].filter(Boolean);
  }

  /** The one next step for a state: what to do, and the button that does it when there is one. */
  function step(code, view) {
    const {status} = view;
    const places = own(status);
    const place = places[0];
    const ready = places.find(usable);
    const away = places.filter(entry => entry.state === 'away');
    const again = button('Check again', 'backups-refresh');
    const run = ready ? button('Back up now', 'backup-run', {}, 'primary') : again;
    const causes = [...new Set(status.things.map(entry => entry.reason).filter(Boolean))];
    const without = cause => words.listed([...new Set(status.things.filter(entry => entry.reason === cause).map(entry => entry.name))]);
    const locked = status.places.find(lostKey);
    if (code === 'not_set_up' && !place && locked) return [`${locked.name} needs its recovery key again. This server forgets the key of an earlier server at each restart.`,
      button('Type the key again', 'backup-key-again', {place: locked.id}, 'primary')];
    if (code === 'not_set_up') return place ? keyStep(place) : [
      'A backup needs a USB drive. Nothing on the drive is erased. You also get a recovery key to write down.',
      button('Choose a drive', 'backup-choose', {}, 'primary')];
    if (copying(view).length || code === 'running') return ['A copy is being made now. It goes on when you leave this page.', button('Cancel', 'backup-cancel')];
    if (causes.some(cause => CLOCK.includes(cause))) return [`The clock of this server is ${causes.includes('clock_behind') ? 'behind' : 'not set'}, so nothing is copied. Connect the server to the internet. It must reach a time server once, and the next copy then starts by itself. A date that you set by hand is not enough.`,
      action({label: 'Open Network', glyph: null, data: {page: 'Network'}})];
    if (causes.includes('no_space')) return [`There was not enough space for ${without('no_space')}. Use a drive with more space, or make space on this one.${places.some(clockHolds) ? ` ${KEPT}` : ''}`,
      button('Choose another drive', 'backup-choose', {}, 'primary')];
    if (code === 'target_away' || away.length && (!ready || causes.includes('target_away'))) {
      return [`Plug in ${away.map(entry => entry.name).join(' or ') || 'the drive'}. The next copy then starts by itself.`, again];
    }
    if (code === 'needs_person' || causes.some(cause => ['key_refused', 'needs_person'].includes(cause))) {
      return ['The expected copies are not on the drive, or the key of this server does not open them. Check that it is the right drive.', again];
    }
    if (code === 'incomplete') return [`${causes.includes('incomplete') ? `The last copy of ${without('incomplete')}` : 'The last copy'} missed some files. Earlier complete copies are still there.`, run];
    if (code === 'test_failed') {
      const failed = places.filter(entry => entry.test.state === 'failed');
      const place = failed.find(usable);
      return [`The last test restore from ${words.listed(failed.map(entry => entry.name))} did not bring the files back as they were. No old copy is deleted until a test passes.`,
        place ? button('Test again', 'backup-test', {place: place.id}, 'primary') : again];
    }
    if (code === 'not_tested') return [[...ready ? tested(ready, status).missed : [], 'A test brings files back and compares them.'].join(' '),
      ready ? button('Test now', 'backup-test', {place: ready.id}, 'primary') : again];
    if (code === 'unknown') return ['Do not rely on the copies until the state is known.', again];
    return code === 'ok' ? ['', ''] : [causes.map(cause => `${without(cause)}: ${words.reason(cause)}`).join(' '), run];
  }

  function keyStep(place) {
    const data = {place: place.id};
    const kept = place.lastCopyAt ? ' The copies that are on it stay.' : '';
    return place.recoveryKey.state === 'not_checked'
      ? [`Setting up ${place.name} is not finished. No copies are made until you type the recovery key back.${kept}`, button('Type the recovery key', 'backup-key-type', data, 'primary')]
      : [`Setting up ${place.name} is not finished. No copies are made until you have a recovery key.${kept}`, button('Make the recovery key', 'backup-key-new', data, 'primary')];
  }

  function stateCard(view, verdict, step) {
    const {status, plan, failed} = view;
    const unsure = doubts(status, plan);
    const tone = verdict.tone === 'good' && (failed || unsure.length) ? 'warning' : verdict.tone;
    const [line, control] = step;
    const more = verdict.code === 'ok' ? unsure : [];
    return html`<div class="card backup-state" data-backup-state="${verdict.code}" data-tone="${tone}">
      <div><strong>${dot(tone)}${verdict.title}</strong><p>${words.times(verdict, summary(status))} ${words.missing(uncovered(view))}</p>${
      [line, ...more].filter(Boolean).map(text => html`<p>${text}</p>`)}</div>${control}</div>`;
  }

  /** Anima OS has no virtual machines yet, so that kind is listed only when the program names one. */
  const uncovered = ({plan, status}) => (plan ?? status).notCovered.filter(({kind, names}) => kind !== 'machines' || names?.length);

  function notCovered(view) {
    const rows = uncovered(view).map(({kind, why, names}) => {
      const removed = why === 'in_removed';
      const listed = names === null ? 'How many there are is not known' : names.length === 0 ? 'None on this computer'
        : names.slice(0, SHOWN).join(', ') + (names.length > SHOWN ? ` and ${names.length - SHOWN} more` : '');
      return row({title: Object.hasOwn(gapTitles, kind) ? gapTitles[kind] : AnimaJobs.words(kind),
        details: [listed, removed ? 'Folders in Removed stay there. Nothing deletes them by itself.' : ''], value: removed ? 'In Removed' : undefined});
    });
    return section({title: 'Not backed up', attributes: {'data-not-covered': true}, children: html`<div class="card">${rows}<p class="hint">Keep another copy of anything important in these.</p></div>`});
  }

  function covered({status, plan}) {
    const several = own(status).length > 1;
    const place = id => status.places.find(entry => entry.id === id);
    const rows = status.things.map(entry => {
      const verdict = words.verdict(entry);
      const planned = plan?.things.find(thing => thing.thing === entry.thing);
      return row({title: entry.name, value: html`${dot(verdict.tone)}${verdict.short}`, attributes: {'data-thing-state': verdict.code}, details: [
        several && place(entry.place) ? `On ${place(entry.place).name}` : '',
        !entry.place || entry.state === 'not_set_up' ? '' : entry.copiedAt ? `Last good copy: ${when(entry.copiedAt)}` : 'No good copy yet',
        entry.reason ? `Last try: ${words.reason(entry.reason)}` : '',
        ...(planned?.leftOut ?? []).map(part => `Not in the copy: ${part.name}. ${part.why}`),
      ]});
    });
    return section({title: own(status).some(keyReady) ? 'What is copied' : 'What a backup would save',
      children: html`<div class="card">${rows.length ? rows : html`<p>There is no shared folder yet.</p>`}</div>`});
  }

  function places({status}, size) {
    const state = place => place.state === 'needs_key' ? 'No copies until its key is typed back'
      : place.state === 'away' ? 'Not plugged in' : place.state === 'ready' ? 'Plugged in' : lostKey(place) ? 'Needs its recovery key again' : 'Needs you';
    const drive = ({drive: {model, freeBytes, sizeBytes}}) => [model, Number.isFinite(freeBytes) && Number.isFinite(sizeBytes) ? `${size(freeBytes)} free of ${size(sizeBytes)}` : ''].filter(Boolean).join(' · ');
    const rows = status.places.map(place => {
      const data = {place: place.id};
      const earlier = place.access !== 'read_write';
      return html`<div class="backup-place"><strong>${place.name}</strong><small>${state(place)}</small><small>${drive(place)}</small>${
        earlier ? html`<small>Copies of an earlier server. This server can only read them.</small>` : ''}<div class="actions">${
        lostKey(place) ? button('Type the key again', 'backup-key-again', data) : earlier ? button('Go on with these copies', 'backup-take-over', data) : ''}${
        !keyReady(place) ? button('Make a new key', 'backup-key-new', data) : ''}${button('Forget', 'backup-forget', data)}</div></div>`;
    });
    const exposed = status.places.some(place => place.serverCanErase);
    return section({title: 'Where copies go', children: html`<div class="card">${rows}${
      linkRow({glyph: 'add', title: 'Add a drive', data: {action: 'backup-choose'}})}${exposed ? html`<p class="hint" data-erase-warning>Someone who takes over this server can erase a drive that stays plugged in. Keep a second drive somewhere else.</p>` : ''}</div>`});
  }

  /**
   * What came back for each thing that this place copies, as lines. Large things can only be sampled, which is no fault.
   * A thing that the last test did not reach has the day of an earlier one. A missing or unknown result counts as no test.
   */
  function tested(place, {things}) {
    const {at: ran, things: results = []} = place.test;
    const [sampled, earlier, never, old] = [[], new Map(), [], new Map()];
    const add = (map, at, name) => map.set(when(at), [...map.get(when(at)) ?? [], name]);
    for (const {name, thing} of things.filter(entry => entry.place === place.id)) {
      const {result, at} = results.find(entry => entry.thing === thing) ?? {};
      if (!['whole', 'sample'].includes(result)) at ? add(old, at, name) : never.push(name);
      else if (at < ran - DAY) add(earlier, at, name);
      else if (result === 'sample') sampled.push(name);
    }
    return {
      proved: [sampled.length ? `${words.listed(sampled)}: a sample was tested.` : '', ...[...earlier].map(([day, names]) => `${words.listed(names)}: last tested ${day}.`)],
      missed: [never.length ? `Never tested: ${words.listed(never)}.` : '', ...[...old].map(([day, names]) => `Not tested since ${day}: ${words.listed(names)}.`)].filter(Boolean),
    };
  }

  function test(place, status) {
    const {state, at, nextAt} = place.test;
    const passed = ['files_checked', 'partly_checked'].includes(state) && at;
    const {proved, missed} = passed || state === 'failed' ? tested(place, status) : {proved: [], missed: []};
    const title = passed ? `Test restore passed${missed.length ? ' in part' : ''} ${when(at)}`
      : state === 'failed' ? `Test restore failed${at ? ` ${when(at)}` : ''}` : state === 'no_space' ? 'Not tested: too little free space on this computer'
        : state === 'waiting' ? 'Not tested yet' : 'Not known';
    const lines = [state === 'failed' ? 'No old copy is deleted until a test passes.' : '', ...proved, ...missed].filter(Boolean);
    return html`<div class="backup-place" data-test="${state}"><strong>${title}</strong>${lines.map(line => html`<small>${line}</small>`)}<small>${place.name}${nextAt ? ` · Next test ${when(nextAt)}` : ''}</small>${
      usable(place) ? html`<div class="actions">${button(state === 'failed' ? 'Test again' : 'Test now', 'backup-test', {place: place.id})}</div>` : ''}</div>`;
  }

  function key(place) {
    const {state, checkedAt, pending} = place.recoveryKey;
    const title = pending ? 'The new key is not typed back yet' : state === 'ask_again' ? 'Check that you still have it' : keyReady(place) && checkedAt ? `Typed back ${when(checkedAt)}` : 'Not typed back yet';
    return html`<div class="backup-place"><strong>${title}</strong><small>${place.name}</small>${pending ? html`<small>Until then the old key still opens the copies, and copies go on.</small>` : ''}${usable(place) ? html`<div class="actions">${
      pending || state === 'ask_again' ? button('Type the recovery key', 'backup-key-type', {place: place.id}) : ''}${
      button('I lost the key: make a new one', 'backup-key-lost', {place: place.id})}</div>` : ''}</div>`;
  }

  function held({status}) {
    const rows = own(status).filter(place => changedALot(place)).map(place => row({title: `A lot changed on ${place.name} at once`,
      details: 'No old copy is deleted until you agree. Look in the newest copy first.',
      actions: button('Decide', 'backup-cleanup', {place: place.id})}));
    if (own(status).some(clockHolds)) rows.push(row({title: KEPT, details: 'Connect the server to the internet. It must reach a time server once, and the cleanup then goes on by itself.'}));
    return rows.length ? section({title: 'Old copies are kept', attributes: {'data-held': true}, children: html`<div class="card">${rows}</div>`}) : '';
  }

  const ours = job => /^backup/.test(job.kind);
  function percent({progress}) {
    if (!progress) return null;
    if (progress.unit === 'percent') return progress.done;
    return progress.total ? progress.done / progress.total * 100 : null;
  }

  /** A copy of everything counts things, so its step says how many are done. */
  const stage = ({progress, step}) => progress?.unit === 'things' && progress.total ? `${progress.done} of ${progress.total} done` : step;

  /** The shared list of long work, with only the work of this page. */
  function progress({jobs, status}) {
    if (!jobs) return status.state === 'running' ? notice({title: 'How far the copy is could not be read.'}) : '';
    const listed = jobs.jobs.filter(job => ours(job) && job.active).map(job => ({...job, percent: percent(job), step: stage(job)}));
    const active = listed.filter(job => !['failed', 'interrupted'].includes(job.state));
    const attention = listed.filter(job => job.kind === 'backup-restore' && ['failed', 'interrupted'].includes(job.state));
    return AnimaJobs.render({state: 'known', value: {active, attention, more: 0, complete: jobs.complete}});
  }

  /** Where the restored files went, as the program recorded it for the job. */
  function broughtBack({jobs, status}) {
    const done = recent(jobs);
    if (!done.length) return '';
    const rows = done.map(job => {
      const made = (status.restored ?? []).find(entry => entry.job === job.id);
      const where = made?.folder ? [`The files are in the new shared folder “${made.name}”.`, 'No app or person can open it until you allow it.']
        : made?.path ? [html`The files are in <span class="backup-path">${made.path}</span> on this server. Only an administrator can open them, in a terminal.`]
          : ['Where these files are is not known.'];
      return row({title: job.subject, attributes: {'data-brought-back': made?.thing ?? ''}, details: [...where, 'Nothing that you use now was changed.'], value: when(job.updatedAt)});
    });
    return section({title: 'Brought back', children: html`<div class="card">${rows}</div>`});
  }
  const recent = jobs => (jobs?.jobs ?? []).filter(job => job.kind === 'backup-restore' && job.state === 'succeeded' && job.clearedAt == null && words.now() - job.updatedAt < WEEK);

  const replacement = () => linkRow({glyph: 'bare-metal-server', title: 'This is a replacement server',
    detail: 'Open the copies of an earlier server', data: {action: 'backup-adopt'}});

  function side(view, size) {
    const {status} = view;
    const mine = own(status);
    if (!status.places.length) return section({title: 'After a loss', children: html`<div class="card">${replacement()}</div>`});
    return html`${places(view, size)}${section({title: 'When', children: html`<div class="card"><strong>Every night at ${status.schedule.at}</strong><small>${
      words.next(status.state, status.schedule.nextAt)}</small></div>`})}${
      mine.some(keyReady) ? section({title: 'Does it work?', children: html`<div class="card">${mine.filter(keyReady).map(place => test(place, status))}</div>`}) : ''}${
      section({title: 'After a loss', children: html`<div class="card">${replacement()}</div>`})}`;
  }

  function recovery({status}) {
    const mine = own(status);
    return mine.length ? section({title: 'Recovery key', attributes: {'data-recovery': true}, children: html`<div class="card">${mine.map(key)}<p class="hint">If this server and the key are both lost, nobody can open the copies. Anima cannot either.</p></div>`}) : '';
  }

  function trouble({failed, readAt}) {
    return html`${failed ? notice({tone: 'warning', live: true,
      title: `The last check failed. What you see is from ${readAt.toLocaleTimeString([], {timeStyle: 'short'})}.`}) : ''}`;
  }

  function render(view, size) {
    const {status, failed, loading} = view;
    const refresh = action({label: 'Refresh', action: 'backups-refresh', glyph: 'renew', busy: loading});
    if (!status) return html`${pageHeader({title: 'Backups'})}${failed
      ? notice({tone: 'warning', live: true, title: 'The backups could not be checked.', line: `${view.problem} Do not rely on them until they can be checked.`}) : html`<p role="status">Reading the backups…</p>`}${refresh}`;
    const verdict = judged(status);
    const next = step(verdict.code, view);
    const runs = !copying(view).length && verdict.code !== 'running' && own(status).some(usable) && !status.things.some(entry => CLOCK.includes(entry.reason)) && !String(next[1]).includes('data-action="backup-run"');
    return html`<div class="page-top"><div>${pageHeader({title: 'Backups'})}</div><div class="actions backup-actions">${
      runs ? action({label: 'Back up now', action: 'backup-run', glyph: 'download', tone: next[1] ? 'default' : 'primary'}) : ''}${
      status.places.some(keyReady) ? action({label: 'Restore', action: 'backup-restore', glyph: 'arrow-left'}) : ''}${refresh}</div></div>${trouble(view)}${
      stateCard(view, verdict, next)}<div class="home-grid backup-grid"><div class="home-main">${held(view)}${progress(view)}${broughtBack(view)}${
      covered(view)}${notCovered(view)}${recovery(view)}</div><div class="home-side">${side(view, size)}</div></div>`;
  }

  const unsupported = () => {
    const [title, line] = words.UNSUPPORTED;
    return html`${pageHeader({title: 'Backups'})}<div class="card" data-backup-state="unsupported"><strong>${title}</strong><p>${line}</p></div>`;
  };

  /** The card on Home. It says the same as this page, from the summary in the home read. */
  function homeCard(part) {
    const value = part?.value;
    const open = pageLink('Backups', 'Open Backups', '');
    const lines = (title, detail, tone) => html`<div class="card" data-home-backups="${tone ?? 'none'}"><strong>${tone ? dot(tone) : ''}${title}</strong>${[detail].flat().map(line => html`<p>${line}</p>`)}${open}</div>`;
    if (part?.state === 'unsupported') return lines(...words.UNSUPPORTED);
    if (!value) return lines(!part || part.reason === 'not-asked' ? 'Reading…' : 'The backups could not be checked', []);
    const verdict = words.verdict(value);
    const old = part.state === 'stale';
    return lines(verdict.title, [words.times(verdict, value), words.gaps(value.notCovered), old ? `Last read ${when(part.at)}.` : ''].filter(Boolean),
      old && verdict.tone === 'good' ? 'warning' : verdict.tone);
  }

  return {render, unsupported, homeCard, usable, copying};
})();
