/* The files of one folder: the directory that is open, and what a person can do with one entry of it. */
window.AnimaFolderFiles = {
  create({call, supports, dialog, forms, sized, changed, done}) {
    const {action, html, icon, notice} = AnimaParts;
    const {above, at: timeOf, join, last, several, visible} = AnimaFolderWords;
    /** Only the sentence of a refusal reaches the page, so this is the one of the session (folders.rs), letter for letter. */
    const CHANGED = 'This changed since you looked. Look at it again before you remove it.';
    let shown = null;
    let picked = null;
    let target = null;
    let turn = 0;

    const button = (label, name, key, tone, ariaLabel) => action({label, action: name, glyph: null, data: {key}, tone, ariaLabel});
    const listed = value => {
      if (!Array.isArray(value?.entries)) throw Error('The files could not be read.');
      return value;
    };
    const part = (folder, path, after) => call('folder-files', {folder, path, ...after == null ? {} : {after}}).then(listed);

    /** Reads a directory from its start, and at least as many entries as the person had on the page. */
    async function read(folder, path, least = 0) {
      const mine = ++turn;
      const same = shown?.folder === folder && shown.path === path && shown.entries;
      shown = same ? {...shown, loading: true} : {folder, path, loading: true};
      if (!same) changed();
      const entries = [];
      let answer = {next: null};
      try {
        do {
          answer = await part(folder, path, answer.next);
          if (mine !== turn) return;
          entries.push(...answer.entries);
        } while (answer.next != null && entries.length < least);
        shown = {folder, path, entries, next: answer.next, unreadable: answer.unreadable, hidden: answer.hidden};
      } catch (error) {
        if (mine !== turn) return;
        shown = {...shown, loading: false, problem: error.message};
      }
      changed();
    }
    const again = () => read(shown.folder, shown.path, shown.entries?.length);

    async function more() {
      const mine = ++turn;
      const {folder, path, entries, next} = shown;
      const answer = await part(folder, path, next);
      if (mine !== turn) return;
      shown = {...shown, entries: [...entries, ...answer.entries], next: answer.next, unreadable: answer.unreadable, hidden: answer.hidden};
      changed();
      document.querySelectorAll('.page-content .file-row')[entries.length]?.querySelector('button')?.focus();
    }

    /** Opens a directory and puts the focus on its place, because the entry that had it is gone. */
    async function open(path) {
      await read(shown.folder, path);
      document.querySelector('.page-content [data-files-place]')?.focus();
    }

    const entryOf = key => shown?.entries?.find(entry => join(shown.path, entry.name) === key);
    const about = entry => [entry.kind === 'folder' ? 'Folder' : entry.kind === 'file' ? sized(entry.bytes) : 'A link or a special file',
      Number.isFinite(entry.changedAt) ? `Changed ${timeOf(entry.changedAt)}` : ''].filter(Boolean).join(' · ');

    function row(entry) {
      const key = join(shown.path, entry.name);
      const folder = entry.kind === 'folder';
      const name = html`<span><strong>${visible(entry.name)}</strong><small>${about(entry)}</small></span>`;
      return html`<li class="file-row">${folder
        ? html`<button type="button" class="file-name" data-action="folder-directory" data-key="${key}">${icon('Folders')}${name}</button>`
        : html`<div class="file-name">${icon('document')}${name}</div>`}${
        supports('folder-move-file') || supports('folder-file-remove') ? button('Change', 'folder-entry', key, 'quiet', `Change ${visible(entry.name)}`) : ''}</li>`;
    }

    function place(name) {
      const parts = shown.path ? shown.path.split('/') : [];
      return html`<div class="crumbs" role="group" aria-label="Open folder" data-files-place tabindex="-1">${[name, ...parts].map(visible).map((label, index) => {
        const here = index === parts.length;
        return html`${index ? html`<span aria-hidden="true">/</span>` : ''}${here ? html`<strong aria-current="location">${label}</strong>`
          : button(label, 'folder-directory', parts.slice(0, index).join('/'), 'quiet')}`;
      })}</div>`;
    }

    function list() {
      if (!shown.entries) return shown.problem
        ? notice({tone: 'warning', live: true, title: 'The files could not be read.', line: shown.problem, children: html`<div class="actions">${button('Try again', 'folder-files-again', 'again')}</div>`})
        : html`<p role="status">Reading the files…</p>`;
      const old = shown.problem ? notice({tone: 'warning', live: true, title: 'The last read failed, so this list can be old.', line: shown.problem}) : '';
      const missed = shown.unreadable ? notice({tone: 'warning', title: shown.unreadable === 1 ? 'One name here cannot be shown, because it is not text.' : `${several(shown.unreadable, 'name', 'names')} here cannot be shown, because they are not text.`}) : '';
      const rows = shown.entries.length ? html`<ul class="file-list">${shown.entries.map(row)}</ul>` : shown.unreadable || shown.hidden ? '' : html`<p class="empty-state">Nothing is in here yet.</p>`;
      const system = shown.hidden > 0 ? html`<p class="hint">${shown.hidden === 1 ? 'One system file here is not shown.' : `${several(shown.hidden, 'system file', 'system files')} here are not shown.`}</p>` : '';
      return html`${old}${missed}${rows}${shown.next == null ? '' : html`<div class="actions list-more">${action({label: 'Show more', action: 'folder-files-more', glyph: null})}<span class="hint">${shown.entries.length.toLocaleString()} are shown.</span></div>`}${system}`;
    }

    function render(name) {
      if (!shown) return '';
      return html`<section class="section" data-files><h2>Files</h2><div class="card"><div class="files-top">${place(name)}${
        supports('folder-make-directory') && shown.entries ? action({label: 'New folder in here', action: 'folder-directory-new', glyph: 'add'}) : ''}</div>${list()}</div></section>`;
    }

    const named = lead => html`<p>${lead}</p><p class="folder-path"><strong>${visible(picked.name)}</strong></p>`;
    const kindOf = () => ({folder: 'folder', file: 'file'})[picked.kind] ?? 'link or special file';

    function choose(key) {
      const entry = entryOf(key);
      if (!entry) return;
      picked = {...entry, path: key, folder: shown.folder};
      const moves = supports('folder-move-file');
      dialog.modal(`Change this ${kindOf()}`, html`<p class="folder-path"><strong>${visible(picked.name)}</strong><br>${about(entry)}</p>`, html`${
        moves ? html`${button('Rename', 'folder-entry-rename')}${button('Move', 'folder-entry-move')}` : ''}${
        supports('folder-file-remove') ? button('Remove', 'folder-entry-remove', undefined, 'danger') : ''}${forms.cancel}`);
    }

    /** A name is one part of a path, so it never moves the entry somewhere else. */
    function oneName(form) {
      const name = form.elements.name.value;
      if (name.includes('/') || ['', '.', '..'].includes(name.trim())) {
        form.elements.name.focus();
        throw Error('Type a name without “/”.');
      }
      return name;
    }
    const nameField = value => html`<label>Name<input name="name" value="${value}" maxlength="255" autocomplete="off" autocapitalize="off" spellcheck="false" required></label>`;

    const rename = () => forms.open({id: 'folder-entry-rename-form', title: `Rename this ${kindOf()}`, lead: named('It has this name now:'), fields: nameField(picked.name), label: 'Rename'});
    const makeNew = () => forms.open({id: 'folder-directory-form', title: 'New folder',
      lead: html`<p class="folder-path">It goes into ${shown.path ? html`<strong>${visible(shown.path)}</strong>` : 'the top of this folder'}.</p>`, fields: nameField(''), label: 'Make the folder'});
    const remove = () => forms.open({id: 'folder-entry-remove-form', title: `Remove this ${kindOf()}?`, tone: 'danger', label: 'Remove',
      lead: html`${named(picked.kind === 'folder' ? 'This erases the folder and everything in it at once:' : `This erases the ${kindOf()} at once:`)}<p>Only a restore point or a backup that has it can bring it back.</p>`,
      fields: forms.confirmField('Type its name to go on')});

    async function change(form, op, args, told) {
      if (await forms.send(form, call(op, args)) === dialog.superseded) return;
      await finish(told, args.to ?? args.path);
    }
    /** The focus goes to the changed entry, and to the place of the list when the entry is gone. */
    async function finish(told, key) {
      dialog.close(true);
      done(told);
      await again();
      focusEntry(key);
    }
    function focusEntry(key) {
      const page = document.querySelector('.page-content');
      (page?.querySelector(`.file-row [data-key="${CSS.escape(key)}"]`) ?? page?.querySelector('[data-files-place]'))?.focus({preventScroll: true});
    }

    /** What the person looked at is another thing now, so the dialog goes and the list is read again. Each other refusal keeps the dialog. */
    async function removeEntry(form) {
      const {folder, path, kind} = picked;
      try {
        await change(form, 'folder-file-remove', {folder, path, kind, confirm: forms.confirmed(form, last(path)), confirmed: true}, `“${visible(picked.name)}” was removed.`);
      } catch (error) {
        if (error.message !== CHANGED) throw error;
        dialog.close(true);
        await again();
        focusEntry(path);
        throw error;
      }
    }

    /** Only the folders of a directory are places to move to. The entry itself is not one of them. */
    async function browse(path, after) {
      const {folder} = picked;
      const answer = await forms.ask(part(folder, path, after));
      if (answer === dialog.superseded) return;
      const before = after == null ? [] : target.entries;
      target = {path, next: answer.next, entries: [...before, ...answer.entries.filter(entry => entry.kind === 'folder' && join(path, entry.name) !== picked.path)]};
      const same = path === above(picked.path);
      const rows = target.entries.map(entry => html`<li class="file-row"><div class="file-name">${icon('Folders')}<span><strong>${visible(entry.name)}</strong></span></div>${
        button('Open', 'folder-move-open', join(path, entry.name), 'default', `Open ${visible(entry.name)}`)}</li>`);
      const panel = dialog.modal('Move to', html`${named('Move this:')}<p class="folder-path" data-move-place>To: <strong>${visible(path) || 'The top of this folder'}</strong></p>${
        path ? html`<div class="actions dialog-steps">${button('Up one folder', 'folder-move-open', above(path))}</div>` : ''}${
        rows.length ? html`<ul class="file-list">${rows}</ul>` : html`<p>No other folder is in here.</p>`}${
        target.next == null ? '' : html`<div class="actions dialog-steps">${button('Show more', 'folder-move-more')}</div>`}`,
      html`${forms.cancel}${action({label: same ? 'It is here now' : 'Move here', action: 'folder-move-here', glyph: null, tone: 'primary', disabled: same})}`);
      if (before.length) panel.querySelectorAll('.file-row')[before.length]?.querySelector('button').focus();
    }

    async function move() {
      const to = join(target.path, picked.name);
      if (await forms.ask(call('folder-move-file', {folder: picked.folder, from: picked.path, to})) !== dialog.superseded) await finish(`“${visible(picked.name)}” was moved.`, to);
    }

    return {
      read, again, render,
      get loading() { return !!shown?.loading; },
      clear() { turn++; shown = picked = target = null; },
      clicks: {
        'folder-directory': data => open(data.key), 'folder-files-more': more, 'folder-files-again': again, 'folder-directory-new': makeNew,
        'folder-entry': data => choose(data.key), 'folder-entry-rename': rename, 'folder-entry-remove': remove,
        'folder-entry-move': () => browse(above(picked.path)), 'folder-move-open': data => browse(data.key),
        'folder-move-more': () => browse(target.path, target.next), 'folder-move-here': move,
      },
      submits: {
        'folder-directory-form': form => { const name = oneName(form); return change(form, 'folder-make-directory', {folder: shown.folder, path: join(shown.path, name)}, `“${visible(name)}” was made.`); },
        'folder-entry-rename-form': form => { const name = oneName(form); return change(form, 'folder-move-file', {folder: picked.folder, from: picked.path, to: join(above(picked.path), name)}, `It is now called “${visible(name)}”.`); },
        'folder-entry-remove-form': removeEntry,
      },
    };
  },
};
