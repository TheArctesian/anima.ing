import {CUT, act, calls, choose, open, plant, type} from './sharing.mjs';
import {relock, text, visit} from './folders.mjs';
import {looks} from './looks.mjs';

/** Sharing when something fails or comes late: what the page says must be true at that moment, and no answer may be lost. */
const main = text('main');
const dialog = text('.dialog');
const access = text('[data-access]');
const cut = text('[data-folder-cut]');
const card = `document.querySelector('[data-sharing-state]')`;
const closed = `document.querySelector('.overlay').hidden`;
const SILENT = 'Sharing does not answer. Try again in a moment.';
/** The other clicks of the tests wait until nothing is on its way. */
const press = ({js}, selector) => js(`document.querySelector('${selector}').click()`);
/** A request that the server has not answered yet. */
const waits = op => `${calls(op)}.some(call => call.until > performance.now())`;

export async function checkSharingFaults(tools) {
  for (const check of sharingFaults) await check(tools);
  await tools.js(`fixture.useFolders(); fixture.useSharing(); fixture.useBackups('healthy')`);
  await tools.click('nav [data-page=Overview]');
}

async function openFolder({js, until, ...tools}, state, at, code = '') {
  await visit({js, until, ...tools}, 'few', `fixture.useSharing('${state}'); ${code}`);
  await js(`document.querySelector('[data-action=folder-open][data-key="' + fixture.folders.all[${at}].id + '"]').click()`);
  await until(`fixture.pending === 0 && !!document.querySelector('[data-access]')`);
}

/** The connections that are open go on, so no page may say that nobody can connect. */
async function checkStillOpen(tools) {
  const {js, click, assert} = tools;
  for (const state of ['still_open', 'unknown']) {
    await openFolder(tools, state, 1);
    await assert(`${access}.includes(fixture.sharingWords.${state}) && ${access}.includes('Anna') && !${access}.includes('Nobody can')`, `The page of a folder never says that nobody can connect: ${state}`);
    await openFolder(tools, state, 2, `fixture.folders.all[2].name = 'Papers #1'`);
    await assert(`${access}.includes(fixture.sharingWords.${state}) && ${access}.includes('No person has access to it.') && !${access}.includes('Nobody can')`, `Also not for a folder that nobody may open: ${state}`);
    await open(tools, state, 'fixture.sharing.network = null');
    await assert(`${main}.includes('No network is chosen.') && !${main}.includes('nobody can connect')`, `Also not without a network: ${state}`);
  }
  await open(tools, 'on', `fixture.sharing.broken = 'still_open'`);
  await act(tools, 'Anna', 'sharing-person-remove');
  await type(tools, 'confirm', 'Anna');
  await click('#sharing-remove-form [type=submit]');
  await assert(`${dialog}.includes(fixture.sharingOpen.saved) && ${card}.dataset.sharingState === 'still_open' && !${text('.sharing-people')}.includes('Anna')`, 'The person is removed, and the server asks for a restart');
  await click('#sharing-remove-form [type=submit]');
  await assert(`${dialog}.includes('This person is not in the list any more, but the server could not end the open connections. Restart the server')`, 'A second try still asks for a restart');
  await looks(tools, 'sharing-still-open');
  await click('.dialog [data-action=close]');
  await click('main [data-action=sharing-person-new]');
  await type(tools, 'name', 'Zoë');
  await click('#sharing-add-form [type=submit]');
  await assert(`${dialog}.includes(fixture.sharingOpen.add) && !${dialog}.includes('saved') && !${text('.sharing-people')}.includes('Zoë')`, 'A new person who had to wait is never called saved');
  await click('.dialog [data-action=close]');
}

async function checkUnknownFolder(tools) {
  const {js, click, assert} = tools;
  const fails = `fixture.failSharing = {'sharing-list': '${SILENT}'}`;
  const warns = async (says, message) => {
    for (const action of ['folder-rename', 'folder-remove']) {
      await click(`main [data-action=${action}]`);
      await assert(`${cut}.startsWith('${says}') && ${cut}.includes('${CUT}')`, `${message}: ${action}`);
      await click('.dialog [data-action=close]');
    }
  };
  await openFolder(tools, 'on', 1);
  await js(fails);
  await click('main [data-action=folders-refresh]');
  await assert(`${access}.includes('The last check failed. What you see is from ') && ${access}.includes('Anna')`, 'Who can open a folder says when that is from before');
  await warns('People can open this folder from other computers.', 'People who could open it can still do so');
  await openFolder(tools, 'on', 2, fails);
  await warns('If people open this folder from other computers, everybody’s', 'Nobody could open it, and that can have changed');
  await relock(tools);
  await js(`document.querySelector('[data-action=folder-open][data-key="' + fixture.folders.all[1].id + '"]').click()`);
  await assert(`${access}.includes('could not be read')`, 'Without an answer the page of a folder says so');
  await warns('If people open this folder from other computers, everybody’s', 'What is not known is not taken for no');
}

