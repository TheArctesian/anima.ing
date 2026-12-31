import {readFileSync} from 'node:fs';
import {resolve} from 'node:path';
import {keyboard} from './backups.mjs';
import {text, relock, unlock, visit} from './folders.mjs';
import {FITS, looks} from './looks.mjs';

/** Sharing on the home network, who can open one folder, and the people in a copy of the server. */
const main = text('main');
const dialog = text('.dialog');
const told = text('[data-folder-told]');
const card = `document.querySelector('[data-sharing-state]')`;
const closed = `document.querySelector('.overlay').hidden`;
export const calls = op => `fixture.sharing.calls.filter(call => call.op === '${op}')`;
const last = op => `${calls(op)}.at(-1)?.args`;
const HOSTILE = '<img data-untrusted-person src=x onerror=alert(1)>';
const SUGGESTED = 'k7mw-9hqx-t3ra-vd5n';
const OWN = 'seven old boats at sea';
export const CUT = 'connection drops for a moment';
export const plant = password => `fixture.sharing.passwordCodes = ${JSON.stringify([...password].map(letter => letter.charCodeAt(0)))}`;

export async function checkSharing(tools) {
  const {js, click, assert, cmd} = tools;
  await cmd('Emulation.setDeviceMetricsOverride', {width: 1280, height: 800, deviceScaleFactor: 1, mobile: false});
  for (const check of sharingChecks) await check(tools);
  await js(`fixture.useFolders(); fixture.useSharing(); fixture.useBackups('healthy')`);
  await click('nav [data-page=Overview]');
  await assert('fixture.pending === 0', 'Sharing leaves nothing behind');
}

export async function open(tools, state = 'on', code = '') {
  await visit(tools, 'few', `fixture.useSharing('${state}'); ${plant(SUGGESTED)}; ${code}`);
  await tools.click('main [data-action=sharing-open]');
  await tools.until(`${text('main h1')} === 'Sharing' && !!${card}`);
}
/** As a person types: what is there goes, and the page hears of it. */
export const type = ({js}, field, value) => js(`{ const input = document.querySelector('.dialog [name=${field}]'); input.focus(); input.value = ${JSON.stringify(value)}; input.dispatchEvent(new Event('input', {bubbles: true})); }`);
export const choose = ({js}, name, right) => js(`{ const field = [...document.querySelectorAll('.sharing-folder')].find(row => row.querySelector('span').firstChild.textContent === ${JSON.stringify(name)}).querySelector('select');
  field.value = '${right}'; for (const kind of ['input', 'change']) field.dispatchEvent(new Event(kind, {bubbles: true})); }`);
const person = (name, action) => `[data-person="' + fixture.sharing.people.find(person => person.name === ${JSON.stringify(name)}).id + '"] [data-action=${action}]`;
export const act = ({js}, name, action) => js(`{ const button = document.querySelector('${person(name, action)}'); button.focus(); button.click(); }`);

async function checkWords({js, assert}) {
  const sources = ['sharing/words.rs', 'folders/words.rs', 'sharing.rs'].map(name => readFileSync(resolve(import.meta.dir, '../../../crates/anima-os-session/src/linux', name), 'utf8')).join('\n');
  for (const sentence of await js('Object.values({...fixture.sharingWords, ...fixture.sharingOpen})')) if (!sources.includes(`"${sentence}"`)) throw Error(`The session does not say: ${sentence}`);
  const page = readFileSync(resolve(import.meta.dir, '../../console/sharing.js'), 'utf8') + readFileSync(resolve(import.meta.dir, '../../console/folders.js'), 'utf8');
  for (const [, sentence] of page.matchAll(/'((?:This version of Anima OS cannot share|The change is saved)[^']+)'/g)) if (!sources.includes(`"${sentence}"`)) throw Error(`The page waits for a sentence that the session does not say: ${sentence}`);
  await assert(`fixture.sharingOperations.every(op => Object.hasOwn(fixture.operations, op))`, 'The session publishes each operation of sharing');
}

