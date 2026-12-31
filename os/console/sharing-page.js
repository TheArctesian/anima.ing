/* The Sharing page as markup, and who can open one folder. It gets the reading and holds no state. */
window.AnimaSharingPage = (() => {
  const {action, html, linkRow, notice, row, section, trusted} = AnimaParts;
  const {button, told, top} = AnimaFolderPage;
  const words = AnimaSharingWords;
  const {visible} = words;
  const CHOOSE = 'sharing-network-choose';
  const dot = tone => trusted(`<span class="dot tone-${tone}" aria-hidden="true"></span>`);
  const choose = (label, tone = 'default') => action({label, action: CHOOSE, glyph: 'network-3', tone});
  const add = tone => action({label: 'Add a person', action: 'sharing-person-new', glyph: 'add', tone});

  /** The one button that is the next step of a state. */
  function step({state, people}, can) {
    if (state === 'off') return !people.length && can('sharing-person-add') ? add('primary') : '';
    if (!can('sharing-network-set')) return '';
    return state === 'no_network' ? choose('Choose the home network', 'primary') : state === 'away' ? choose('Choose another network') : '';
  }

  function stateCard(value, can) {
    const [title, tone] = words.titled(value.state);
    return html`<div class="card backup-state" data-sharing-state="${value.state}"><div><strong>${dot(tone)}${title}</strong><p>${value.words}</p></div>${step(value, can)}</div>`;
  }

  function people(value, can) {
    if (!value.people.length) return html`<div class="card" data-no-people><strong>No people yet</strong><p>Each person has a name and a password of their own, and opens only the folders that you choose.</p></div>`;
    const change = (person, label, name, op, tone, told) => can(op) ? button(label, name, person.id, tone, {}, told) : '';
    const rows = value.people.map(person => {
      const name = visible(person.name);
      return row({title: name, details: words.rights(person, value.folders), attributes: {'data-person': person.id}, actions: html`${
        change(person, 'Folders', 'sharing-folders', 'sharing-folders-set', 'default', `Change the folders of ${name}`)}${
        change(person, 'New password', 'sharing-password', 'sharing-password-set', 'default', `Give ${name} a new password`)}${
        change(person, 'Remove', 'sharing-person-remove', 'sharing-person-remove', 'danger', `Remove ${name}`)}`});
    });
    return html`<div class="card sharing-people">${rows}</div>`;
  }

  function unusable({folders}) {
    const names = folders.filter(folder => folder.state === 'bad_name').map(folder => words.quoted(folder.name));
    return names.length ? section({title: 'Folders that cannot be shared', attributes: {'data-bad-names': true}, children: html`<div class="card"><p class="sharing-names">${names.join(', ')}</p><p class="hint">${words.BAD_NAME}</p></div>`}) : '';
  }

  const facts = list => html`<dl class="placed">${list.map(([name, value]) => html`<div><dt>${name}</dt><dd>${value}</dd></div>`)}</dl>`;
  /** The home network is chosen, and no network of now is it. */
  const absent = state => state === 'on' ? 'A home network is chosen. Its router did not answer just now, so the addresses are not shown. Refresh the page.'
    : state === 'away' ? 'A home network is chosen, and the server is not on it now.' : 'A home network is chosen. The server is not on it now, or its router did not answer just now.';
  function network(value, can) {
    const here = value.networks.find(entry => entry.home);
    const about = !value.network ? html`<p>${words.isShut(value.state) ? 'No network is chosen, so nobody can connect.' : 'No network is chosen.'}</p>`
      : here ? facts([['Connection', words.kindOf(here)], ['Address of this server', here.address], ['Address of the router', here.routerAddress ?? 'Not known']])
        : html`<p>${absent(value.state)}</p>`;
    // The card of the state has the button already when the network is the next step.
    const next = ['no_network', 'away'].includes(value.state) || !can('sharing-network-set') ? '' : choose(value.network ? 'Choose another network' : 'Choose the home network');
    const stop = value.network && can('sharing-network-clear') ? action({label: 'Stop sharing', action: 'sharing-stop', glyph: null, tone: 'danger'}) : '';
    return section({title: 'Home network', attributes: {'data-home-network': true}, children: html`<div class="card">${about}<div class="actions sharing-actions">${next}${stop}</div></div>`});
  }

  function connect(value) {
    if (value.state !== 'on') return '';
    const address = value.networks.find(entry => entry.home)?.address;
    const way = (system, where, typed) => html`<div><dt>${system}</dt><dd>${where} <code>${typed}</code></dd></div>`;
    return section({title: 'How to connect', attributes: {'data-connect': true}, children: address ? html`<div class="card"><p>On a computer at home:</p><dl class="sharing-ways">${
      way('Mac', 'In Finder, choose Go, then Connect to Server, and type', `smb://${address}`)}${
      way('Windows', 'In File Explorer, click the address bar and type', `\\\\${address}`)}${
      way('Linux', 'In the file manager, choose the place to type an address, and type', `smb://${address}/`)}</dl><p class="hint">Then sign in with the name and the password of the person. The router can give the server another address. If it does, look here again.</p></div>`
      : html`<div class="card"><p>The address of this server is not known at the moment. Refresh the page.</p></div>`});
  }

  const stale = readAt => notice({tone: 'warning', live: true, title: `The last check failed. What you see is from ${readAt.toLocaleTimeString([], {timeStyle: 'short'})}.`});

  function page(view) {
    const {value, can, failed, readAt, loading, problem} = view;
    const refresh = action({label: 'Refresh', action: 'folders-refresh', glyph: 'renew', busy: loading});
    if (!value) return html`${top({title: 'Sharing', back: true, actions: refresh})}${failed
      ? notice({tone: 'warning', live: true, title: 'Sharing could not be read.', line: problem}) : html`<p role="status">Reading who can open the folders…</p>`}`;
    return html`${top({title: 'Sharing', back: true, actions: html`${value.people.length && can('sharing-person-add') ? add('primary') : ''}${refresh}`})}${told(view.told)}${failed ? stale(readAt) : ''}${
      stateCard(value, can)}<div class="home-grid backup-grid"><div class="home-main">${
      section({title: 'People', children: people(value, can)})}${unusable(value)}${connect(value)}</div><div class="home-side">${network(value, can)}</div></div>`;
  }

  /** The way to the page, from the list of the folders. */
  const link = value => section({title: 'Other computers at home', children: html`<div class="card">${linkRow({glyph: 'user-avatar', title: 'Sharing',
    detail: value ? words.titled(value.state)[0] : 'Who can open these folders', data: {action: 'sharing-open'}})}</div>`});

  /** Who can open one folder. */
  function access({value, failed, readAt, problem}, id) {
    const folder = value?.folders.find(entry => entry.id === id);
    const holders = (value?.people ?? []).flatMap(person => person.folders.filter(grant => grant.id === id).map(({right}) => ({person, right})));
    const list = holders.map(({person, right}) => row({title: visible(person.name), value: words.RIGHTS[right] ?? 'Access not known'}));
    const shut = words.isShut(value?.state);
    const troubled = title => notice({tone: 'warning', title: `${title}.`, line: shut ? 'Nobody can connect now.' : value.words});
    const state = !value ? html`<p role="status">${failed ? `Who can open this folder could not be read. ${problem}` : 'Reading who can open this folder…'}</p>`
      : !shut && value.state !== 'on' ? troubled(words.titled(value.state)[0])
      : !folder ? html`<p>Sharing does not know this folder yet. Refresh the page.</p>`
        : folder.state === 'bad_name' ? notice({tone: 'warning', title: 'This folder cannot be shared.', line: words.BAD_NAME})
          : shut && holders.length ? troubled(words.titled(value.state)[0]) : '';
    return section({title: 'Who can open it', attributes: {'data-access': true}, children: html`<div class="card">${value && failed ? stale(readAt) : ''}${state}${
      folder && !list.length ? html`<p>${shut || value.state === 'on' ? 'Nobody can open it from another computer.' : 'No person has access to it.'}</p>` : list}${linkRow({glyph: 'user-avatar', title: 'Sharing', detail: 'Change who can open the folders', data: {action: 'sharing-open'}})}</div>`});
  }

  return {page, link, access};
})();