/** A dialog that opens on another page has controls that do nothing there. */
async function checkLeft(tools) {
  const {js, assert, until} = tools;
  for (const [action, leave] of [['sharing-person-new', 'nav [data-page=Overview]'], ['sharing-password', 'main [data-action=folder-home]']]) {
    await open(tools, 'on', `fixture.sharingDelays = {'sharing-suggest-password': 800}`);
    await press(tools, `main [data-action=${action}]`);
    await assert(waits('sharing-suggest-password'), 'The suggestion is on its way');
    await press(tools, leave);
    await until(`!${waits('sharing-suggest-password')} && fixture.pending === 0`);
    await js('new Promise(done => setTimeout(done, 100))');
    await assert(`${text('main h1')} !== 'Sharing' && fixture.pending === 0`, 'The page is another one');
    if (!await js(closed)) throw Error(`A password dialog opened after its page was left: ${action}`);
  }
}

async function checkLookAgain(tools) {
  const {js, click, assert, until} = tools;
  const form = '#sharing-network-form';
  const start = async code => {
    await open(tools, 'no_network');
    await click('main [data-action=sharing-network-choose]');
    await js(`document.querySelector('.dialog [name=network]').click(); fixture.sharing.calls = []; ${code}`);
    await press(tools, '.dialog [data-action=sharing-networks-again]');
    await assert(waits('sharing-list'), 'The networks are on their way');
  };
  for (const [list, set, order] of [[800, 1600, 'before'], [1200, 100, 'after']]) {
    await start(`fixture.sharing.networks[0].router = 'aa:bb:cc:00:00:77'; fixture.sharingDelays = {'sharing-list': ${list}, 'sharing-network-set': ${set}}`);
    await press(tools, `${form} [type=submit]`);
    await until(`${calls('sharing-network-set')}.length === 1 && fixture.pending === 0`);
    await js('new Promise(done => setTimeout(done, 100))');
    await assert(`fixture.pending === 0 && ${calls('sharing-network-set')}.length === 1 && ${dialog}.includes('The server is not on this network any more.')`, `The answer is shown when the networks come ${order} it`);
    await click('.dialog [data-action=close]');
  }
  // Only while an update is on its way the console takes a click during a change.
  const updates = async code => { await js(code); await click('nav [data-page=Overview]'); await click('nav [data-page=Settings]'); await click('main [data-page=Updates]'); await until('fixture.pending === 0'); };
  await updates(`fixture.updateState = {phase: 'idle', operation: {phase: 'downloading', bytes: 1, totalBytes: 9}}`);
  await open(tools, 'no_network', `fixture.sharingDelays = {'sharing-network-set': 1000}`);
  await click('main [data-action=sharing-network-choose]');
  await js(`document.querySelector('.dialog [name=network]').click(); fixture.sharing.networks[0].router = 'aa:bb:cc:00:00:77'`);
  await press(tools, `${form} [type=submit]`);
  await press(tools, '.dialog [data-action=sharing-networks-again]');
  await assert(`fixture.pending === 0 && ${dialog}.includes('The server is not on this network any more.')`, 'A new look during the change does not hide its answer');
  await click('.dialog [data-action=close]');
  await updates('delete fixture.updateState');
  await start(`fixture.sharingDelays = {'sharing-list': 800}; fixture.failSharing = {'sharing-list': '${SILENT}'}`);
  await assert(`${dialog}.includes('The networks could not be read, so these are the ones from before. ${SILENT}') && !!document.querySelector('${form}')`, 'Networks that could not be read again are told as old');
  await click('.dialog [data-action=close]');
}

async function checkSilentRouter(tools) {
  const {click, assert} = tools;
  const home = text('[data-home-network]');
  await open(tools, 'on', 'fixture.sharing.silent = true');
  await assert(`${card}.dataset.sharingState === 'on' && ${home}.includes('Its router did not answer just now') && !${home}.includes('not on it')`, 'One silent moment of the router does not take the server off its network');
  await looks(tools, 'sharing-silent-router');
  await open(tools, 'away');
  await assert(`${home}.includes('the server is not on it now')`, 'Another network is told as such');
  await click('main [data-action=folder-home]');
}

async function checkNobodyComesBack(tools) {
  const {js, click, assert} = tools;
  const after = text('[data-people-after]');
  for (const [folder, message] of [['null', 'no folder came back'], ['{id: fixture.folders.all[2].id, name: "Papers #1"}', 'the only folder has a name that cannot be shared']]) {
    await js(`fixture.useFolders(); fixture.folders.all[2].name = 'Papers #1'; fixture.useSharing('on'); fixture.sharing.people = []; fixture.useBackups('healthy');
      fixture.backups.copies.copies.push({...fixture.backups.copies.copies[0], copy: '${'7b'.repeat(32)}', thing: 'server', name: null}); fixture.backups.people.people[0].folders[0].folder = ${folder}`);
    await click('nav [data-page=Overview]');
    await click('nav [data-page=Backups]');
    await click('main [data-action=backup-restore]');
    await click('[data-restore-thing=server] [data-action=backup-restore-thing]');
    await click('.dialog [data-action=backup-restore-copy]');
    await click('.dialog [data-action=backup-people]');
    await assert(`${after}.includes('Nobody has a folder here that can be shared yet.') && !${after}.includes('at once')`, `Sharing does not start when ${message}`);
    await click('.dialog [data-action=close]');
  }
}

export const sharingFaults = [checkStillOpen, checkUnknownFolder, checkLeft, checkLookAgain, checkSilentRouter, checkNobodyComesBack];
