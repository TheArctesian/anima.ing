/* The people in a copy of the server: who they are, what each can open here, and bringing them back. */
window.AnimaBackupPeople = {
  create({call, supports, dialog, unlocked, refreshed}) {
    const {action, html, notice, row} = AnimaParts;
    const {visible} = AnimaFolderWords;
    const {quoted, RIGHTS} = AnimaSharingWords;
    const TITLE = 'Bring people back';
    let shown = null;

    const cancel = action({label: 'Cancel', action: 'close'});
    const back = action({label: 'Back', action: 'backup-restore', glyph: null});
    const wait = line => dialog.modal(TITLE, html`<p role="status">${line}</p>`, '');
    const ask = request => dialog.guard(request, {active: unlocked});
    const offered = copy => copy.thing === 'server' && supports('backup-people');
    const link = copy => offered(copy) ? action({label: 'People in this copy', action: 'backup-people', glyph: null}) : '';

    /** A folder without a known name has only its identifier, so the line says that. */
    function lineOf({name, right, folder}) {
      const earlier = name == null ? 'A folder with no known name' : quoted(name);
      if (!folder) return `${earlier} did not come back, so this person cannot open it.`;
      const can = RIGHTS[right] ?? 'has access that this console does not know';
      return folder.name === name ? `${earlier}: ${can}` : `${earlier} is now ${quoted(folder.name)}: ${can}`;
    }

    /** A folder that came back can have a name that no share can have. */
    const usable = ({folder}, sharing) => folder && !['bad_name', 'removed'].includes(sharing?.folders.find(entry => entry.id === folder.id)?.state);
    /** What happens with sharing after it. When that cannot be read, both cases are told. */
    const after = (sharing, people) => !people.some(person => person.folders.some(grant => usable(grant, sharing))) ? 'Nobody has a folder here that can be shared yet. Choose the folders of each person in Folders, under Sharing.'
      : !sharing ? 'Sharing starts at once if a home network is chosen on this server. If not, it stays off until you choose one.'
      : sharing.network ? 'A home network is chosen on this server, so sharing starts at once.' : 'Sharing stays off until you choose the home network on this server.';

    async function preview(copy) {
      shown = null;
      wait('Reading the people in this copy…');
      const sharing = supports('sharing-list') ? call('sharing-list').catch(() => null) : null;
      let read;
      try {
        read = await ask(Promise.all([call('backup-people', {copy: copy.copy}), sharing]));
      } catch (error) {
        return failed(error, '');
      }
      if (read === dialog.superseded) return;
      const [{people, present}, network] = read;
      const rows = people.map(person => row({title: visible(person.name), attributes: {'data-earlier-person': true},
        details: person.folders.length ? person.folders.map(lineOf) : 'Could open no folder.'}));
      const lost = people.some(person => person.folders.some(({folder}) => !folder));
      const possible = people.length > 0 && present === 0 && supports('backup-people-restore');
      if (possible) shown = {copy: copy.copy, count: people.length};
      dialog.modal(TITLE, html`${people.length ? html`<div class="backup-list">${rows}</div>` : html`<p>This copy holds no people of shared folders.</p>`}${
        people.length && lost && !present ? notice({tone: 'warning', title: 'Some folders did not come back yet. Bring them back first. A folder that comes later opens for nobody until you choose it in Sharing.'}) : ''}${
        people.length && present ? notice({tone: 'warning', title: 'This server has people already, so these cannot come back.', line: 'Remove the people of this server first, or add the others by hand. Both are in Folders, under Sharing.'}) : ''}${
        possible ? html`<p data-people-after>Their passwords stay the same. ${after(network, people)}</p>` : ''}`,
      html`${back}${cancel}${possible ? action({label: 'Bring the people back', action: 'backup-people-start', glyph: null, tone: 'primary'}) : ''}`);
    }

    const failed = (error, line) => dialog.modal(TITLE, html`<p class="message" role="alert">${error.message}</p>${line ? html`<p>${line}</p>` : ''}`, html`${back}${cancel}`);

    /** Only the view of this copy can start it, and only one time. */
    async function start() {
      if (!shown) return;
      const {copy, count} = shown;
      shown = null;
      wait('Bringing the people back. This can take some minutes…');
      let answer;
      try {
        answer = await ask(call('backup-people-restore', {copy}));
      } catch (error) {
        return failed(error, 'Look at the people in Folders, under Sharing, before you try again.');
      } finally {
        refreshed();
      }
      if (answer === dialog.superseded) return;
      dialog.modal(TITLE, html`<p>${count === 1 ? 'One person is' : `${count} people are`} back, with the same passwords as before.</p><p>${answer.words} You find this in Folders, under Sharing.</p>`,
        action({label: 'Done', action: 'close', tone: 'primary', glyph: 'checkmark'}));
    }

    return {link, preview, start, clear() { shown = null; }};
  },
};
