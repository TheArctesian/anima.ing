/*
 * Bringing files over: the source, the choice and the copies. The password of an old server is in one place
 * only, `pick.source`, because each look into the server needs it. It goes when the check starts, when the
 * person chooses another source or leaves, and at a lock.
 */
window.AnimaBringOver = {
  create({call, supports, dialog, forms, unlocked, shows, changed, tell, opened}) {
    const {action, html} = AnimaParts;
    /** Only the sentence of a refusal reaches the page, so this is the one of `sign_in_refused` in the session (bring_over/words.rs), letter for letter. */
    const SIGN_IN = 'The old server did not accept this name and password.';
    const ABSENT = 'This version of Anima OS cannot bring files over.';
    const PASSWORD_BYTES = 256;
    const SOON = 2500;
    const listed = name => value => {
      if (!Array.isArray(value?.[name])) throw Error('Unknown reading.');
      return value;
    };
    const status = watched('bring-status', 'jobs', () => { poll(); changed(); });
    const drives = watched('bring-sources', 'drives', changed, true); // A drive can take long to wake up, so the page shows the look.
    let pick = null;
    let waiting = null;
    let another = false;
    let timer = null;
    let turn = 0;

    /** A reading that also keeps why it failed. */
    function watched(op, name, tellPage, notifyStart = false) {
      let problem = '';
      const reading = AnimaReading.create({call: (asked, args) => call(asked, args).catch(error => { problem = error.message; throw error; }),
        op, accept: listed(name), keepOnFailure: true, notifyStart, changed: tellPage});
      return {refresh: reading.refresh, clear: reading.clear,
        get value() { return reading.value; }, get failed() { return reading.failed; }, get loading() { return reading.loading; }, get problem() { return problem; }};
    }

    /** A check or a copy that moves is read more often, while the page shows it. */
    function poll() {
      clearTimeout(timer);
      if (status.value?.jobs.some(AnimaBringPage.moves)) timer = setTimeout(() => { if (unlocked() && shows()) void status.refresh(); }, SOON);
    }
    const refresh = async () => { if (supports('bring-status')) await status.refresh(); };
    /** A read that started before a change could still show the old state. */
    async function settled() {
      if (status.loading) await status.refresh();
      if (unlocked()) await refresh();
    }
    const look = async () => { if (supports('bring-sources')) await drives.refresh(); };

    function forget() {
      turn++;
      if (pick?.source.password) pick.source.password = null;
      pick = waiting = null;
    }

    const browse = (source, path, after) => call('bring-browse', {source, path, ...after ? {after} : {}}).then(listed('entries'));
    const focusPlace = () => document.querySelector('.page-content [data-files-place]')?.focus();
    function start(source, title, read) {
      forget();
      pick = {source, title, path: '', items: [], folder: null, entries: read?.entries, next: read?.next, unreadable: read?.unreadable};
    }

    async function open(path) {
      const mine = ++turn;
      Object.assign(pick, {path, entries: undefined, problem: ''});
      changed();
      let found;
      try {
        const read = await browse(pick.source, path);
        found = {entries: read.entries, next: read.next, unreadable: read.unreadable};
      } catch (error) {
        found = {problem: error.message};
      }
      if (mine !== turn || !pick) return;
      Object.assign(pick, found);
      changed();
      focusPlace();
    }

    async function more() {
      const {source, path, entries, next} = pick;
      const mine = ++turn;
      const read = await browse(source, path, next);
      if (mine !== turn || !pick) return;
      Object.assign(pick, {entries: [...entries, ...read.entries], next: read.next, unreadable: read.unreadable});
      changed();
      if (read.entries.length) document.querySelector(`[data-bring-tick][data-key="${CSS.escape(AnimaFolderWords.join(path, read.entries[0].name))}"]`)?.focus();
    }

    async function useDrive(id) {
      const drive = drives.value?.drives.find(entry => entry.id === id);
      if (!drive) return;
      start({kind: 'drive', id}, drive.name || drive.model || 'The drive');
      await open('');
    }

    const address = () => forms.open({id: 'bring-address-form', title: 'Address of the old server', label: 'Look for it',
      lead: html`<p>You find it on the page or in the app of the old server. It often looks like 192.168.1.20.</p>`,
      fields: html`<label>Address<input name="address" maxlength="253" autocomplete="off" autocapitalize="off" spellcheck="false" required></label>`});

    async function find(form) {
      const field = form.elements.address;
      const probe = await forms.send(form, call('bring-probe', {address: field.value.trim()}));
      if (probe === dialog.superseded) return;
      if (!probe.services?.includes('smb')) {
        field.focus();
        throw Error('This computer answers, but it shares no files that this console can read. Turn on file sharing (SMB) on it.');
      }
      const source = {kind: 'server', address: probe.address, name: null, password: null};
      let read;
      try {
        read = await forms.ask(browse(source, ''));
      } catch (error) {
        return signIn(source, '', error.message);
      }
      if (read !== dialog.superseded) await use(source, read);
    }

    async function use(source, read) {
      start(source, source.address, read);
      dialog.close(true);
      changed();
      focusPlace();
    }

    /** The server is asked without a sign-in first, so this comes only when it wants one. */
    function signIn(source, path, problem) {
      const {address: at, name} = source;
      waiting = {kind: 'server', address: at, path};
      const panel = forms.open({id: 'bring-sign-in-form', title: 'Sign in to the old server', label: 'Sign in',
        lead: html`<p class="folder-path"><strong>${at}</strong> wants a name and a password.</p>`,
        fields: html`<label>Name on the old server<input name="name" value="${name ?? ''}" maxlength="256" autocomplete="off" autocapitalize="off" spellcheck="false" required></label>
          <label>Password<input name="password" type="password" data-secret autocomplete="off" autocapitalize="off" spellcheck="false" required></label>
          <label class="reveal-password"><input type="checkbox" data-reveal-password> Show what I type</label><p class="hint">This server keeps the password only until the copy ends.</p>`});
      if (problem && problem !== SIGN_IN) panel.querySelector('.message').textContent = problem;
    }

    /** Takes the password out of its field before anything else happens. */
    async function signedIn(form) {
      const field = form.elements.password;
      if (new TextEncoder().encode(field.value).length > PASSWORD_BYTES) {
        field.focus();
        throw Error(`This password is too long. It can have at most ${PASSWORD_BYTES} letters, and fewer with letters like é.`);
      }
      const source = {kind: 'server', address: waiting.address, name: form.elements.name.value.trim(), password: field.value};
      field.value = '';
      const {path} = waiting;
      let read;
      try {
        read = await forms.send(form, browse(source, path));
      } catch (error) {
        source.password = null;
        field.focus();
        throw error;
      }
      if (read === dialog.superseded) { source.password = null; return; }
      if (!pick) return use(source, read);
      Object.assign(pick, {source, path, entries: read.entries, next: read.next, unreadable: read.unreadable, problem: '', request: null});
      waiting = null;
      dialog.close(true);
      changed();
      focusPlace();
    }

    /** The same choice sent twice has the same identity, so a lost answer never makes a second copy. The copy has this identity too. */
    async function check() {
      const {source, items, folder} = pick;
      pick.request ??= crypto.randomUUID();
      const mine = turn;
      const mark = pick.request;
      const answer = await call('bring-start', {requestId: mark, source, items, folder}).catch(async error => {
        await settled();
        if (mine !== turn || status.value?.jobs.some(job => job.id === mark)) return {job: mark};
        throw error;
      });
      if (mine !== turn || !answer) return;
      forget();
      another = false;
      changed();
      await settled();
      document.querySelector(`.page-content [data-bring-job="${CSS.escape(answer.job?.id ?? answer.job)}"] button`)?.focus();
    }

    async function change(op, job, told) {
      await call(op, {job});
      tell(told);
      await settled();
    }
    const stop = (job, placed) => dialog.modal('Stop this copy?', html`<p>The old copy is not changed. The files that were copied so far are removed from this server.</p>${
      placed?.length ? html`<p>What is in the folder already stays there: ${placed.map(AnimaFolderWords.visible).join(', ')}.</p>` : ''}`,
      html`${action({label: 'Go on copying', action: 'close'})}${action({label: 'Stop the copy', action: 'bring-stop', glyph: null, tone: 'danger', data: {key: job}})}`);
    async function stopped(job) {
      if (await forms.ask(call('bring-cancel', {job})) === dialog.superseded) return;
      dialog.close();
      await settled();
    }
    /** Only a first check has copied nothing. */
    function cancel(job) {
      const {state, changed, placed} = status.value?.jobs.find(entry => entry.id === job) ?? {};
      return changed || ['copying', 'paused', 'interrupted'].includes(state) ? stop(job, placed) : stopped(job);
    }

    /** A changed choice is another request. */
    function choose(field) {
      if (!pick) return;
      pick.request = null;
      if (field.dataset.bringFolder !== undefined) pick.folder = field.value || null;
      else pick.items = AnimaBringChoice[field.checked ? 'tick' : 'untick'](pick.items, field.dataset.key);
      changed();
    }

    return {
      refresh, settled, look, forget, choose,
      /** An older system names the operation, and its program is not there. */
      absent: () => status.failed && status.problem === ABSENT,
      busy: () => status.loading || drives.loading,
      /** A folder that was made for this copy receives it. */
      receive(folder) { if (pick && folder) Object.assign(pick, {folder, request: null}); },
      render: view => AnimaBringPage.render({...view, status, drives, pick, another}),
      jobs: view => AnimaBringPage.jobs({...view, status, brief: true}, 'Bringing files over'),
      clear() { forget(); clearTimeout(timer); another = false; status.clear(); drives.clear(); },
      clicks: {
        'bring-open': opened, 'bring-look': look, 'bring-drive': data => useDrive(data.key), 'bring-address': address,
        'bring-directory': data => open(data.key), 'bring-more': more, 'bring-sign-in': data => signIn(pick.source, data.key), 'bring-check': check,
        'bring-again': () => { forget(); another = true; changed(); document.querySelector('.page-content h1')?.focus(); void look(); },
        'bring-another': () => { another = true; changed(); void look(); document.querySelector('.page-content [data-bring-drives]')?.scrollIntoView?.(); },
        'bring-approve': data => change('bring-approve', data.key, ''), 'bring-pause': data => change('bring-pause', data.key, ''),
        'bring-resume': data => change('bring-resume', data.key, ''), 'bring-cancel': data => cancel(data.key), 'bring-stop': data => stopped(data.key),
        'bring-dismiss': data => change('bring-dismiss', data.key, ''),
      },
      submits: {'bring-address-form': find, 'bring-sign-in-form': signedIn},
    };
  },
};
