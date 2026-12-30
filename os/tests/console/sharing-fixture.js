/*
 * Synthetic sharing on the home network. The members come from crates/anima-os-sharing (sharing/listing.rs), the words from
 * crates/anima-os-session (sharing/words.rs), and sharing.mjs compares them. An argument that the session does not know is refused.
 */
(() => {
  const operations = {
    'sharing-list': [], 'sharing-suggest-password': [], 'sharing-person-add': ['name', 'password', 'folders', 'requestId'],
    'sharing-password-set': ['person', 'password', 'requestId'], 'sharing-folders-set': ['person', 'folders', 'requestId'],
    'sharing-person-remove': ['person', 'confirm', 'confirmed', 'requestId'], 'sharing-network-set': ['network', 'requestId'], 'sharing-network-clear': ['confirmed'],
  };
  const words = {
    off: 'No folder is open to anybody. Add a person, and choose the folders that the person can open.',
    no_network: 'Nobody can connect yet. Choose your home network, and sharing starts at once.',
    away: 'The server is not on your home network now, so nobody can connect. Connect it to that network, or choose the network that it is on now.',
    on: 'The people below can open their folders on your home network.',
    failed: 'Sharing could not start, so nobody can connect. The server tries again every 15 seconds. If this stays, restart the server.',
    still_open: 'Somebody can still be connected, also a person who has no access any more. Restart the server, so that nobody keeps access.',
    unknown: 'This console does not know the state of sharing. Refresh the page, or update the server.',
  };
  fixture.sharingWords = words;
  /** What a change says that could not end the connections: a new person can be refused before the save. */
  fixture.sharingOpen = {
    add: 'The server could not end the open connections. Restart the server, then look at the list of people.',
    saved: 'The change is saved, but the server could not end the open connections. Restart the server, so that nobody keeps access.',
  };
  let made = 0;
  const identity = () => `0199b300-0000-7000-8000-${String(++made).padStart(12, '0')}`;
  const refuse = text => { throw Error(text); };
  const CABLE = {interface: 'enp1s0', kind: 'cable', address: '192.168.1.10', routerAddress: '192.168.1.1', router: 'aa:bb:cc:00:00:01'};
  const WIFI = {interface: 'wlan0', kind: 'wifi', address: '10.0.4.7', routerAddress: '10.0.4.1', router: 'aa:bb:cc:00:00:02'};
  const homeOf = ({interface: card, router}) => ({interface: card, router});

  /** With `silent` the routers do not answer the question of one list, and sharing goes on. */
  /** states: none, off, no_network, away, on, failed, still_open, unknown. Folders are the ones of `useFolders`, so call that first. */
  fixture.useSharing = (name = 'none') => {
    const [photos, films] = fixture.folders.all;
    const people = name === 'none' ? [] : [{id: identity(), name: 'Anna', folders: name === 'off' ? [] : [{id: photos.id, right: 'write'}, {id: films.id, right: 'read'}]}, {id: identity(), name: 'Ben', folders: name === 'off' ? [] : [{id: films.id, right: 'read'}]}];
    fixture.sharing = {people, networks: [{...CABLE}, {...WIFI}], network: ['on', 'failed', 'still_open', 'unknown'].includes(name) ? homeOf(CABLE) : name === 'away' ? {interface: 'enp1s0', router: 'aa:bb:cc:00:00:09'} : null,
      broken: ['failed', 'still_open', 'unknown'].includes(name) ? name : null, calls: [], done: {}, passwordCodes: [], matched: []};
    delete fixture.lateSharing;
    delete fixture.failSharing;
    delete fixture.sharingDelays;
  };

  const same = (one, other) => one?.interface === other?.interface && one?.router === other?.router;
  const fit = folder => folder.removed ? 'removed' : /[^\p{L}\p{N} \-_.'()&!@~]/u.test(folder.name) ? 'bad_name' : 'ready';
  const folderOf = id => fixture.folders.all.find(folder => folder.id === id);
  const personOf = id => fixture.sharing.people.find(person => person.id === id) ?? refuse('This person or folder is no longer there. Refresh the page.');
  function state() {
    const {people, network, networks, broken} = fixture.sharing;
    if (['still_open', 'unknown'].includes(broken)) return broken;
    if (!people.some(person => person.folders.some(({id}) => folderOf(id) && fit(folderOf(id)) === 'ready'))) return 'off';
    if (!network) return 'no_network';
    return !networks.some(entry => same(entry, network)) ? 'away' : broken ?? 'on';
  }
  const typed = () => String.fromCharCode(...fixture.sharing.passwordCodes);
  /** Which password came is never kept, only whether it is the one that the test typed or the server suggested. */
  function accept(password) {
    fixture.sharing.matched.push(password === typed());
    if (/^password/i.test(password)) refuse('This password is too easy to guess. Choose a longer one, or use the suggested one.');
  }
  function grants(folders, had = []) {
    for (const {id} of folders) {
      if (!folderOf(id)) refuse('This person or folder is no longer there. Refresh the page.');
      if (had.some(grant => grant.id === id)) continue;
      if (fit(folderOf(id)) === 'removed') refuse('A folder is in Removed. Put it back first, or leave it out.');
      if (fit(folderOf(id)) === 'bad_name') refuse('The name of a folder cannot be used on the network. Rename the folder first.');
    }
    return folders;
  }
  /** The same request again changes nothing more. */
  const change = (edit, isNew) => args => {
    const {done, broken} = fixture.sharing;
    if (isNew && broken === 'still_open') refuse(fixture.sharingOpen.add);
    const id = args.requestId && args.requestId in done ? done[args.requestId] : edit(args) ?? null;
    if (args.requestId) done[args.requestId] = id;
    if (broken === 'still_open') refuse(fixture.sharingOpen.saved);
    return {id, state: state(), words: words[state()]};
  };

  const answers = {
    'sharing-list'() {
      const {people, network, silent} = fixture.sharing;
      const networks = fixture.sharing.networks.map(entry => silent ? {...entry, router: null} : entry);
      return {state: state(), words: words[state()], network, networks: networks.map(entry => ({...entry, home: same(entry, network)})),
        people: people.map(person => ({...person, folders: person.folders.filter(({id}) => folderOf(id))})),
        folders: fixture.folders.all.map(folder => ({id: folder.id, name: folder.name, state: fit(folder), people: people.filter(person => person.folders.some(({id}) => id === folder.id)).length}))};
    },
    'sharing-suggest-password': () => ({password: typed()}),
    'sharing-person-add': change(({name, password, folders}) => {
      if (fixture.sharing.people.some(person => person.name.toLowerCase() === name.toLowerCase())) refuse('Another person already has this name. Choose another name.');
      accept(password);
      const next = {id: identity(), name, folders: grants(folders)};
      fixture.sharing.people.push(next);
      return next.id;
    }, true),
    'sharing-password-set': change(({person, password}) => { personOf(person); accept(password); return person; }),
    'sharing-folders-set': change(({person, folders}) => { personOf(person).folders = grants(folders, personOf(person).folders); return person; }),
    'sharing-person-remove': change(({person, confirm, confirmed}) => {
      if (confirmed !== true || confirm !== personOf(person).name) refuse('The typed name is not the same. Type it again.');
      fixture.sharing.people = fixture.sharing.people.filter(entry => entry.id !== person);
      return person;
    }),
    'sharing-network-set': change(({network}) => {
      if (!fixture.sharing.networks.some(entry => same(entry, network))) refuse('The server is not on this network any more. Look at the networks again, and choose again.');
      fixture.sharing.network = network;
    }),
    'sharing-network-clear': change(({confirmed}) => { if (confirmed !== true) refuse('Confirm that sharing ends for everybody first.'); fixture.sharing.network = null; }),
  };

  /** Null for an operation of another part. */
  fixture.answerSharing = (op, args) => {
    if (!Object.hasOwn(answers, op)) return null;
    const delay = fixture.sharingDelays?.[op];
    /** Before this moment the page has no answer. */
    const until = performance.now() + (delay ?? 20);
    fixture.sharing.calls.push({op, args: 'password' in args ? {...args, password: true} : args, until});
    try {
      if (fixture.failSharing?.[op]) refuse(fixture.failSharing[op]);
      const extra = Object.keys(args).filter(name => !operations[op].includes(name));
      if (extra.length) refuse(`Unknown argument: ${extra.join(', ')}`);
      const value = structuredClone(answers[op](args));
      if (fixture.lateSharing?.[op]) refuse(fixture.lateSharing[op]); // The change is made, and its answer came too late.
      return {delay, value};
    } catch (error) {
      return {delay, error: error.message};
    }
  };
  fixture.sharingOperations = Object.keys(operations);
  fixture.useSharing();
})();
