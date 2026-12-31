/* The words of sharing on the home network. What a state means comes from the session (sharing/words.rs). */
window.AnimaSharingWords = (() => {
  const {several, visible} = AnimaFolderWords;
  const quoted = name => `“${visible(name)}”`;
  const TITLES = {
    off: ['Nobody can open a folder yet', 'quiet'],
    no_network: ['No home network is chosen', 'warning'],
    away: ['The server is not on your home network', 'warning'],
    on: ['Sharing is on', 'good'],
    failed: ['Sharing could not start', 'down'],
    still_open: ['Open connections could not be ended', 'down'],
  };
  const titled = state => TITLES[state] ?? ['The state of sharing is not known', 'warning'];
  /** Only these states mean that nobody can connect. Connections can be open in another one, also in one that is not known. */
  const isShut = state => ['off', 'no_network', 'away', 'failed'].includes(state);
  const RIGHTS = {read: 'can open', write: 'can change'};
  const KINDS = {cable: 'Cable', wifi: 'Wi-Fi'};
  const kindOf = network => KINDS[network.kind] ?? 'Network card';

  /** What a person has to know before something is taken away (R-NEW-sharingcut). */
  const CUT = 'Everybody’s connection drops for a moment, also the connections of other people. Their computers connect again by themselves, but a copy that runs now can stop.';
  /** The same, when it is not known whether people open the folder. */
  const PERHAPS_CUT = `If people open this folder from other computers, ${CUT[0].toLowerCase()}${CUT.slice(1)}`;
  const NETWORK_WARNING = 'Choose only the network of your own home. Do not choose a network that other people use too, such as one in a café, a hotel or an office: everybody there could try to sign in.';
  const BAD_NAME = 'The home network cannot use its name, or another folder has almost the same one. Rename the folder first. Letters, digits, spaces and the signs - _ . \' ( ) & ! @ ~ can be used.';
  const PASSWORD_LENGTH = 'Type a password of 12 to 128 characters.';

  /** Why the server would refuse this password for its form, or ''. Only the server knows which ones are easy to guess. */
  function refusal(password) {
    const {length} = [...password];
    if (length < 12 || length > 128) return PASSWORD_LENGTH;
    return /\p{Cc}/u.test(password) ? 'A password cannot have a tab or a line break in it.' : '';
  }

  /** Why nobody can open this folder at the moment, whoever has a right to it, or ''. */
  function closed(folder) {
    if (folder?.state === 'removed') return 'It is in Removed, so nobody can open it.';
    return folder?.state === 'bad_name' ? 'Nobody can open it, because the home network cannot use its name.' : '';
  }

  /** The folders of a person, one line for each right, and one for each folder that is closed. */
  function rights(person, folders) {
    const known = person.folders.map(({id, right}) => ({right, folder: folders.find(folder => folder.id === id)})).filter(({folder}) => folder);
    const names = right => known.filter(entry => entry.right === right).map(({folder}) => quoted(folder.name)).join(', ');
    const lines = [['write', 'Can change'], ['read', 'Can open']].filter(([right]) => names(right)).map(([right, word]) => `${word}: ${names(right)}`);
    const shut = known.filter(({folder}) => closed(folder)).map(({folder}) => `${quoted(folder.name)}: ${closed(folder)}`);
    return lines.length ? [...lines, ...shut] : ['Cannot open a folder yet.'];
  }

  return {BAD_NAME, CUT, NETWORK_WARNING, PERHAPS_CUT, RIGHTS, closed, isShut, kindOf, quoted, refusal, rights, several, titled, visible};
})();