async function checkStates(tools) {
  const {js, click, assert} = tools;
  for (const [state, title, next] of [['none', 'Nobody can open a folder yet', 'sharing-person-new'], ['off', 'Nobody can open a folder yet', null], ['no_network', 'No home network is chosen', 'sharing-network-choose'],
    ['away', 'The server is not on your home network', 'sharing-network-choose'], ['on', 'Sharing is on', null], ['failed', 'Sharing could not start', null], ['still_open', 'Open connections could not be ended', null], ['unknown', 'The state of sharing is not known', null]]) {
    await open(tools, state);
    await assert(`${card}.querySelector('strong').textContent === '${title}' && ${card}.querySelector('p').textContent === fixture.sharingWords['${state === 'none' ? 'off' : state}']`, `${state} says what it means and what to do`);
    await assert(`(${card}.querySelector('button')?.dataset.action ?? null) === ${JSON.stringify(next)}`, `${state} has its next step`);
    await assert(`!!document.querySelector('[data-connect]') === ${state === 'on'}`, `How to connect is there only when sharing is on, and this is ${state}`);
    await assert(`document.querySelectorAll('main [data-action=${next ?? 'sharing-network-choose'}]').length === 1`, `${state} offers one thing one time`);
    await assert(`!/undefined|null|NaN/.test(${main})`, `${state} has no empty value`);
    await looks(tools, `sharing-${state}`);
  }
  await open(tools, 'on');
  await assert(`${text('[data-connect]')}.includes('smb://192.168.1.10') && ${text('[data-connect]')}.includes('\\\\\\\\192.168.1.10') && ${text('[data-connect]')}.includes('Finder') && ${text('[data-connect]')}.includes('Linux')`, 'Each system has the address to type');
  await js(`fixture.failSharing = {'sharing-list': 'Sharing does not answer. Try again in a moment.'}`);
  await click('main [data-action=folders-refresh]');
  await assert(`${main}.includes('The last check failed. What you see is from ') && ${card}.dataset.sharingState === 'on'`, 'A failed read keeps the last state and says so');
  await relock(tools);
  await click('main [data-action=sharing-open]');
  await assert(`${main}.includes('Sharing could not be read. Sharing does not answer.') && !${card} && !${main}.includes('No people yet')`, 'Without any answer the page never looks empty');
  await js(`delete fixture.failSharing; window.kinds = {...fixture.operations}; for (const op of fixture.sharingOperations) delete fixture.operations[op]; fixture.sharing.calls = []`);
  await relock(tools);
  await assert(`!document.querySelector('main [data-action=sharing-open]') && !fixture.sharing.calls.length && document.querySelectorAll('.folder-row').length === 3`, 'An older system offers no sharing and is asked for nothing');
  await js('fixture.operations = kinds');
  await relock(tools);
}

async function checkPeople(tools) {
  const {js, click, assert} = tools;
  await open(tools, 'on', `fixture.folders.all[1].name = 'Films: old'; fixture.sharing.people[1].name = ${JSON.stringify(HOSTILE)}; fixture.folders.all[2].name = 'a\\u202egpj.exe'`);
  await assert(`${main}.includes('Can change: “Family photos”') && ${main}.includes('Can open: “Films: old”') && ${main}.includes('“Films: old”: Nobody can open it, because the home network cannot use its name.')`, 'Each person has the rights, and a folder that is closed says why');
  await assert(`!document.querySelector('[data-untrusted-person]') && ${main}.includes(${JSON.stringify(HOSTILE)})`, 'The name of a person is text');
  await assert(`${text('[data-bad-names]')}.includes('“Films: old”') && ${text('[data-bad-names]')}.includes('Rename the folder first') && !${main}.includes('\\u202e') && ${text('[data-bad-names]')}.includes('\\\\u{202e}')`, 'Folders that cannot be shared are named, and a sign that turns the text is written out');
  await act(tools, HOSTILE, 'sharing-person-remove');
  await assert(`!document.querySelector('[data-untrusted-person]') && ${dialog}.includes(${JSON.stringify(HOSTILE)}) && ${dialog}.includes('${CUT}')`, 'It is text in a dialog too, and removing says that connections drop');
  await js(`document.querySelector('.dialog [name=confirm]').required = false`);
  await click('#sharing-remove-form [type=submit]');
  await assert(`${dialog}.includes('This is not the name.') && !${calls('sharing-person-remove')}.length`, 'Nothing is sent without the name');
  await type(tools, 'confirm', HOSTILE);
  await click('#sharing-remove-form [type=submit]');
  await assert(`${closed} && ${last('sharing-person-remove')}.confirmed === true && fixture.sharing.people.length === 1 && !document.querySelector('[data-untrusted-person]') && ${told}.includes('is removed.')`, 'The person is removed, and the message is text');
}

