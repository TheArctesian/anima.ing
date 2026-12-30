/* The page "Bring over" as markup: where from, what, into which folder, and the copies. No password ever comes here. */
window.AnimaBringPage = (() => {
  const {action, choice, html, notice, row, section} = AnimaParts;
  const {join, last, several, visible} = AnimaFolderWords;
  const {button, told, top} = AnimaFolderPage;
  const MOVING = ['checking', 'copying'];
  const OPEN = [...MOVING, 'ready', 'paused'];
  const ENDED = ['done', 'failed', 'cancelled'];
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
    system: 'It belongs to the system of the old drive, such as its bin.', unreadable: 'The old drive could not read this file.', changing: 'This file kept changing while it was read.',
    not_found: 'It is not there any more.',
  };
  const known = (map, key) => Object.hasOwn(map, key) ? map[key] : undefined;
  const warned = {not_closed_well: 'This drive was not switched off properly. Its newest files can be missing.'};
  /** The session sends its own words for a code that this page does not know. */
  const said = (map, code, words) => known(map, String(code).replace(/-/g, '_')) ?? known(words ?? {}, code) ?? (code ? AnimaJobs.words(code) : 'The reason is not known.');
  const count = value => Number.isFinite(value) ? value.toLocaleString() : 'Not known';

  /** The program accepted a cancel and stops soon. An older one gives null. */
  const cancelling = job => job.cancelling === true && !ENDED.includes(job.state);
  /** The cancel was accepted, but the work stopped before it was done. A second one goes on with it. */
  const cancelStopped = job => cancelling(job) && job.state === 'interrupted';
  /** What changes without a person, so it is read often. */
  const moves = job => MOVING.includes(job.state) || cancelling(job);
  /** Each chosen folder went away. A copy with no files can still have empty folders, so the number alone does not say it. */
  function nothing({state, check, error, items, placed}) {
    if (state !== 'ready' || check?.files !== 0 || placed?.length) return false;
    const gone = (check.left ?? []).filter(({code}) => code === 'not_found').map(({path}) => path);
    return error?.code === 'not_found' || !!items?.length && items.every(path => gone.includes(path));
  }

  /** The actions of each state. The server refuses one that came too late. */
  function controls(job, can) {
    if (cancelling(job) && !cancelStopped(job)) return '';
    const named = {
      approve: [job.changed ? 'Copy the rest' : 'Start copying', 'primary'], pause: ['Pause'], resume: ['Go on', 'primary'],
      cancel: ['Cancel', 'danger'], dismiss: ['Remove from this list'],
    };
    const offered = {
      checking: ['cancel'], ready: nothing(job) ? ['cancel'] : ['approve', 'cancel'], copying: ['pause', 'cancel'], paused: ['resume', 'cancel'],
      interrupted: ['resume', 'cancel'], failed: ['dismiss'], done: ['dismiss'], cancelled: ['dismiss'],
    }[job.state] ?? [];
    if (cancelStopped(job)) offered.splice(0, offered.length, 'cancel');
    return offered.filter(name => can(`bring-${name}`)).map(name => button(named[name][0], `bring-${name}`, job.id, named[name][1]));
  }

  function percent({check, done}) {
    if (!Number.isFinite(done?.bytes) || !(check?.bytes > 0)) return null;
    return Math.min(100, Math.floor(done.bytes / check.bytes * 100));
  }

  function figures(job, sized) {
    const {check, changed, done, state} = job;
    if (state === 'done') return table([['Files copied', count(done?.files)], ['Size copied', sized(done?.bytes)]]);
    if (!check) return '';
    const moved = done && ['copying', 'paused', 'interrupted'].includes(state);
    const facts = moved ? [['Files copied', `${count(done.files)} of ${count(check.files)}`], ['Size copied', `${sized(done.bytes)} of ${sized(check.bytes)}`]]
      : changed && state === 'ready' ? [] : [['Files', count(check.files)], ['Size', sized(check.bytes)]];
    if (state === 'ready') facts.push(['Free space', sized(check.freeBytes)]);
    return table(facts);
  }
  const table = facts => html`<dl class="figures">${facts.map(([label, value]) => html`<div><dt>${label}</dt><dd>${value}</dd></div>`)}</dl>`;

  /** A person can erase the old copy after reading this line, so it first says what is not in the new one. */
  function ended({check, done}) {
    const behind = check?.leftCount ?? check?.left?.length ?? 0;
    const missing = Number.isFinite(done?.files) && check?.files > done.files ? check.files - done.files : 0;
    const files = missing && several(missing, 'file', 'files');
    const stayed = behind ? `${several(behind, 'thing', 'things')} stayed behind.` : missing ? `${files} of the check ${missing === 1 ? 'was' : 'were'} not copied.` : '';
    return stayed ? [`Done. ${stayed} The old copy is still there.`, 'warning'] : titles.done;
  }

  /** The person agreed to another check than the one that is true now. The new check counts only what is not in the folder yet. */
  function agreed({state, check, changed, from, placed, done}, sized) {
    if (state !== 'ready' || !changed || !check) return '';
    const there = placed?.length ? done ?? {} : {files: 0, bytes: 0};
    const facts = [['Files', changed.files, check.files + there.files, count], ['Size', changed.bytes, check.bytes + there.bytes, sized], ['Stay behind', changed.leftCount, check.leftCount, count]];
    const taken = (check.left ?? []).some(({code}) => code === 'name_taken');
    const same = facts.every(([, before, now]) => before === now);
    const drive = from?.kind === 'drive';
    // A file with a reason in the list is not missing. Only what stays behind now and did not before can explain the difference.
    const reasoned = (check.left ?? []).filter(({code}) => ['unreadable', 'changing'].includes(code)).length;
    const explained = Math.min(reasoned, Math.max(0, check.leftCount - changed.leftCount));
    const missing = changed.files - check.files - there.files;
    const fewer = !(missing > explained) ? '' : taken
      ? notice({tone: 'warning', title: `Fewer files come now. A name in the folder was taken meanwhile, or the old ${drive ? 'drive' : 'server'} shows fewer files.`, line: drive ? 'Check that it is the right drive and that it works.' : 'Check that all its drives are on.'})
      : notice({tone: 'warning', title: drive ? 'The old drive now shows fewer files. Check that it is the right drive and that it works.' : 'The old server now shows fewer files. Check that all its drives are on.', line: 'Files that it does not show are not copied.'});
    return html`${notice({tone: 'warning', title: taken || placed?.length ? 'What can come over now is not what you agreed to.' : 'What is on the old drive or server is not what you agreed to.',
      line: same ? 'The numbers are the same, but the files are not.' : missing > 0 && !fewer ? 'Some files could not be read or kept changing, so they stay behind.' : 'Look at the numbers before you go on.'})}${fewer}<table class="changed" data-bring-changed><thead><tr><td></td><th scope="col">Before</th><th scope="col">Now</th></tr></thead><tbody>${
      facts.map(([label, before, now, words]) => html`<tr><th scope="row">${label}</th><td>${words(before)}</td><td>${words(now)}</td></tr>`)}</tbody></table>`;
  }

  /** What has its name in the folder already, while the rest does not. */
  function parts({state, items, placed, cut}) {
    if (!placed?.length || state === 'done') return '';
    const rest = cut || items.includes('') ? [] : items.filter(path => !placed.includes(path));
    const others = rest.length ? rest.map(visible).join(', ') : items.includes('') ? 'The rest of the drive' : 'The rest';
    return html`<dl class="placed" data-bring-placed><div><dt>In the folder already</dt><dd>${placed.map(visible).join(', ')}</dd></div><div><dt>${
      ['failed', 'cancelled'].includes(state) ? 'Not there' : 'Not there yet'}</dt><dd>${others}</dd></div></dl>`;
  }

  const warnings = ({check}) => (check?.warnings ?? []).map(({code, path}) => notice({tone: 'warning', title: code === 'part_not_found'
    ? `“${visible(path)}” was to stay behind, but nothing there has this name now. If it has another name, it comes over.` : said(warned, code, check.words)}));

  /** The server measures the space again when the person starts or goes on, so nothing copied is lost. */
  function room({state, check, changed}) {
    if (!['ready', 'interrupted'].includes(state) || !check) return '';
    const next = state === 'interrupted' ? 'Go on' : changed ? 'Copy the rest' : 'Start copying';
    if (check.fits === false) return notice({tone: 'warning', title: 'This does not fit.', line: `Raise the limit of the folder or make space on the drive. Then choose ${next}.`});
    if (state === 'interrupted') return '';
    return check.fits === true ? '' : notice({tone: 'warning', title: 'It is not known whether this fits.', line: 'If the space ends, the copy stops.'});
  }

  function left({check, state, changed}) {
    const total = check?.leftCount ?? check?.left?.length ?? 0;
    if (!total) return check && state !== 'done' ? html`<p class="hint">Nothing was left out by the check.</p>` : '';
    const shown = check.left ?? [];
    return html`<details data-left-out${changed ? html` open` : ''}><summary>${several(total, 'thing stays behind', 'things stay behind')}</summary><ul class="left-out">${shown.map(({path, code}) =>
      html`<li><strong>${visible(path) || WHOLE}</strong><small>${said(reasons, code, check.words)}</small></li>`)}</ul>${total > shown.length ? html`<p class="hint">${count(total - shown.length)} more are not listed.</p>` : ''}</details>`;
  }

  /** The parts that the person left out. The server names the first hundred at most, so its list can be a part of more. */
  function without({skipped, cut}) {
    if (!skipped?.length) return '';
    const rest = skipped.length - NAMED;
    return html`<small data-bring-skipped>Without ${skipped.slice(0, NAMED).map(visible).join(', ')}${rest > 0 ? ` and ${skipped.length < LISTED && !cut ? '' : 'at least '}${count(rest)} more` : ''}</small>`;
  }

  function headline(entry) {
    if (cancelStopped(entry)) return ['The cancel is not finished', 'warning'];
    if (cancelling(entry)) return ['Cancelling', 'quiet'];
    if (entry.state === 'done') return ended(entry);
    if (nothing(entry)) return ['Nothing is left to bring over.', 'warning'];
    if (entry.state === 'ready' && entry.changed) return ['This is not what you agreed to. The copy waits for you.', 'warning'];
    return known(titles, entry.state) ?? [AnimaJobs.words(entry.state) || 'Not known', 'warning'];
  }

  /** What the person should know about this state, between the first line and the actions. */
  function facts(entry, whole, sized) {
    if (cancelStopped(entry)) return html`${entry.error ? notice({tone: 'warning', title: entry.error.message || 'The reason is not known.'}) : ''}<p class="hint">Choose Cancel again to go on with it. The old copy is not changed.</p>`;
    if (cancelling(entry)) return html`<p class="hint">This can take a moment. The old copy is not changed.</p>`;
    if (nothing(entry)) return notice({tone: 'warning', title: 'What you chose is not there any more.', line: 'Check that the old drive or server is on and complete. Then cancel this and choose again.'});
    return html`${entry.error ? notice({tone: 'warning', title: entry.error.message || 'The reason is not known.'}) : ''}${warnings(entry)}${agreed(entry, sized)}${whole ? figures(entry, sized) : ''}${room(entry)}${
      MOVING.includes(entry.state) ? html`<p class="hint">This goes on when you leave this page.</p>` : ''}`;
  }

  /** `brief` is for the list of folders, where the copy is one thing of several. */
  function job(entry, {can, folderName, listRead, sized, brief}) {
    const whole = !brief || ['ready', 'done'].includes(entry.state);
    const [title, tone] = headline(entry);
    const done = ['copying', 'paused'].includes(entry.state) && !cancelling(entry) ? percent(entry) : null;
    const into = folderName(entry.folder);
    const from = visible(entry.from?.name) || (entry.from?.kind === 'server' ? 'an old server' : 'a drive');
    return html`<article class="card bring-job" data-bring-job="${entry.id}" data-bring-state="${entry.state}"><div class="job-line"><h3><span class="dot tone-${tone}" aria-hidden="true"></span>${title}</h3>${
      done === null ? '' : html`<strong class="job-percent">${done}%</strong>`}</div>${done === null ? '' : html`<progress max="100" value="${done}" aria-label="${title}"></progress>`}
      <p class="folder-path">From <strong>${from}</strong> into ${into !== undefined ? html`<strong>${visible(into)}</strong>` : listRead ? 'a folder that is not there any more' : 'a folder whose name could not be read'}${entry.items?.length ? html`<small>${entry.items.map(path => visible(path) || WHOLE).join(', ')}</small>` : ''}${without(entry)}</p>${
      parts(entry)}${facts(entry, whole, sized)}<div class="actions">${controls(entry, can)}${
      entry.state === 'done' && into !== undefined ? button('Open the folder', 'folder-open', entry.folder, 'primary') : ''}</div>${whole && !cancelling(entry) ? left(entry) : ''}</article>`;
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
    const name = visible(drive.name || drive.model) || 'A drive with no name';
    const about = [visible(drive.model) !== name && visible(drive.model), Number.isFinite(drive.bytes) ? sized(drive.bytes) : 'Size not known', drive.filesystem].filter(Boolean).join(' · ');
    return row({title: name, attributes: {'data-source': drive.id ?? ''}, details: [about, drive.usable ? '' : drive.reason || 'It cannot be used.'],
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
    return html`<li class="file-row"><label class="tick"><input type="checkbox" data-bring-tick data-key="${path}"${state === 'on' ? html` checked` : ''}${state === 'held' ? html` disabled` : ''}><span><strong>${visible(entry.name)}</strong>${
      note ? html`<small>${note}</small>` : ''}</span></label>${behind || state === 'held' ? '' : button('Open', 'bring-directory', path, 'default', {}, `Open ${visible(entry.name)}`)}</li>`;
  }

  function list(pick) {
    if (pick.problem) return notice({tone: 'warning', live: true, title: 'This place could not be read.', line: pick.problem,
      children: html`<div class="actions">${button('Try again', 'bring-directory', pick.path)}${pick.source.kind === 'server' ? button('Sign in', 'bring-sign-in', pick.path) : ''}</div>`});
    if (!pick.entries) return html`<p role="status">Reading the folders…</p>`;
    const top = pick.path === '' && pick.source.kind === 'drive';
    const all = AnimaBringChoice.stateOf(pick.items, pick.path);
    const whole = top ? html`<li class="file-row"><label class="tick"><input type="checkbox" data-bring-tick data-key=""${all.state === 'on' ? html` checked` : ''}><span><strong>${WHOLE}</strong><small>${
      all.state === 'on' && all.partly ? 'Comes over, without some parts' : 'Also the files that are in no folder'}</small></span></label></li>` : '';
    const loose = pick.path && all.state === 'off' ? html`<p class="hint">Files that are here and in no folder stay behind. To bring them, tick “${visible(last(pick.path))}” itself.</p>` : '';
    const more = pick.next ? html`<div class="actions list-more">${button('Show more', 'bring-more')}</div>` : '';
    const missed = pick.unreadable > 0 ? notice({tone: 'warning', title: pick.unreadable === 1 ? 'One folder here cannot be shown, because its name cannot be used.' : `${several(pick.unreadable, 'folder', 'folders')} here cannot be shown, because their names cannot be used.`, line: pick.unreadable === 1 ? 'It stays behind.' : 'They stay behind.'}) : '';
    const empty = pick.entries.length || missed ? '' : html`<p class="empty-state">${pick.path ? 'There is no other folder in here.' : 'There is no folder in here.'}</p>`;
    return html`${missed}<ul class="file-list">${whole}${pick.entries.map(entry => choiceRow(entry, pick))}</ul>${empty}${more}${loose}`;
  }

  function place(pick) {
    const parts = pick.path ? pick.path.split('/') : [];
    return html`<div class="crumbs" role="group" aria-label="Open folder" data-files-place tabindex="-1">${[pick.title, ...parts].map(visible).map((label, index) => html`${
      index ? html`<span aria-hidden="true">/</span>` : ''}${index === parts.length ? html`<strong aria-current="location">${label}</strong>`
      : button(label, 'bring-directory', parts.slice(0, index).join('/'), 'quiet')}`)}</div>`;
  }

  function picking(view) {
    const {pick, folders, can, listRead} = view;
    const missing = AnimaBringChoice.refusal(pick.items) || (pick.folder ? '' : 'Choose the folder that receives them.');
    const summary = pick.items.map(entry => html`<li><strong>${visible(entry.path) || WHOLE}</strong>${entry.skip.slice(0, NAMED).map(part => html`<small>Without ${visible(part)}</small>`)}${
      entry.skip.length > NAMED ? html`<small>And ${count(entry.skip.length - NAMED)} more</small>` : ''}</li>`);
    return html`<div class="home-grid backup-grid"><div class="home-main">${section({title: 'What comes over?', children: html`<div class="card" data-bring-pick>${place(pick)}${list(pick)}</div>`})}</div>
      <div class="home-side">${section({title: 'Into which folder?', children: html`<div class="card" data-bring-into>${
      listRead ? '' : notice({tone: 'warning', title: 'The folders could not be read.'})}${
      choice({label: 'Folder on this server', id: 'bring-folder', options: [['', 'Choose a folder'], ...folders.map(folder => [folder.id, visible(folder.name)])], selected: pick.folder ?? '', data: {bringFolder: true}})}${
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

  return {render, jobs, moves};
})();
