/* Sharing on the home network: its reading, for the Sharing page and for the pages of the folders. */
window.AnimaSharing = {
  create({call, supports, dialog, forms, unlocked, tell, changed}) {
    /** This sentence of the session (sharing.rs, letter for letter) says that the system has no such program. */
    const ABSENT = 'This version of Anima OS cannot share folders on the home network.';
    let problem = '';
    const list = AnimaReading.create({call: (op, args) => call(op, args).catch(error => { problem = error.message; throw error; }), op: 'sharing-list', keepOnFailure: true, changed, accept(value) {
      if (![value?.networks, value?.people, value?.folders].every(Array.isArray)) throw Error('Unknown reading.');
      return value;
    }});
    /** An earlier answer does not count when the program itself is not there. */
    const offered = () => supports('sharing-list') && !(list.failed && problem === ABSENT);
    const refresh = async () => { if (supports('sharing-list')) await list.refresh(); };
    /** A read that started before a change could still show the old state. */
    async function settled() {
      if (list.loading) await list.refresh();
      if (unlocked()) await refresh();
    }
    const changes = AnimaSharingChanges.create({call, supports, dialog, forms, valueOf: () => list.value, refresh: settled,
      async done(text) { tell(text); await settled(); }});
    const now = () => ({value: list.value, failed: list.failed, readAt: list.observedAt, loading: list.loading, problem});

    return {
      ...changes, refresh, settled, offered, clear() { list.clear(); problem = ''; },
      get loading() { return list.loading; },
      isShared: id => !!list.value?.folders.find(folder => folder.id === id)?.people,
      render: shown => offered() ? AnimaSharingPage.page({...shown, ...now()}) : AnimaSharingPage.page({...shown, ...now(), value: undefined, failed: true, problem: ABSENT}),
      link: () => offered() ? AnimaSharingPage.link(list.value) : '',
      access: id => offered() ? AnimaSharingPage.access(now(), id) : '',
    };
  },
};