async function checkAdd(tools) {
  const {js, click, assert, until} = tools;
  await open(tools, 'none');
  await click('main [data-action=sharing-person-new]');
  await assert(`${text('.sharing-secret')} === '${SUGGESTED}' && document.querySelector('.dialog [name=password]').disabled && document.querySelector('[data-sharing-typed]').hidden && ${dialog}.includes('Write it down now, with the hyphens.')`, 'A suggested password is there first, to write down');
  await looks(tools, 'sharing-add');
  await type(tools, 'name', '  ');
  await click('#sharing-add-form [type=submit]');
  await assert(`${dialog}.includes('Type a name.') && !${calls('sharing-person-add')}.length`, 'A person needs a name');
  await type(tools, 'name', ' Zoë ');
  await choose(tools, 'Films', 'read');
  await js(`fixture.lateSharing = {'sharing-person-add': 'This takes longer than expected and may still finish. Look at the list before you try again.'}`);
  await click('#sharing-add-form [type=submit]');
  await assert(`${dialog}.includes('may still finish') && document.querySelector('.dialog [name=name]').value === ' Zoë ' && ${text('.sharing-secret')} === '${SUGGESTED}'`, 'After a late answer the form is as it was');
  await assert(`fixture.pending === 0 && ${main}.includes('Zoë')`, 'And the page behind it was read again');
  await js('delete fixture.lateSharing');
  await click('#sharing-add-form [type=submit]');
  await assert(`${closed} && ${calls('sharing-person-add')}.length === 2 && ${calls('sharing-person-add')}[0].args.requestId === ${calls('sharing-person-add')}[1].args.requestId && fixture.sharing.people.length === 1`, 'The second try is the same request, so there is one person');
  await assert(`fixture.sharing.matched[0] === true && ${last('sharing-person-add')}.name === 'Zoë' && ${last('sharing-person-add')}.folders.length === 1 && ${last('sharing-person-add')}.folders[0].right === 'read'`, 'The suggested password goes with its hyphens, with the folder that was chosen');
  await assert(`${told} === '“Zoë” is added. ' + fixture.sharingWords.no_network && ${card}.dataset.sharingState === 'no_network'`, 'The person is saved, and the page says that nobody can connect yet');
  await assert(`!document.documentElement.outerHTML.includes('${SUGGESTED}')`, 'The password is gone from the page');

  await js(plant(OWN));
  await click('main [data-action=sharing-person-new]');
  await js(`document.querySelector('[data-sharing-own]').click()`);
  await assert(`!document.querySelector('[data-sharing-typed]').hidden && document.querySelector('[data-sharing-suggested]').hidden && document.activeElement.name === 'password' && document.activeElement.type === 'password'`, 'A password of one’s own is hidden while it is typed');
  await type(tools, 'name', 'zoë');
  for (const [wrong, says] of [['short', 'Type a password of 12 to 128 characters.'], ['a'.repeat(129), 'Type a password of 12 to 128 characters.'], ['twelve\tletters', 'cannot have a tab']]) {
    await type(tools, 'password', wrong);
    await click('#sharing-add-form [type=submit]');
    await assert(`${dialog}.includes('${says}') && document.activeElement.name === 'password' && ${calls('sharing-person-add')}.length === 2`, `A password that is not possible is told before it is sent: ${says}`);
  }
  await type(tools, 'password', OWN);
  await click('#sharing-add-form [type=submit]');
  await assert(`${dialog}.includes('Another person already has this name.') && document.querySelector('.dialog [name=password]').value.length === ${OWN.length}`, 'A refused name keeps the form');
  await type(tools, 'name', 'Max');
  await click('#sharing-add-form [type=submit]');
  await assert(`${closed} && fixture.sharing.matched.at(-1) === true && fixture.sharing.people.length === 2 && ${last('sharing-person-add')}.requestId !== ${calls('sharing-person-add')}[2].args.requestId`, 'Another name is another request');
  await until('fixture.pending === 0');
  await assert(`!document.documentElement.outerHTML.includes('${OWN}') && !JSON.stringify([{...localStorage}, {...sessionStorage}, fixture.sharing, fixture.calls]).includes('${OWN}')`, 'No password stays in the page or in what it keeps');

  await js(`fixture.failSharing = {'sharing-suggest-password': 'Sharing does not answer. Try again in a moment.'}`);
  await click('main [data-action=sharing-person-new]');
  await assert(`!document.querySelector('.sharing-secret') && !document.querySelector('.dialog [name=password]').disabled`, 'Without a suggestion a person types one');
  await click('.dialog [data-action=close]');
}

