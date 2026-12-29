/*
 * The steps of a backup drive: choose it, make its recovery key, open the copies of an earlier server.
 * The key goes from the answer straight into the open dialog and is never kept in a variable of this
 * module. dialog.js empties [data-secret] at the start of a close, and a new dialog replaces it.
 */
window.AnimaBackupSetup = {
  create({call, dialog, unlocked, size, refreshed, placeOf}) {
    const {action, html, notice, row} = AnimaParts;
    const {amount, nameOf, when} = AnimaBackupWords;
    const KEY_REFUSED = 'This key does not open the copies.';
    const NOT_NEWEST = 'This is not the new key. If it is the old one, it still opens the copies. Type the newest key.';
    const LOST = 'If this server and this key are both lost, nobody can open the copies. Anima cannot either.';
    const problems = {
      in_use: 'This server uses it for itself. It cannot hold the backups.',
      already_added: 'It is a backup drive already.',
      not_formatted: 'This server cannot write to it. Format it on another computer first.',
    };
    let drives = [];
    let chosen = null;

    const cancel = action({label: 'Cancel', action: 'close'});
    const go = (label, name, data = {}, tone = 'default') => action({label, action: name, glyph: null, data, tone});
    const wait = (title, line) => dialog.modal(title, html`<p role="status">${line}</p>`, '');
    const ask = async request => dialog.guard(request, {active: unlocked});
    const titleOf = drive => drive.model || drive.label || 'A drive with no name';

    /** Reads a typed secret and empties the field in the same step. */
    function take(form) {
      const field = form.elements.password;
      const typed = field.value.trim();
      field.value = '';
      return typed;
    }

    const keyField = label => html`<label>${label}<input name="password" type="password" data-secret autocomplete="off" autocapitalize="characters" spellcheck="false" required></label>
      <label class="reveal-password"><input type="checkbox" data-reveal-password> Show what I type</label>`;

    /** The known place of a drive whose copies this server can only read. */
    const earlier = (drive, places) => places.find(place => place.access === 'read_only' && place.drive.fileSystem === drive.fileSystem);

    function driveRow(drive, index, adopting) {
      const free = Number.isFinite(drive.freeBytes) ? `${size(drive.freeBytes)} free` : 'Free space not known';
      const known = adopting && drive.known;
      const refused = known ? 'This server can only read its copies.' : drive.problem ? Object.hasOwn(problems, drive.problem) ? problems[drive.problem] : 'It cannot be used.'
        : adopting && !drive.holdsCopies ? 'No copies of a server are on it.' : !adopting && drive.holdsCopies ? 'It holds copies of a server. They stay if you use the drive.' : '';
      const open = !drive.problem && drive.holdsCopies;
      const pick = (label, name, spoken) => action({label, action: name, glyph: null, data: {index}, ariaLabel: `${spoken} ${titleOf(drive)}`});
      const opening = open ? pick('Open these copies', 'backup-open', 'Open the copies on') : '';
      return row({title: titleOf(drive), attributes: {'data-drive': index}, details: [
        [drive.model && drive.label, size(drive.sizeBytes), free].filter(Boolean).join(' · '), refused],
      actions: known ? pick('Type the key again', 'backup-open', 'Type the key again for') : drive.problem ? undefined
        : adopting ? open ? opening : undefined : open ? html`${pick('Use this drive', 'backup-use', 'Use')}${opening}` : pick('Choose', 'backup-use', 'Choose')});
    }

    async function choose(adopting) {
      const title = adopting ? 'Choose the drive with the copies' : 'Choose a drive';
      wait(title, 'Looking for drives…');
      const found = await ask(call('backup-places'));
      if (found === dialog.superseded) return;
      drives = found.candidates.map(drive => ({...drive, known: earlier(drive, found.places)}));
      const again = go('Check again', adopting ? 'backup-adopt' : 'backup-choose');
      dialog.modal(title, html`<p>${adopting ? 'Plug in the backup drive of the earlier server. Looking at it changes nothing on it.'
        : 'Nothing on the drive is erased. The copies go into a new folder on it.'}</p>${drives.length
        ? html`<div class="backup-list">${drives.map((drive, index) => driveRow(drive, index, adopting))}</div>` : notice({title: 'No drive was found. Plug one in, then check again.'})}`, html`${cancel}${again}`);
    }

    function use(index) {
      chosen = drives[index];
      dialog.modal('Use this drive', html`<p>${titleOf(chosen)} · ${size(chosen.sizeBytes)}</p><p>Nothing on the drive is erased.</p>${chosen.holdsCopies
        ? html`<p data-holds-copies>This server goes on with copies that it made itself. Copies of another server stay, and new ones go beside them and need space of their own. To go on with the copies of another server, open them with their recovery key instead.</p>` : ''}
        <form id="backup-place-form"><label>Name of the drive<input name="name" value="${nameOf(chosen.label, chosen.model, 'Backup drive')}" maxlength="64" autocomplete="off" required></label>
        ${action({label: 'Use this drive', tone: 'primary', glyph: 'checkmark', submit: true})}</form>`, html`${go('Back', 'backup-choose')}${cancel}`);
    }

    async function add(form) {
      const request = call('backup-place-add', {fileSystem: chosen.fileSystem, name: nameOf(form.elements.name.value, chosen.model, 'Backup drive')});
      wait('Use this drive', 'Preparing the drive…');
      const added = await ask(request);
      refreshed();
      if (added === dialog.superseded) return;
      if (!hasKey(added.place)) return newKey(added.place.id);
      dialog.modal('The drive is back', html`<p>This server goes on with the copies that it made on ${added.place.name}. The recovery key stays the same.</p>`,
        html`${action({label: 'Done', action: 'close'})}${go('Back up now', 'backup-run', {}, 'primary')}`);
    }

    const hasKey = place => ['checked', 'ask_again'].includes(place?.recoveryKey.state);

    async function newKey(place) {
      wait('Recovery key', 'Making the key. This can take a minute…');
      const made = await ask(call('backup-key-create', {place}));
      refreshed();
      if (made !== dialog.superseded) show(made.recoveryKey, place);
    }

    /** The old key works until the new one is typed back. */
    const lost = place => dialog.modal('Make a new recovery key?', html`<p>You write down a new key and type it back. Until then the old key still works, and copies go on.</p>
      <p>After that the old key no longer opens the copies, so the new one is the one to keep. If you find the old paper, throw it away. The copies on the drive stay.</p>`,
    html`${cancel}${go('Make a new key', 'backup-key-new', {place}, 'primary')}`);

    function show(key, place) {
      const panel = dialog.modal('Write down the recovery key', html`<p>You see it only this once. Write it on paper and check each group.</p>
        <ol class="recovery-key" data-secret tabindex="0" aria-label="Recovery key"></ol>
        <p>${LOST}</p><p>Keep the paper away from this server. In the next step you type the key back. ${
          hasKey(placeOf(place)) ? 'Until then the old key still works, and copies go on.' : 'No copies are made before that.'} If you stop now, you can make a new key later.</p>`,
      html`${action({label: 'Stop for now', action: 'close'})}${go('I wrote it down', 'backup-key-type', {place}, 'primary')}`);
      const list = panel.querySelector('.recovery-key');
      for (const group of key.split('-')) {
        const item = document.createElement('li');
        item.textContent = group;
        list.append(item);
      }
      list.focus();
    }

    function typeKey(place) {
      dialog.modal('Type the recovery key', html`<p>Type the whole key from your paper. This proves that you can open the copies.</p>
        <form id="backup-key-form" data-place="${place}">${keyField('Recovery key')}${action({label: 'Check the key', tone: 'primary', glyph: 'checkmark', submit: true})}</form>
        <p>${LOST}</p>`, action({label: 'Stop for now', action: 'close'}));
    }

    async function checkKey(form) {
      form.parentElement.querySelector('.message')?.remove();
      let checked;
      try {
        checked = await ask(call('backup-key-check', {place: form.dataset.place, recoveryKey: take(form)}));
      } catch (error) {
        form.elements.password.focus();
        // The console gets one line for a wrong key and for the earlier one, which still works.
        throw error.message === KEY_REFUSED && placeOf(form.dataset.place)?.recoveryKey.pending ? Error(NOT_NEWEST) : error;
      }
      refreshed();
      if (checked === dialog.superseded) return;
      dialog.modal('The key works', html`<p>${checked.nextAt ? `Copies are on. The next one starts ${when(checked.nextAt)}.` : 'Copies are on.'}</p><p>${LOST}</p>`,
        html`${action({label: 'Done', action: 'close'})}${go('Back up now', 'backup-run', {}, 'primary')}`);
    }

    /** Opens the copies on a drive for reading. A place that is known already keeps its name. */
    function openCopies(drive) {
      chosen = drive;
      dialog.modal(chosen.known ? 'Type the key again' : 'Open the copies', html`<p>${[titleOf(chosen), Number.isFinite(chosen.sizeBytes) ? size(chosen.sizeBytes) : ''].filter(Boolean).join(' · ')}</p><p>Type the recovery key of these copies. ${
        chosen.known ? 'This server forgets it at each restart. ' : ''}You do not need the password of the earlier server. Nothing on the drive is changed.</p>
        <form id="backup-adopt-form">${keyField('Recovery key')}${action({label: 'Show what is there', tone: 'primary', glyph: 'checkmark', submit: true})}</form>`, html`${go('Back', 'backup-adopt')}${cancel}`);
    }

    async function adopt(form) {
      form.parentElement.querySelector('.message')?.remove();
      let found;
      try {
        found = await ask(call('backup-adopt', {fileSystem: chosen.fileSystem, name: nameOf(chosen.known?.name, chosen.label, chosen.model, 'Earlier copies'), recoveryKey: take(form)}));
      } catch (error) {
        form.elements.password.focus();
        throw error;
      }
      refreshed();
      if (found === dialog.superseded) return;
      const about = thing => [`${thing.copies} ${thing.copies === 1 ? 'copy' : 'copies'}, newest ${when(thing.at)}`, Number.isFinite(thing.bytes) ? amount(thing.bytes, size) : 'Size not known'].join(' · ');
      dialog.modal('What the copies hold', html`<p>${found.server ? `These are the copies of ${found.server.name}.` : 'The name of the earlier server is not known.'} This server can only read them. Nothing was brought back yet.</p>${
        found.things.map(thing => row({title: thing.name ?? 'A folder with no known name', details: about(thing), value: thing.complete ? undefined : 'Not complete'}))}`,
      html`${action({label: 'Done', action: 'close'})}${go('Bring files back', 'backup-restore', {}, 'primary')}`);
    }

    function takeOver(place) {
      dialog.modal('Is the old server off?', html`<p>After this, the server you use now adds its own copies to the drive and deletes old ones. If the old server still runs, both change the same copies and can damage them. If this server made the copies itself, there is no old server.</p>
        <form id="backup-take-over-form" data-place="${place}"><label class="reveal-password"><input type="checkbox" name="off" required> The old server is off and stays off</label>
        ${action({label: 'Take over the copies', tone: 'danger', glyph: null, submit: true})}</form>`, cancel);
    }

    async function tookOver(form) {
      if (!form.elements.off.checked) return;
      const request = call('backup-take-over', {place: form.dataset.place, confirmed: true});
      wait('Taking over the copies', 'Please wait…');
      const done = await ask(request);
      refreshed();
      if (done !== dialog.superseded) dialog.close();
    }

    /** A question with one consequence, then the request that the person agreed to. */
    const questions = {
      'backup-forget': {op: 'backup-place-forget', title: 'Forget this drive?', label: 'Forget the drive',
        line: place => placeOf(place)?.access === 'read_only' ? 'The copies stay on the drive. This server can no longer read them. To open them later, you need the recovery key.'
          : 'The copies stay on the drive. This server stops making copies there, but it can still open them if you add the drive again. Another server needs the recovery key.'},
      'backup-cleanup': {op: 'backup-cleanup-agree', title: 'Delete old copies again?', label: 'Delete old copies',
        line: () => 'Many files changed or went away at once. If you did not do that, keep the old copies and look for the cause. Old copies that are deleted cannot come back.'},
    };
    const question = (name, place) => dialog.modal(questions[name].title, html`<p>${questions[name].line(place)}</p>`,
      html`${cancel}${go(questions[name].label, 'backup-agree', {place, target: name}, 'danger')}`);

    async function agreed({place, target}) {
      const request = call(questions[target].op, {place, confirmed: true});
      wait(questions[target].title, 'Please wait…');
      const done = await ask(request);
      refreshed();
      if (done !== dialog.superseded) dialog.close();
    }

    return {
      clicks: {
        'backup-choose': () => choose(false), 'backup-adopt': () => choose(true),
        'backup-use': data => use(Number(data.index)), 'backup-open': data => openCopies(drives[Number(data.index)]),
        'backup-key-again': data => { const known = placeOf(data.place); return known && openCopies({...known.drive, known}); },
        'backup-key-lost': data => lost(data.place),
        'backup-key-new': data => newKey(data.place), 'backup-key-type': data => typeKey(data.place),
        'backup-take-over': data => takeOver(data.place), 'backup-agree': agreed,
        'backup-forget': data => question('backup-forget', data.place), 'backup-cleanup': data => question('backup-cleanup', data.place),
      },
      forms: {'backup-place-form': add, 'backup-key-form': checkKey, 'backup-adopt-form': adopt, 'backup-take-over-form': tookOver},
      clear() { drives = []; chosen = null; },
    };
  },
};
