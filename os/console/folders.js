/* Folders: which of its pages is open, its readings, and the way of each click to the part that does it. */
window.AnimaFolders = {
  create({call: request, supports, dialog, unlocked, onPage, space, size, changed}) {
    let view = {name: 'list'};
    let detail = null;
    let problem = '';
    let told = '';
    let every = false;
    /** The last change whose answer did not come (or that sharing did not follow), until a list has every change. */
    let late = null;
    /** The folder that may still get a restore point. One more click would make a second one. */
    let held = null;
    let changing = false;
    /** A change of this person was not seen in the open directory yet. */
    let unseen = false;
    let timer;
    const AGAIN = 3000;

    /** These sentences of the session (owner.rs and folders/words.rs, letter for letter) say that a change can be made, whole or in part. */
    const LATE = 'This takes longer than expected and may still finish. Look at the list before you try again.';
    const SAVED = 'The change is saved, but sharing on the home network does not follow it yet. The server tries again by itself, and you can try again too. Until then the list may show the folder as it was before. If this takes more than some minutes, restart the server, so that nobody keeps access.';
    const PERHAPS = [LATE, SAVED,
      'Part of it is erased. Remove it again to go on.', 'Part of it is erased. Choose Erase now again to go on.'];
    const READS = ['folders', 'folder-details', 'folder-files', 'bring-status', 'bring-sources', 'bring-probe', 'bring-browse', 'sharing-list', 'sharing-suggest-password'];
    const call = (op, args) => request(op, args).catch(error => {
      if (PERHAPS.includes(error.message) && !READS.includes(op)) void readAgain(() => remember(op, args, error.message));
      throw error;
    });
    function remember(op, args, message) {
      if (!unlocked() || !op.startsWith('folder-') || ![LATE, SAVED].includes(message)) return;
      late = {saved: message === SAVED};
      unseen = true;
      if (op === 'folder-point-add' && message === LATE) held = args.folder;
    }
    /** A read that started before the change could still show the old state. */
    async function readAgain(note) {
      note();
      if (list.loading) { await list.refresh(); note(); }
      if (unlocked()) await Promise.all([bring.settled(), sharing.settled(), refresh({visit: view.name === 'folder'})]);
    }

    const sized = bytes => Number.isFinite(bytes) ? AnimaBackupWords.amount(bytes, size) : 'Size not known';
    const watching = asked => (op, args) => call(op, args).catch(error => { asked(error.message); throw error; });
    const list = AnimaReading.create({call: watching(text => { problem = text; }), op: 'folders', keepOnFailure: true, changed: listed, accept(value) {
      if (!Array.isArray(value?.folders)) throw Error('Unknown reading.');
      if (!AnimaFolderState.isChanging(value)) late = null;
      return value;
    }});
    /** While a list lacks a change it is read again every few seconds. With the whole list the open page is read again too. */
    function listed() {
      changed();
      clearTimeout(timer);
      const before = changing;
      changing = AnimaFolderState.isChanging(list.value);
      if (changing) timer = setTimeout(() => { if (unlocked() && onPage()) void list.refresh(); }, AGAIN);
      else {
        if (before && unlocked() && onPage()) void refresh({visit: unseen && view.name === 'folder'});
        unseen = false;
      }
    }
    const folderOf = id => detail?.id === id && detail.reading.value?.folder || list.value?.folders.find(folder => folder.id === id);
    const forms = AnimaFolderForms.create({dialog, unlocked});
    const heading = selector => (document.querySelector(`.page-content ${selector}`) ?? document.querySelector('.page-content h1'))?.focus();

    const shared = {call, supports, dialog, forms, unlocked, size, sized, changed, space, folderOf, isShared: id => sharing.isShared(id), pointsOf: () => detail?.reading.value?.points ?? []};
    const sharing = AnimaSharing.create({...shared, tell, place: () => view});
    const files = AnimaFolderFiles.create({...shared, done: tell});
    const changes = AnimaFolderChanges.create({...shared, done: finished});
    const bring = AnimaBringOver.create({...shared, tell, shows: onPage, opened: openBring});

    function tell(text) {
      told = text;
      document.querySelector('[data-home-status]').textContent = text;
    }

    function read(id) {
      const entry = {id, problem: ''};
      entry.reading = AnimaReading.create({call: watching(text => { entry.problem = text; }), op: 'folder-details', args: {folder: id}, keepOnFailure: true, changed, accept(value) {
        if (!value?.folder || !Array.isArray(value.points)) throw Error('Unknown reading.');
        // The program answers this after each change that came before it, so a late restore point is in it.
        if (held === id) held = late = null;
        return value;
      }});
      return entry;
    }

    /** The files of the open directory are read on a visit and after a change only: a list that moves is hard to use. */
    async function refresh({visit = false} = {}) {
      if (!supports('folders')) return;
      // The routers can take ten seconds to answer, so only the page that is about them waits.
      const people = (visit || view.name === 'sharing') && sharing.refresh();
      await Promise.all([list.refresh(), bring.refresh(), detail?.reading.refresh(), view.name === 'sharing' && people, visit && view.name === 'bring' && bring.look(),
        visit && view.name === 'folder' && files.again()]);
    }

    function show(next) {
      if (view.name === 'bring' && next.name !== 'bring') bring.forget();
      view = next;
      detail = next.name === 'folder' ? read(next.id) : null;
      files.clear();
      told = '';
      every = false;
    }

    async function openFolder(id) {
      show({name: 'folder', id});
      changed();
      heading('h1');
      void sharing.refresh();
      await Promise.all([detail.reading.refresh(), supports('folder-files') && files.read(id, '')]);
    }
    async function openBring() {
      show({name: 'bring'});
      changed();
      heading('h1');
      await Promise.all([bring.refresh(), bring.look()]);
    }
    async function openSharing() {
      show({name: 'sharing'});
      changed();
      heading('h1');
      await sharing.refresh();
    }
    async function home() {
      const from = view;
      show({name: 'list'});
      changed();
      heading(from.name === 'folder' ? `[data-key="${CSS.escape(from.id)}"]` : `[data-action=${from.name}-open]`);
      await refresh({visit: true});
    }

    /** After a change the page is read again. A folder that went to Removed has no page of its own. */
    async function finished(text, after, answer) {
      const gone = after === 'gone' && view.name === 'folder';
      if (gone) show({name: 'list'});
      tell(text);
      if (after === 'made') bring.receive(answer?.id);
      if (gone) { changed(); heading('h1'); }
      if (list.loading) await list.refresh();
      if (!unlocked()) return;
      void sharing.settled();
      await refresh({visit: view.name === 'list'});
    }

    const clicks = {...files.clicks, ...changes.clicks, ...bring.clicks, ...sharing.clicks, 'sharing-open': openSharing, 'folder-home': home, 'folder-point-add': data => data.key === held ? undefined : changes.clicks['folder-point-add'](data), 'folder-open': data => openFolder(data.key),
      'folder-points-all': () => { every = true; changed(); }, 'folders-refresh': () => { told = ''; return refresh({visit: true}); }};
    const submits = {...files.submits, ...changes.submits, ...bring.submits, ...sharing.submits};
    const named = (map, key, value) => supports('folders') && Object.hasOwn(map, key ?? '') ? Promise.resolve().then(() => map[key](value)) : null;

    function render() {
      if (!supports('folders') || list.failed && !list.value && problem === AnimaFolderPage.UNSUPPORTED) return AnimaFolderPage.unsupported();
      const active = (list.value?.folders ?? []).filter(folder => !folder.removed);
      const shown = {can: op => supports(op) && !(op.startsWith('bring-') && bring.absent()), size, sized, told, late, listed: list.value,
        folders: active, folderName: id => folderOf(id)?.name, listRead: !!list.value, failed: list.failed, readAt: list.observedAt, loading: list.loading || bring.busy()};
      if (view.name === 'bring') return bring.render(shown);
      if (view.name === 'sharing') return sharing.render(shown);
      if (view.name === 'folder') {
        const {reading} = detail;
        const known = folderOf(view.id);
        return AnimaFolderPage.folder({...shown, detail: reading.value, known, problem: reading.failed ? detail.problem : '', failed: reading.failed, readAt: reading.observedAt,
          all: every, held: held === view.id, access: sharing.access(view.id), files: files.render(known?.name ?? 'Folder'), loading: reading.loading || files.loading});
      }
      const work = shown.can('bring-status') ? bring.jobs(shown) : '';
      if (!list.value) return AnimaFolderPage.waiting({...shown, problem, work});
      return AnimaFolderPage.folders({...shown, value: list.value, work, sharing: sharing.link()});
    }

    return {
      refresh, render,
      /** These only open a page or a form, so a long directory that is still read does not hold them back. */
      moves: name => ['folder-home', 'folder-open', 'bring-open', 'sharing-open'].includes(name),
      /** Each page of this part is a page of its own for the scroll place and the focus. */
      place: () => `Folders/${view.name}/${view.id ?? ''}`,
      /** Runs each ten seconds. */
      tick: open => open ? refresh() : undefined,
      /** The menu always opens the list, and leaving forgets what was chosen on an old server. */
      leave() { show({name: 'list'}); bring.forget(); },
      handle: (name, data) => named(clicks, name, data),
      submit: form => named(submits, form.id, form),
      change(field) { if (field.matches('[data-bring-tick],[data-bring-folder]')) bring.choose(field); else sharing.change(field); },
      clear() {
        list.clear();
        bring.clear();
        sharing.clear();
        show({name: 'list'});
        problem = '';
        late = held = null;
        changing = unseen = false;
        clearTimeout(timer);
      },
    };
  },
};