async function checkRights(tools) {
  const {js, click, assert} = tools;
  await open(tools, 'on', `fixture.folders.all[2].name = 'Papers; new'`);
  await act(tools, 'Anna', 'sharing-folders');
  const cut = text('[data-sharing-cut]');
  await assert(`${dialog}.includes('It cannot be shared, because the home network cannot use its name.') && document.querySelectorAll('.sharing-folder select:disabled').length === 1 && !${dialog}.includes('Old scans')`, 'A folder whose name cannot be shared says so and cannot be chosen, and one in Removed is not there');
  await assert(`${cut} === ''`, 'Nothing is taken away yet');
  await choose(tools, 'Films', 'write');
  await assert(`${cut} === ''`, 'More access drops no connection');
  await choose(tools, 'Family photos', 'read');
  await assert(`${cut}.includes('${CUT}') && !${calls('sharing-folders-set')}.length`, 'Less access says that connections drop, before anything is sent');
  await looks(tools, 'sharing-folders');
  await choose(tools, 'Family photos', 'write');
  await assert(`${cut} === ''`, 'The warning goes with its reason');
  await choose(tools, 'Family photos', '');
  await js(`fixture.sharingDelays = {'sharing-folders-set': 300}`);
  for (let turn = 0; turn < 2; turn++) await js(`document.querySelector('#sharing-folders-form [type=submit]').click()`);
  await assert(`${closed} && ${calls('sharing-folders-set')}.length === 1 && ${last('sharing-folders-set')}.folders.length === 1 && ${last('sharing-folders-set')}.folders[0].right === 'write'`, 'Two clicks are one change, with the whole list');
  await js('delete fixture.sharingDelays');
  await act(tools, 'Ben', 'sharing-password');
  await assert(`${dialog}.includes('${CUT}') && ${dialog}.includes('Ben') && ${text('.sharing-secret')} === '${SUGGESTED}'`, 'A new password says that connections drop');
  await js(`fixture.sharing.broken = 'still_open'`);
  await click('#sharing-password-form [type=submit]');
  await assert(`${dialog}.includes(fixture.sharingOpen.saved) && ${card}.dataset.sharingState === 'still_open' && ${card}.textContent.includes('Restart the server') && !${main}.includes('obody can connect')`, 'Connections that did not end ask for a restart, in the dialog and on the page behind it');
  await js('fixture.sharing.broken = null');
  await click('#sharing-password-form [type=submit]');
  await assert(`${closed} && ${told} === '“Ben” has a new password.' && document.activeElement.dataset.action === 'sharing-password'`, 'The password is changed, and the focus is where it was');
  await act(tools, 'Ben', 'sharing-folders');
  await js(`fixture.sharing.people = fixture.sharing.people.filter(person => person.name !== 'Ben')`);
  await click('#sharing-folders-form [type=submit]');
  await assert(`${dialog}.includes('This person or folder is no longer there.')`, 'A person who is gone is told');
  await click('.dialog [data-action=close]');
  await assert(`!${text('.sharing-people')}.includes('Ben')`, 'And the list behind is read again');
}

