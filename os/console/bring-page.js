/* The page "Bring over" as markup: where from, what, into which folder, and the copies. No password ever comes here. */
window.AnimaBringPage = (() => {
  const {action, choice, html, notice, row, section} = AnimaParts;
  const {join, last, several} = AnimaFolderWords;
  const {button, told, top} = AnimaFolderPage;
  const MOVING = ['checking', 'copying'];
  const OPEN = [...MOVING, 'ready', 'paused'];
  const NAMED = 5;
  const LISTED = 100;
  const WHOLE = 'Everything on this drive';
  const SAFE = 'Nothing is changed or erased on the old drive or server.';
  const titles = {
    checking: ['Checking what there is to copy', 'quiet'], ready: ['The check is done. Nothing is copied yet.', 'quiet'],
    copying: ['Copying', 'quiet'], paused: ['Paused', 'warning'], done: ['Done. The old copy is still there.', 'good'],
    failed: ['The copy did not finish', 'down'], cancelled: ['Cancelled', 'quiet'], interrupted: ['Stopped before the end', 'warning'],
  };
  /** The codes of `Left` in crates/anima-os-bring-over. */
  const reasons = {
    link: 'It is a link to another place.', special: 'It is not an ordinary file.', bad_path: 'Its name or its place cannot be used here.',
    name_taken: 'Something in the folder already has this name.', no_access: 'The old drive or server does not let this server read it.', other_drive: 'It is on another drive.',
  };
  const known = (map, key) => Object.hasOwn(map, key) ? map[key] : undefined;
  const reason = code => known(reasons, String(code).replace(/-/g, '_')) ?? (code ? AnimaJobs.words(code) : 'The reason is not known.');
  const count = value => Number.isFinite(value) ? value.toLocaleString() : 'Not known';

  /** The actions of each state. The server refuses one that came too late. */
  function controls(job, can) {
    const named = {
      approve: ['Start copying', 'primary'], pause: ['Pause'], resume: ['Go on', 'primary'],
      cancel: ['Cancel', 'danger'], dismiss: ['Remove from this list'],
    };
    const offered = {
      checking: ['cancel'], ready: job.check?.fits === false ? ['cancel'] : ['approve', 'cancel'], copying: ['pause', 'cancel'], paused: ['resume', 'cancel'],
      interrupted: ['resume', 'cancel'], failed: ['dismiss'], done: ['dismiss'], cancelled: ['dismiss'],
    }[job.state] ?? [];
    return offered.filter(name => can(`bring-${name}`)).map(name => button(named[name][0], `bring-${name}`, job.id, named[name][1]));
  }

  function percent({check, done}) {
    if (!Number.isFinite(done?.bytes) || !(check?.bytes > 0)) return null;
    return Math.min(100, Math.floor(done.bytes / check.bytes * 100));
  }

  function figures(job, sized) {
    const {check, done, state} = job;
    if (!check) return '';
    const moved = done && ['copying', 'paused', 'interrupted'].includes(state);
    const facts = moved ? [['Files copied', `${count(done.files)} of ${count(check.files)}`], ['Size copied', `${sized(done.bytes)} of ${sized(check.bytes)}`]]
      : [['Files', count(check.files)], ['Size', sized(check.bytes)]];
    if (state === 'ready') facts.push(['Free space', sized(check.freeBytes)]);
    return html`<dl class="figures">${facts.map(([label, value]) => html`<div><dt>${label}</dt><dd>${value}</dd></div>`)}</dl>`;
  }

  function room({state, check}) {
    if (state !== 'ready' || !check) return '';
    if (check.fits === false) return notice({tone: 'warning', title: 'This does not fit.', line: 'Raise the limit of the folder or make space on the drive. Then cancel this and choose again.'});
    return check.fits === true ? '' : notice({tone: 'warning', title: 'It is not known whether this fits.', line: 'If the space ends, the copy stops.'});
  }

  function left({check}) {
    const total = check?.leftCount ?? check?.left?.length ?? 0;
    if (!total) return check ? html`<p class="hint">Nothing was left out by the check.</p>` : '';
    const shown = check.left ?? [];
    return html`<details data-left-out><summary>${several(total, 'thing stays behind', 'things stay behind')}</summary><ul class="left-out">${shown.map(({path, code}) =>
      html`<li><strong>${path}</strong><small>${reason(code)}</small></li>`)}</ul>${total > shown.length ? html`<p class="hint">${count(total - shown.length)} more are not listed.</p>` : ''}</details>`;
  }

  /** The parts that the person left out. The server names the first hundred only, so a full list can be a part of more. */
  function without(skipped) {
    if (!skipped?.length) return '';
    const rest = skipped.length - NAMED;
    return html`<small data-bring-skipped>Without ${skipped.slice(0, NAMED).join(', ')}${rest > 0 ? ` and ${skipped.length < LISTED ? '' : 'at least '}${count(rest)} more` : ''}</small>`;
  }

  /** `brief` is for the list of folders, where the copy is one thing of several. */
  function job(entry, {can, folderName, sized, brief}) {
    const whole = !brief || entry.state === 'ready';
    const [title, tone] = known(titles, entry.state) ?? [AnimaJobs.words(entry.state) || 'Not known', 'warning'];
    const done = entry.state === 'copying' || entry.state === 'paused' ? percent(entry) : null;
    const into = folderName(entry.folder);
    const from = entry.from?.name || (entry.from?.kind === 'server' ? 'an old server' : 'a drive');
    return html`<article class="card bring-job" data-bring-job="${entry.id}" data-bring-state="${entry.state}"><div class="job-line"><h3><span class="dot tone-${tone}" aria-hidden="true"></span>${title}</h3>${
      done === null ? '' : html`<strong class="job-percent">${done}%</strong>`}</div>${done === null ? '' : html`<progress max="100" value="${done}" aria-label="${title}"></progress>`}
      <p class="folder-path">From <strong>${from}</strong> into ${into === undefined ? 'a folder that is not there any more' : html`<strong>${into}</strong>`}${entry.items?.length ? html`<small>${entry.items.map(path => path || WHOLE).join(', ')}</small>` : ''}${without(entry.skipped)}</p>${
      entry.error ? notice({tone: 'warning', title: entry.error.message || 'The reason is not known.'}) : ''}${whole ? figures(entry, sized) : ''}${room(entry)}${
      MOVING.includes(entry.state) ? html`<p class="hint">This goes on when you leave this page.</p>` : ''}<div class="actions">${controls(entry, can)}${
      entry.state === 'done' && into !== undefined ? button('Open the folder', 'folder-open', entry.folder, 'primary') : ''}</div>${whole ? left(entry) : ''}</article>`;
  }

  const rank = entry => [...OPEN, 'interrupted', 'failed', 'done', 'cancelled'].indexOf(entry.state);
  /** The work that a person has to know about comes first. A failed read says so. */
  function jobs(view, title = 'Copies') {
    const {status} = view;
    const problem = status.failed ? notice({tone: 'warning', live: true, title: status.value ? 'The last check of the copies failed, so this can be old.' : 'The copies could not be read.', line: status.problem}) : '';
    const list = [...status.value?.jobs ?? []].sort((a, b) => rank(a) - rank(b) || (b.createdAt ?? 0) - (a.createdAt ?? 0));
    const lost = status.value?.unreadable > 0 ? notice({tone: 'warning', title: status.value.unreadable === 1 ? 'One copy could not be read.' : `${count(status.value.unreadable)} copies could not be read.`,
      line: 'How far it is, or how it ended, is not known. Its files on the old drive or server are not changed.'}) : '';
    if (!list.length && !problem && !lost) return '';
    return section({title, attributes: {'data-bring-jobs': true}, children: [problem, lost, ...list.map(entry => job(entry, view))]});
  }

  function driveRow(drive, sized) {
    const name = drive.name || drive.model || 'A drive with no name';
    const about = [drive.model !== name && drive.model, Number.isFinite(drive.bytes) ? sized(drive.bytes) : 'Size not known', drive.filesystem].filter(Boolean).join(' · ');
    return row({title: name, attributes: {'data-source': drive.id}, details: [about, drive.usable ? '' : drive.reason || 'It cannot be used.'],
      actions: drive.usable ? button('Choose', 'bring-drive', drive.id, 'default', {}, `Choose ${name}`) : undefined});
  }

  function sources(view) {
    const {drives, sized} = view;
    const again = html`<div class="card-action">${action({label: 'Look again', action: 'bring-look', glyph: 'renew', busy: drives.loading})}</div>`;
    const list = !drives.value ? drives.failed ? notice({tone: 'warning', live: true, title: 'The drives could not be read.', line: drives.problem}) : html`<p role="status">Looking for drives…</p>`
      : html`${drives.failed ? notice({tone: 'warning', live: true, title: 'The last look failed, so this list can be old.', line: drives.problem}) : ''}${
        drives.value.drives.length ? drives.value.drives.map(drive => driveRow(drive, sized)) : html`<p>No drive was found. Plug one in, then look again.</p>`}`;
    return html`<div class="home-grid backup-grid"><div class="home-main">${section({title: 'From a drive', children: html`<div class="card" data-bring-drives>${list}${again}</div>`})}</div>
      <div class="home-side">${section({title: 'From an old server', children: html`<div class="card"><p>The old server must be on, in your home network, and share its files.</p>${button('Type its address', 'bring-address', undefined, 'primary')}</div>`})}</div></div>`;
  }

  function choiceRow(entry, pick) {
    const path = join(pick.path, entry.name);
    const {state, partly, left: behind} = AnimaBringChoice.stateOf(pick.items, path);
    const note = state === 'held' ? 'A folder above it stays behind' : behind ? 'Stays behind' : state === 'on' ? (partly ? 'Comes over, without some parts' : 'Comes over') : partly ? 'Some parts of it come over' : '';
    return html`<li class="file-row"><label class="tick"><input type="checkbox" data-bring-tick data-key="${path}"${state === 'on' ? html` checked` : ''}${state === 'held' ? html` disabled` : ''}><span><strong>${entry.name}</strong>${
      note ? html`<small>${note}</small>` : ''}</span></label>${behind || state === 'held' ? '' : button('Open', 'bring-directory', path, 'default', {}, `Open ${entry.name}`)}</li>`;
  }

  function list(pick) {
    if (pick.problem) return notice({tone: 'warning', live: true, title: 'This place could not be read.', line: pick.problem,
      children: html`<div class="actions">${button('Try again', 'bring-directory', pick.path)}${pick.source.kind === 'server' ? button('Sign in', 'bring-sign-in', pick.path) : ''}</div>`});
    if (!pick.entries) return html`<p role="status">Reading the folders…</p>`;
    const top = pick.path === '' && pick.source.kind === 'drive';
    const all = AnimaBringChoice.stateOf(pick.items, pick.path);
    const whole = top ? html`<li class="file-row"><label class="tick"><input type="checkbox" data-bring-tick data-key=""${all.state === 'on' ? html` checked` : ''}><span><strong>${WHOLE}</strong><small>${
      all.state === 'on' && all.partly ? 'Comes over, without some parts' : 'Also the files that are in no folder'}</small></span></label></li>` : '';
    const loose = pick.path && all.state === 'off' ? html`<p class="hint">Files that are here and in no folder stay behind. To bring them, tick “${last(pick.path)}” itself.</p>` : '';
    const more = pick.next ? html`<div class="actions list-more">${button('Show more', 'bring-more')}</div>` : '';
    const empty = pick.entries.length ? '' : html`<p class="empty-state">${pick.path ? 'There is no other folder in here.' : 'There is no folder in here.'}</p>`;
    return html`<ul class="file-list">${whole}${pick.entries.map(entry => choiceRow(entry, pick))}</ul>${empty}${more}${loose}`;
  }

  function place(pick) {
    const parts = pick.path ? pick.path.split('/') : [];
    return html`<div class="crumbs" role="group" aria-label="Open folder" data-files-place tabindex="-1">${[pick.title, ...parts].map((label, index) => html`${
      index ? html`<span aria-hidden="true">/</span>` : ''}${index === parts.length ? html`<strong aria-current="location">${label}</strong>`
      : button(label, 'bring-directory', parts.slice(0, index).join('/'), 'quiet')}`)}</div>`;
  }

  function picking(view) {
    const {pick, folders, can} = view;
    const missing = AnimaBringChoice.refusal(pick.items) || (pick.folder ? '' : 'Choose the folder that receives them.');
    const summary = pick.items.map(entry => html`<li><strong>${entry.path || WHOLE}</strong>${entry.skip.map(part => html`<small>Without ${part}</small>`)}</li>`);
    return html`<div class="home-grid backup-grid"><div class="home-main">${section({title: 'What comes over?', children: html`<div class="card" data-bring-pick>${place(pick)}${list(pick)}</div>`})}</div>
      <div class="home-side">${section({title: 'Into which folder?', children: html`<div class="card" data-bring-into>${
      choice({label: 'Folder on this server', id: 'bring-folder', options: [['', 'Choose a folder'], ...folders.map(folder => [folder.id, folder.name])], selected: pick.folder ?? '', data: {bringFolder: true}})}${
      can('folder-create') ? action({label: 'New folder', action: 'folder-create', glyph: 'add'}) : ''}</div>`})}${
      section({title: 'Next: a check', children: html`<div class="card">${summary.length ? html`<ul class="left-out" data-bring-summary>${summary}</ul>` : ''}<p>The check counts the files and looks for space. It copies nothing.</p>${
      missing ? html`<p class="hint" id="bring-missing">${missing}</p>` : ''}${action({label: 'Check now', action: 'bring-check', glyph: null, tone: 'primary', disabled: !!missing})}</div>`})}</div></div>`;
  }

  function render(view) {
    const {pick, status} = view;
    const busy = (status.value?.jobs ?? []).some(entry => OPEN.includes(entry.state));
    const actions = pick ? button('Choose another source', 'bring-again') : action({label: 'Refresh', action: 'folders-refresh', glyph: 'renew', busy: view.loading});
    const next = pick ? picking(view) : busy && !view.another ? html`<div class="actions list-more">${button('Bring over something else', 'bring-another')}</div>` : sources(view);
    return html`${top({title: 'Bring over', back: true, detail: SAFE, actions})}${told(view.told)}${pick ? '' : jobs(view)}${next}`;
  }

  return {render, jobs, MOVING};
})();
