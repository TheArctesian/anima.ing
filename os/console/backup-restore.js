/* Bringing files back: what, from which copy, which part. The files always go beside the live ones. */
window.AnimaBackupRestore = {
  create({call, supports, dialog, unlocked, size, refreshed, placeOf}) {
    const {action, html, notice, row} = AnimaParts;
    const {amount, when} = AnimaBackupWords;
    const TITLE = 'Bring files back';
    const NAMELESS = 'Folder with no known name';
    const nothing = {things: [], copies: [], entries: [], copy: null, chosen: null, label: '', path: '/', next: null, part: null};
    let flow = nothing;
    const people = AnimaBackupPeople.create({call, supports, dialog, unlocked, refreshed});

    const cancel = action({label: 'Cancel', action: 'close'});
    const go = (label, name, data = {}, tone = 'default', ariaLabel) => action({label, action: name, glyph: null, data, tone, ariaLabel});
    const wait = line => dialog.modal(TITLE, html`<p role="status">${line}</p>`, '');
    const ask = request => dialog.guard(request, {active: unlocked});
    const base = path => path === '/' ? 'Everything' : path.slice(path.lastIndexOf('/') + 1);
    const amountOf = copy => Number.isFinite(copy.bytes) ? amount(copy.bytes, size) : 'size not known';
    /** A thing without a name has its time and size, so that two can be told apart. */
    const labelOf = copy => copy.name ?? (copy.thing === 'server' ? 'Server settings' : `${NAMELESS}, copied ${when(copy.at)}, ${amountOf(copy)}`);

    /** Each place whose copies are missing from a list, with the reason. */
    function missing({unreachable = [], away = []}) {
      const all = [...unreachable, ...away.filter(place => !unreachable.some(entry => entry.place === place)).map(place => ({place, reason: 'target_away'}))];
      return all.map(({place: id, reason}) => {
        const place = placeOf(id);
        const name = place?.name ?? 'A drive';
        const locked = place?.access === 'read_only' && ['key_refused', 'needs_person'].includes(reason);
        const why = reason === 'target_away' ? 'is not plugged in' : locked ? 'needs its recovery key again' : 'could not be read';
        return notice({tone: 'warning', title: `${name} ${why}, so its copies are missing from this list.`,
          children: locked ? html`<div class="actions backup-again">${go('Type the key again', 'backup-key-again', {place: id})}</div>`
            : why === 'could not be read' ? html`<p>${AnimaBackupWords.reason(reason)}</p>` : ''});
      });
    }
    /** The way to the rest of a list. An older program counts the rest and cannot send it. */
    const rest = ({more, next}, [one, many], name) => !more && next == null ? '' : html`<div class="backup-more" data-more>${
      more ? html`<p>${more} ${more === 1 ? `${one} is` : `${many} are`} not shown yet.${next == null ? ' This version of Anima OS cannot show the rest.' : ''}</p>` : ''}${
      next == null ? '' : go('Show more', name)}</div>`;

    /** Reads a list from its start, or its next part. The list stays on the screen while a next part is read. */
    async function part(line, first, op, args) {
      if (first == null) wait(line);
      const read = await ask(call(op, {...args, ...first == null ? {} : {first}}));
      return read === dialog.superseded ? null : read;
    }
    /** After "Show more" the focus goes to the first new entry. */
    function shown(panel, before) {
      if (before) [...panel.querySelectorAll('.backup-list .row')].slice(before).map(entry => entry.querySelector('button')).find(Boolean)?.focus();
    }

    async function open(first) {
      const read = await part('Reading the copies…', first, 'backup-copies', {newest: true});
      if (!read) return;
      const before = first == null ? [] : flow.things;
      const newest = new Map(before.map(copy => [copy.thing, copy]));
      for (const copy of read.copies) if (!(newest.get(copy.thing)?.at >= copy.at)) newest.set(copy.thing, copy);
      flow = {...nothing, things: [...newest.values()], next: read.next};
      const rows = flow.things.map((copy, index) => row({title: labelOf(copy), attributes: {'data-restore-thing': copy.thing},
        details: labelOf(copy).startsWith(NAMELESS) ? '' : `Newest copy: ${when(copy.at)} · ${amountOf(copy)}`,
        actions: go('Choose', 'backup-restore-thing', {index}, 'default', `Choose ${labelOf(copy)}`)}));
      shown(dialog.modal(TITLE, html`<p>What do you want back? Your current files do not change.</p>${missing(read)}${rows.length ? html`<div class="backup-list">${rows}</div>` : html`<p>No copies were found.</p>`}${rest(read, ['thing', 'things'], 'backup-restore-more-things')}`, cancel), before.length);
    }

    async function copies(copy, first) {
      const label = labelOf(copy);
      const read = await part('Reading the copies…', first, 'backup-copies', {thing: copy.thing});
      if (!read) return;
      const before = first == null ? [] : flow.copies;
      // A new copy moves the parts by one, so an entry can come twice.
      const all = [...before, ...read.copies.filter(entry => !before.some(other => other.copy === entry.copy))];
      flow = {...flow, label, chosen: copy, copies: all, next: read.next};
      const about = entry => [Number.isFinite(entry.files) ? `${entry.files.toLocaleString()} files` : '', amountOf(entry), entry.asked ? 'Made by hand' : ''].filter(Boolean).join(' · ');
      shown(dialog.modal(TITLE, html`<p>From which copy of “${label}”?</p>${missing(read)}<div class="backup-list">${all.map((entry, at) => row({title: when(entry.at),
        details: [about(entry), entry.complete ? '' : 'Not complete: some files are missing from it.'],
        actions: go('Look inside', 'backup-restore-copy', {index: at}, 'default', `Look inside the copy of ${when(entry.at)}`)}))}</div>${
        rest(read, ['older copy', 'older copies'], 'backup-restore-more-copies')}`, html`${go('Back', 'backup-restore')}${cancel}`), before.length);
    }

    async function browse(path, first) {
      const {copy} = flow;
      const read = await part('Opening the copy…', first, 'backup-files', {copy: copy.copy, path});
      if (!read) return;
      const before = first == null ? [] : flow.entries;
      flow = {...flow, path, entries: [...before, ...read.entries], next: read.next};
      const entry = (file, index) => row({title: file.name, details: file.kind === 'dir' ? 'Folder' : file.kind === 'file' ? amount(file.bytes, size) : file.kind === 'symlink' ? 'Link' : 'Cannot be opened',
        actions: file.kind === 'dir' ? go('Open', 'backup-restore-open', {index}, 'default', `Open ${file.name}`)
          : file.kind === 'file' ? go('Choose', 'backup-restore-pick', {index}, 'default', `Choose ${file.name}`) : undefined});
      shown(dialog.modal(TITLE, html`<p class="backup-path">${flow.label} · ${when(copy.at)}<br><strong>${path === '/' ? 'All files' : path}</strong></p>
        <div class="actions backup-browse">${path === '/' ? '' : go('Up one folder', 'backup-restore-up')}${go(path === '/' ? 'Choose everything' : 'Choose this folder', 'backup-restore-all', {}, 'primary')}${path === '/' ? people.link(copy) : ''}</div>
        ${flow.entries.length ? html`<div class="backup-list">${flow.entries.map(entry)}</div>` : html`<p>This folder is empty.</p>`}${rest(read, [], 'backup-restore-more-files')}`,
      html`${go('Back', 'backup-restore')}${cancel}`), before.length);
    }

    function confirm(path) {
      const {copy} = flow;
      flow = {...flow, part: path};
      dialog.modal(TITLE, html`<p>${path === '/' ? 'Everything' : path} from “${flow.label}”, as it was ${when(copy.at)}.</p>
        <p data-restore-target>${copy.thing === 'server' ? 'It goes into a new folder on this server that only an administrator can open. The settings in use do not change.'
          : 'It goes into a new shared folder. The Backups page gives its name when it is done. Your current files do not change.'}</p>${
        copy.complete ? '' : notice({tone: 'warning', title: 'This copy is not complete. Some files are missing from it.'})}`,
      html`${cancel}${go('Bring back', 'backup-restore-start', {}, 'primary')}`);
    }

    async function start() {
      const {copy, part, label} = flow;
      wait('Starting…');
      const started = await ask(call('backup-restore', {copy: copy.copy, thing: copy.thing, ...part === '/' ? {} : {path: part}}));
      refreshed();
      if (started === dialog.superseded) return;
      dialog.modal(TITLE, html`<p>${base(part)} from “${label}” is on its way. It goes on when you leave this page.</p>
        <p>When it is done, the Backups page says where the files are.</p>`, action({label: 'Done', action: 'close', tone: 'primary', glyph: 'checkmark'}));
    }

    return {
      clicks: {
        'backup-restore': () => open(), 'backup-restore-thing': data => copies(flow.things[Number(data.index)]),
        'backup-restore-more-things': () => open(flow.next), 'backup-restore-more-copies': () => copies(flow.chosen, flow.next),
        'backup-restore-copy': data => { flow = {...flow, copy: flow.copies[Number(data.index)]}; return browse('/'); },
        'backup-restore-open': data => browse(flow.entries[Number(data.index)].path),
        'backup-restore-up': () => browse(flow.path.slice(0, flow.path.lastIndexOf('/')) || '/'),
        'backup-restore-more-files': () => browse(flow.path, flow.next),
        'backup-restore-pick': data => confirm(flow.entries[Number(data.index)].path),
        'backup-restore-all': () => confirm(flow.path), 'backup-restore-start': start,
        'backup-people': () => people.preview(flow.copy), 'backup-people-start': people.start,
      },
      clear() { flow = nothing; people.clear(); },
    };
  },
};