async function checkNetwork(tools) {
  const {js, click, assert} = tools;
  await open(tools, 'no_network', `fixture.sharing.networks.push({interface: 'enp2s0', kind: 'cable', address: '172.16.0.2', routerAddress: '172.16.0.1', router: null})`);
  await click('main [data-action=sharing-network-choose]');
  await assert(`${dialog}.includes('Choose only the network of your own home.') && ${dialog}.includes('Cable') && ${dialog}.includes('Wi-Fi') && ${dialog}.includes('192.168.1.10') && ${dialog}.includes('10.0.4.7')`, 'Each network has its kind and address, with a warning');
  await assert(`document.querySelectorAll('.dialog [name=network]').length === 3 && document.querySelectorAll('.dialog [name=network]:disabled').length === 1 && !document.querySelector('.dialog [name=network]:checked') && ${dialog}.includes('The router does not answer')`, 'None is chosen by itself, and one without its router cannot be');
  await looks(tools, 'sharing-network');
  await js(`document.querySelector('.dialog [name=network]').required = false; document.querySelectorAll('.dialog [name=network]').forEach(field => { field.required = false; })`);
  await click('#sharing-network-form [type=submit]');
  await assert(`${dialog}.includes('Choose a network.') && !${calls('sharing-network-set')}.length`, 'Nothing is sent without a choice');
  await js(`document.querySelector('.dialog [name=network]').click(); fixture.sharing.networks[0].router = 'aa:bb:cc:00:00:77'`);
  await click('#sharing-network-form [type=submit]');
  await assert(`${dialog}.includes('The server is not on this network any more.')`, 'A network that changed since is refused');
  await click('.dialog [data-action=sharing-networks-again]');
  await js(`document.querySelector('.dialog [name=network]').click()`);
  await click('#sharing-network-form [type=submit]');
  await assert(`${closed} && ${last('sharing-network-set')}.network.router === 'aa:bb:cc:00:00:77' && ${card}.dataset.sharingState === 'on' && ${told} === 'The home network is chosen.' && !!document.querySelector('[data-connect]')`, 'Sharing starts, and the page says how to connect');
  await click('main [data-action=sharing-stop]');
  await assert(`${dialog}.includes('Each connection ends') && ${dialog}.includes('The people, their passwords and their folders stay.')`, 'Stopping says what stays');
  await click('#sharing-stop-form [type=submit]');
  await assert(`${closed} && ${calls('sharing-network-clear')}.length === 1 && ${card}.dataset.sharingState === 'no_network' && !document.querySelector('[data-connect]')`, 'Sharing ends, and the way to connect goes');
  await open(tools, 'no_network', 'fixture.sharing.networks = []');
  await click('main [data-action=sharing-network-choose]');
  await assert(`${dialog}.includes('The server is on no network that can be used.') && !document.querySelector('#sharing-network-form')`, 'Without a network there is nothing to choose');
  await click('.dialog [data-action=close]');
}

