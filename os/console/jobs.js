/* The one list of long work: what runs first, then what waits or failed. Finished work is not here. */
window.AnimaJobs = (() => {
  const {html, linkRow, notice, section, trusted} = AnimaParts;
  const kinds = {
    drive_check: 'Checking a drive', drive_replace: 'Replacing a drive', drive_protect: 'Protecting your drives',
    app_install: 'Installing an app', app_update: 'Updating an app', app_remove: 'Removing an app',
    os_update: 'Updating Anima OS', backup: 'Backing up', backup_restore: 'Bringing files back', backup_test: 'Testing a backup', backup_cleanup: 'Tidying old copies', restore: 'Bringing a copy back', bring_over: 'Bringing files over',
  };
  const states = {
    running: 'Running', waiting: 'Waiting for you', queued: 'Waiting to start',
    failed: 'Failed', interrupted: 'Stopped before the end',
  };
  const order = Object.keys(states);

  function words(code) {
    const text = String(code ?? '').replace(/[-_]+/g, ' ').trim();
    return text && text[0].toUpperCase() + text.slice(1);
  }
  const title = kind => {
    const key = String(kind).replace(/-/g, '_');
    return Object.hasOwn(kinds, key) ? kinds[key] : words(kind) || 'Work';
  };

  function job(entry) {
    const failed = ['failed', 'interrupted'].includes(entry.state);
    const measured = entry.state === 'running' && Number.isFinite(entry.percent);
    const percent = measured ? Math.min(100, Math.max(0, Math.round(entry.percent))) : null;
    // The shared list has no state for work that a person paused: it is queued, with this step.
    const paused = entry.state === 'queued' && entry.step === 'paused';
    const detail = [entry.subject, paused ? '' : words(entry.step)].filter(Boolean).join(' · ');
    const bar = measured
      ? html`<progress max="100" value="${percent}" aria-label="${title(entry.kind)}"></progress>` : '';
    return html`<li class="job" id="job-${entry.id}" tabindex="-1" data-job-state="${entry.state}"><div class="job-line"><strong>${title(entry.kind)}</strong><span${
      trusted(failed ? ' class="tone-warning"' : '')}>${measured ? `${percent}%` : paused ? 'Paused' : states[entry.state]}</span></div>${
      detail ? html`<small>${detail}</small>` : ''}${bar}</li>`;
  }

  function render(part) {
    if (part?.state === 'unsupported' || part?.reason === 'not-asked' || !part) return '';
    if (part.state === 'unavailable') {
      return section({title: 'Work in progress', attributes: {'data-jobs': true},
        children: notice({tone: 'warning', title: 'Work in progress could not be read.'})});
    }
    const {active, attention, more, complete} = part.value;
    const listed = [...active, ...attention].filter(entry => Object.hasOwn(states, entry.state))
      .sort((a, b) => order.indexOf(a.state) - order.indexOf(b.state));
    if (!listed.length && !more && complete) return '';
    return section({title: 'Work in progress', attributes: {'data-jobs': true}, children: [
      listed.length ? html`<ul class="card jobs">${listed.map(job)}</ul>` : '',
      more ? html`<p class="hint">${more} more not shown.</p>` : '',
      complete ? '' : notice({title: 'Some work could not be read, so this list may be short.'}),
    ]});
  }

  const stopped = ['waiting', 'failed', 'interrupted'];
  /** The work that needs a person, as one row that goes to it. Kinds in told have a row of their own. */
  function need(part, told = []) {
    const jobs = (part?.value?.attention ?? []).filter(entry => !told.includes(entry.kind));
    if (!jobs.length) return '';
    const waits = jobs.some(entry => entry.state === 'waiting');
    const title = waits ? (jobs.length === 1 ? 'Some work waits for you' : `${jobs.length} pieces of work need you`)
      : jobs.length === 1 ? 'Some work did not finish' : `${jobs.length} pieces of work did not finish`;
    return linkRow({glyph: 'time', title, detail: 'Go to it in the work list', data: {action: 'job-show'}});
  }
  const show = page => page.querySelector(stopped.map(state => `.page-content [data-job-state=${state}]`).join())?.focus();

  return {render, need, show, words};
})();