async function checkFolder(tools) {
  const {js, click, assert, until} = tools;
  const access = text('[data-access]');
  const show = async (state, at, code = '') => {
    await visit(tools, 'few', `fixture.useSharing('${state}'); ${code}`);
    await js(`document.querySelector('[data-action=folder-open][data-key="' + fixture.folders.all[${at}].id + '"]').click()`);
    await until(`fixture.pending === 0 && !!document.querySelector('[data-access]')`);
  };
  await show('on', 1);
  await assert(`${access}.includes('Anna') && ${access}.includes('Ben') && ${access}.includes('can open') && !${access}.includes('Nobody can connect')`, 'The page of a folder says who can open it');
  await looks(tools, 'sharing-folder');
  await click('main [data-action=folder-rename]');
  await assert(`${text('[data-folder-cut]')}.includes('${CUT}')`, 'Another name for a folder that people open says that connections drop');
  await click('.dialog [data-action=close]');
  await js(`fixture.failFolders = {'folder-rename': 'The change is saved, but sharing on the home network does not follow it yet. The server tries again by itself, and you can try again too. Until then the list may show the folder as it was before. If this takes more than some minutes, restart the server, so that nobody keeps access.'}; fixture.sharing.calls = []`);
  await click('main [data-action=folder-rename]');
  await click('#folder-rename-form [type=submit]');
  await assert(`${dialog}.includes('restart the server, so that nobody keeps access.') && ${calls('sharing-list')}.length > 0`, 'When sharing could not follow, the page says so and reads again');
  await click('.dialog [data-action=close]');
  await show('no_network', 0);
  await assert(`${access}.includes('Anna') && ${access}.includes('can change') && ${access}.includes('No home network is chosen. Nobody can connect now.')`, 'Rights that do nothing yet say so');
  await show('on', 2);
  await assert(`${access}.includes('Nobody can open it from another computer.')`, 'A folder of nobody says so');
  await click('main [data-action=folder-rename]');
  await assert(`!document.querySelector('[data-folder-cut]')`, 'Its name drops no connection');
  await click('.dialog [data-action=close]');
  await show('on', 2, `fixture.folders.all[2].name = 'Papers #1'`);
  await assert(`${access}.includes('This folder cannot be shared.') && ${access}.includes('Rename the folder first.')`, 'A name that the network cannot use says so');
  await click('[data-access] [data-action=sharing-open]');
  await assert(`${text('main h1')} === 'Sharing' && document.activeElement.matches('h1')`, 'The way to Sharing starts on its title');
  const late = `${calls('sharing-list')}.some(call => call.until > performance.now())`;
  await js(`fixture.useSharing('on'); fixture.sharingDelays = {'sharing-list': 700}`);
  await visit(tools, 'few');
  await js(`document.querySelector('main [data-action=folder-open]').click()`);
  await assert(`${text('main h1')} === 'Family photos' && !!document.querySelector('[data-files] .file-row') && ${late}`, 'A slow router holds nothing back on the page of a folder');
  // The list of now can only fail, so a state on the page would be the one from before the lock.
  await js(`fixture.sharingDelays = {}; fixture.failSharing = {'sharing-list': 'Sharing does not answer. Try again in a moment.'}`);
  await relock({...tools, assert: async () => {}});
  await until(`${closed} && fixture.pending === 0 && !${late}`);
  await js('new Promise(done => setTimeout(done, 100))');
  await assert(`${text('main h1')} === 'Folders' && ${text('main [data-action=sharing-open]')}.includes('Who can open these folders')`, 'A late answer after a lock changes nothing');
  await js('delete fixture.sharingDelays; delete fixture.failSharing');
}

async function checkRestore(tools) {
  const {js, click, assert} = tools;
  const after = text('[data-people-after]');
  const chooseCopy = async () => {
    await click('[data-restore-thing=server] [data-action=backup-restore-thing]');
    await click('.dialog [data-action=backup-restore-copy]');
    await click('.dialog [data-action=backup-people]');
  };
  const look = async (sharing, code = '') => {
    await js(`fixture.useFolders(); fixture.useSharing('${sharing}'); fixture.useBackups('healthy');
      fixture.backups.copies.copies.push({...fixture.backups.copies.copies[0], copy: '${'7b'.repeat(32)}', thing: 'server', name: null}); ${code}`);
    await click('nav [data-page=Overview]');
    await click('nav [data-page=Backups]');
    await click('main [data-action=backup-restore]');
    await chooseCopy();
  };
  const restores = `fixture.backups.calls.filter(call => call.op === 'backup-people-restore')`;
  await look('none');
  await assert(`${dialog}.includes('Anna') && ${dialog}.includes('“Photos” is now “Photos (restored 2026-12-30)”: can change') && ${dialog}.includes('“Films” did not come back, so this person cannot open it.') && ${dialog}.includes('Could open no folder.')`, 'Each person has the rights, with the name of the folder here');
  await assert(`${after} === 'Their passwords stay the same. Sharing stays off until you choose the home network on this server.' && ${dialog}.includes('Some folders did not come back yet.') && !${restores}.length`, 'It says what stays off, and nothing started');
  await looks(tools, 'sharing-restore');
  for (let turn = 0; turn < 2; turn++) await js(`document.querySelector('.dialog [data-action=backup-people-start]')?.click()`);
  await assert(`${dialog}.includes('2 people are back, with the same passwords as before.') && ${dialog}.includes(fixture.sharingWords.no_network) && ${restores}.length === 1`, 'Two clicks bring the people back one time');
  await click('.dialog [data-action=close]');
  await look('no_network', `fixture.sharing.network = {interface: 'enp1s0', router: 'aa:bb:cc:00:00:01'}; fixture.sharing.people = []`);
  await assert(`${after}.includes('so sharing starts at once.') && !${after}.includes('stays off')`, 'With a home network it says that sharing starts at once');
  await click('.dialog [data-action=close]');
  await look('none', `fixture.failSharing = {'sharing-list': 'Sharing does not answer. Try again in a moment.'}`);
  await assert(`${after}.includes('Sharing starts at once if a home network is chosen on this server. If not,')`, 'When that is not known, both cases are told');
  await click('.dialog [data-action=close]');
  // Another operator adds a person between preview and confirmation.
  await look('none');
  await assert(`!!document.querySelector('.dialog [data-action=backup-people-start]') && !${restores}.length`, 'An eligible preview does not start a restore');
  await js('fixture.backups.people.present = 1');
  await click('.dialog [data-action=backup-people-start]');
  await assert(`${text('.dialog [role=alert]')}.includes('This server has people already') &&
    ${dialog}.includes('Look at the people in Folders, under Sharing, before you try again.') &&
    !document.querySelector('.dialog [data-action=backup-people-start]') && !${after}`, 'A refused restore clears the old offer and tells where to check');
  await looks(tools, 'sharing-restore-conflict');
  await click('.dialog [data-action=backup-restore]');
  await chooseCopy();
  await assert(`${dialog}.includes('This server has people already') && !document.querySelector('[data-action=backup-people-start]') && !${after}`, 'A server with people offers no restore');
  await assert(`fixture.backups.calls.filter(call => call.op === 'backup-people').length === 2 &&
    ${restores}.length === 1 && ${restores}[0].args.copy === '${'7b'.repeat(32)}' && fixture.backups.people.present === 1`, 'Back rereads the copy without retrying or replacing the new person');
  await click('.dialog [data-action=close]');
  await look('none', `fixture.backups.people.people[0].name = ${JSON.stringify(HOSTILE)}; fixture.backups.people.people[0].folders[0].name = 'a\\u202eb'; fixture.backups.people.people[0].folders[1].name = null`);
  await assert(`!document.querySelector('[data-untrusted-person]') && ${dialog}.includes(${JSON.stringify(HOSTILE)}) && ${dialog}.includes('\\\\u{202e}') && !${dialog}.includes('\\u202e') && ${dialog}.includes('A folder with no known name did not come back')`, 'Names from a copy are text');
  await click('.dialog [data-action=close]');
  await look('none', `fixture.backups.peopleProblem = 'This copy holds no people of shared folders.'`);
  await assert(`${dialog}.includes('This copy holds no people of shared folders.') && !document.querySelector('[data-action=backup-people-start]') && !!document.querySelector('.dialog [data-action=backup-restore]')`, 'A copy without people says so, with a way back');
  await click('.dialog [data-action=close]');
}

async function checkKeys(tools) {
  const {js, assert, cmd, until, shot} = tools;
  const keys = keyboard(tools);
  await visit(tools, 'few', `fixture.useSharing('on'); ${plant(SUGGESTED)}`);
  await keys.enter('main [data-action=sharing-open]');
  await assert(`document.activeElement.matches('h1') && document.activeElement.textContent === 'Sharing'`, 'With the keyboard the page opens on its title');
  await until('fixture.pending === 0');
  await keys.enter('main [data-action=sharing-person-new]');
  await assert(`document.activeElement.name === 'name'`, 'The dialog starts at the name');
  await keys.type('Kim');
  await keys.reach('.sharing-secret');
  await keys.space('[data-sharing-own]');
  await assert(`document.activeElement.name === 'password'`, 'Then the field for a password has the focus');
  await keys.escape();
  await assert(`${closed} && document.activeElement.dataset.action === 'sharing-person-new' && !document.documentElement.outerHTML.includes('${SUGGESTED}')`, 'Escape closes it, the focus goes back and the password is gone');
  await keys.enter('[data-action=folder-home]');
  await assert(`document.activeElement.dataset.action === 'sharing-open'`, 'The way back ends on the link to Sharing');
  const long = 'W'.repeat(32);
  await open(tools, 'on', `fixture.sharing.people[0].name = '${long}'; fixture.folders.all[0].name = '${'Holiday-photos-'.repeat(4)}'`);
  for (const width of [1280, 640, 390, 320]) {
    await cmd('Emulation.setDeviceMetricsOverride', {width, height: 800, deviceScaleFactor: 1, mobile: false});
    await assert(FITS, `Long names fit ${width} pixels`);
  }
  await shot('sharing-long-320');
  for (const action of ['sharing-folders', 'sharing-password', 'sharing-person-remove']) {
    await act(tools, long, action);
    await assert(`!${closed} && fixture.pending === 0 && ${FITS}`, `The dialog of ${action} fits 320 pixels`);
    await tools.click('.dialog [data-action=close]');
    await until(closed);
  }
  await js('document.querySelector("main").scrollTop = 0');
  await cmd('Emulation.setDeviceMetricsOverride', {width: 1280, height: 800, deviceScaleFactor: 1, mobile: false});
}

/** Nothing that the page still holds has a password in it, also not its memory. The page gets each one as numbers, so that no code of the test holds it. */
async function checkSecrets(tools) {
  const {js, click, cmd, listen, consoleText, until} = tools;
  const [suggested, typed] = ['p4xe-7nkd-w9gs-c2vh', 'nine green doors by the lake'];
  const clean = (where, content) => { for (const secret of [suggested, typed]) if (content.includes(secret)) throw Error(`The password is still in the ${where}`); };
  const gone = async moment => {
    // The answer that brought the password is over then, also for the timers of the fixture.
    await until('fixture.pending === 0');
    await Bun.sleep(60);
    clean(`page after ${moment}`, await js(`[document.documentElement.outerHTML, ...[...document.querySelectorAll('input')].map(input => input.value), JSON.stringify([{...localStorage}, {...sessionStorage}, fixture.sharing, fixture.calls]), location.href].join('\\n')`));
    const memory = [];
    listen('HeapProfiler.addHeapSnapshotChunk', ({chunk}) => memory.push(chunk));
    await cmd('HeapProfiler.collectGarbage');
    await cmd('HeapProfiler.takeHeapSnapshot', {reportProgress: false});
    if (memory.join('').length < 100_000) throw Error('The memory of the page was not read');
    clean(`console after ${moment}`, consoleText.join('\n'));
    clean(`memory after ${moment}`, memory.join(''));
  };
  const leave = (end, selector) => async () => { await end(selector); await until(closed); };
  /** The dialog is open, so the button of the header takes no click. What is gone must be gone while the console is locked. */
  const locks = lock => async () => {
    if (await js(closed)) throw Error('The console must lock over an open dialog');
    await lock();
    await tools.assert(`!!document.querySelector('.lock-screen #unlock-form') && !document.querySelector('main').firstElementChild`, 'The console is locked');
  };
  const ends = {
    'it is sent': leave(click, '#sharing-add-form [type=submit]'),
    'a cancel': leave(click, '.dialog [data-action=close]'),
    'a lock with the keyboard': locks(() => cmd('Input.dispatchKeyEvent', {type: 'keyDown', key: 'l', code: 'KeyL', modifiers: 3})),
    // The same call as after ten minutes without input, or when a remote viewer leaves (bridge.lock in app.py).
    'a lock by itself': locks(() => js('consoleBridge.lock()')),
  };
  for (const own of [false, true]) for (const [name, end] of Object.entries(ends)) {
    await open(tools, 'on', plant(suggested));
    await click('main [data-action=sharing-person-new]');
    await type(tools, 'name', 'Lee');
    if (own) await js(`document.querySelector('[data-sharing-own]').click(); ${plant(typed)}; { const input = document.querySelector('.dialog [name=password]'); input.value = String.fromCharCode(...fixture.sharing.passwordCodes); input.dispatchEvent(new Event('input', {bubbles: true})); }`);
    const there = await js(`{ const shown = [...(document.querySelector('.dialog [name=password]:enabled')?.value ?? document.querySelector('.sharing-secret').textContent)]; shown.map(letter => letter.charCodeAt(0)).join() === fixture.sharing.passwordCodes.join(); }`);
    if (!there) throw Error('The password was not in the dialog');
    await end();
    if (name === 'it is sent' && !await js('fixture.sharing.matched.at(-1) === true')) throw Error('The password was not sent');
    await gone(name);
    if (!await js(closed)) await unlock(tools);
  }
}

export const sharingChecks = [checkWords, checkStates, checkPeople, checkAdd, checkRights, checkNetwork, checkFolder, checkRestore, checkKeys, checkSecrets];
