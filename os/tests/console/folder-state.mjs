import {readFileSync} from 'node:fs';
import {resolve} from 'node:path';
import {calls, relock, text, unlock, visit} from './folders.mjs';
import {looks} from './looks.mjs';

/** What the server does with the folders by itself: a change that is not finished, the daily restore points, and little space. */
const LATE = 'This takes longer than expected and may still finish. Look at the list before you try again.';
const BUSY = 'The folder service does not answer yet. It may still be busy with a change. Try again in a moment.';
const main = text('main');
const changing = text('[data-folders-changing]');
const room = text('[data-folders-room]');
const daily = text('[data-daily]');
const points = 'document.querySelectorAll("[data-point]").length';
const GIB = 1024 ** 3;
const source = path => readFileSync(resolve(import.meta.dir, '../../..', path), 'utf8');
const pause = ms => new Promise(done => setTimeout(done, ms));

export const folderStates = [checkNames, checkQuiet, checkRunning, checkLatePoint, checkSaved, checkReadStops, checkDaily, checkRoom, checkThresholds, checkLooks];
export async function checkFolderState(tools) {
  for (const check of folderStates) await check(tools);
  await tools.js('fixture.useFolders()');
  await tools.click('nav [data-page=Overview]');
}

async function openFolder(tools, code = '', at = 0) {
  await visit(tools, 'few', code);
  await tools.js(`document.querySelector('[data-action=folder-open][data-key="' + fixture.folders.all[${at}].id + '"]').click()`);
  await tools.until(`fixture.pending === 0 && !!document.querySelector('[data-daily], [data-point]')`);
}
const variants = (code, name) => [...code.match(new RegExp(`pub enum ${name} \\{([^}]+)\\}`))[1].matchAll(/^ {4}([A-Z]\w+),/gm)].map(([, word]) => word.replace(/(?!^)([A-Z])/g, '_$1').toLowerCase());

/** The program, the session, the fixture and the page have the same members, states and sentences. */
async function checkNames({js}) {
  const answer = source('crates/anima-os-folders/src/answer.rs');
  const notes = source('crates/anima-os-folders/src/record/notes.rs');
  const page = source('os/console/folder-state.js');
  const list = `fixture.answerFolders('folders', {}).value`;
  await js('fixture.useFolders()');
  for (const [members, code] of [[['room', 'changeSeconds'], list], [['state', 'since', 'freeBytes', 'lowBelowBytes', 'enoughAboveBytes'], `${list}.room`], [['lastAt', 'missed', 'removedForSpace', 'removedForSpaceAt'], `${list}.folders[0].daily`]]) {
    const own = await js(`Object.keys(${code})`);
    for (const name of members) if (!answer.includes(`"${name}"`) || !own.includes(name)) throw Error(`The program or the fixture has no ${name}`);
  }
  const unknown = [...variants(notes, 'State').filter(state => state !== 'enough'), ...variants(notes, 'Why').filter(code => code !== 'failed')].filter(word => !new RegExp(`^ {4}${word}: `, 'm').test(page));
  if (unknown.length) throw Error(`The page has no words for ${unknown.join(', ')}`);
  const said = ['owner.rs', 'folders/words.rs'].map(name => source(`crates/anima-os-session/src/linux/${name}`)).join('\n');
  const waited = [...source('os/console/folders.js').matchAll(/const (?:LATE|SAVED) = '([^']+)'/g)].map(([, sentence]) => sentence);
  if (waited.length !== 2 || waited.some(sentence => !said.includes(`"${sentence}"`))) throw Error(`The session does not say: ${waited.join(' / ')}`);
}

async function checkQuiet(tools) {
  const {js, assert} = tools;
  const quiet = `!document.querySelector('main .notice, [data-folders-changing], [data-folders-room], [data-missed], [data-point-held]')`;
  await visit(tools, 'few');
  await assert(`${quiet} && ${text('.folder-row .folder-point')} === 'Last restore point: yesterday, 20:00'`, 'When all is well the list says nothing more');
  await openFolder(tools, '', 1);
  await assert(`${quiet} && ${daily} === 'Last daily restore point: yesterday, 04:00.'`, 'The page of a folder has the time of the last daily point');
  await openFolder(tools, '', 2);
  await assert(`${quiet} && ${daily} === 'There is no daily restore point.'`, 'No daily point is no alarm, because they can be switched off');
  await openFolder(tools, 'fixture.folders.oldList = true');
  await assert(`${quiet} && !document.querySelector('[data-daily]') && ${points} === 3`, 'An older system gives none of this, and the page says nothing about it');
  await visit(tools, 'few', `fixture.folders.room = {state: 'a later one', since: null, freeBytes: null, lowBelowBytes: null, enoughAboveBytes: null}; fixture.folders.changeSeconds = 'soon'; fixture.folders.all[0].daily = {lastAt: 'soon', missed: {code: 'constructor', at: 1e300}, removedForSpace: -1}`);
  await assert(`document.querySelectorAll('.folder-row').length === 3 && !document.querySelector('[data-folders-room], [data-folders-changing]')`, 'What the page does not know does not break the list');
  await js(`document.querySelector('.folder-row').click()`);
  await assert(`${text('[data-missed]')}.includes('The server could not make it.') && ${points} === 3 && !/undefined|null|NaN|Invalid|function/.test(${main})`, 'Nor the page of a folder');
}

async function checkRunning(tools) {
  const {js, click, assert} = tools;
  await visit(tools, 'few', `fixture.folders.shown = structuredClone(fixture.folders.all); fixture.folders.changeSeconds = 0; fixture.folders.all[2].name = 'Letters'`);
  await assert(`${changing} === 'The server is still making a change, or it waits for sharing on the home network. This list may not show the last change yet, or it may show an old name or a removed folder. The page looks again by itself.' && ${main}.includes('Papers') && !document.querySelector('[data-folders-changing] .warning')`, 'Zero seconds is a change too');
  await js('fixture.folders.calls = []; window.began = performance.now()');
  await assert(`${calls('folders')}.length >= 1`, 'The list is read again without a click');
  await pause(800);
  await assert(`${calls('folders')}.length <= 1 + (performance.now() - began) / 2000`, 'And not all the time');
  await js('delete fixture.folders.shown; fixture.folders.changeSeconds = null');
  await assert(`!${changing} && ${main}.includes('Letters') && !${main}.includes('Papers')`, 'Then the change is there, and the notice is gone');
  await visit(tools, 'few', 'fixture.folders.changeSeconds = 900');
  await assert(`!!document.querySelector('[data-folders-changing] .warning') && ${changing}.includes('If this notice stays, restart the server.')`, 'A change that takes too long has a next step');
  await openFolder(tools, 'fixture.folders.changeSeconds = 4');
  await assert(`${changing}.includes('This page may not show the last change yet') && ${points} === 3`, 'The page of a folder says it too');
  await js(`fixture.folders.all[0].name = 'Holiday photos'; fixture.folders.changeSeconds = null`);
  await assert(`!${changing} && ${text('main h1')} === 'Holiday photos'`, 'And is read again when the change is done');
  await js('fixture.folders.changeSeconds = 4');
  await click('[data-action=folder-point-add]');
  await assert(`${calls('folder-point-add')}.length === 1 && ${points} === 4 && !document.querySelector('[data-point-held]')`, 'A change of the server alone holds nothing back');
}

/** The answer came too late, and nobody knows yet if the point was made. */
async function checkLatePoint(tools) {
  const {js, click, assert} = tools;
  await openFolder(tools);
  await js(`fixture.folders.shown = structuredClone(fixture.folders.all); fixture.folders.changeSeconds = 95; fixture.lateFolders = {'folder-point-add': ${JSON.stringify(LATE)}}; fixture.failFolders = {'folder-details': ${JSON.stringify(BUSY)}}`);
  await click('[data-action=folder-point-add]');
  await assert(`${text('.dialog .message')} === ${JSON.stringify(LATE)}`, 'The person hears that it can still come');
  await click('.dialog [data-action=close]');
  await assert(`${changing} === 'Your last change may still come. Wait until this notice goes before you make the same change again.' && ${text('[data-point-held]')}.includes('may still come') && document.querySelector('[data-action=folder-point-add]').getAttribute('aria-disabled') === 'true'`, 'The page says the same after the dialog is closed');
  await js(`document.querySelector('[data-action=folder-point-add]').click()`);
  await assert(`fixture.pending === 0 && ${calls('folder-point-add')}.length === 1 && document.querySelector('.overlay').hidden`, 'One more click makes no second point');
  await js(`fixture.folders.calls = fixture.folders.calls.filter(call => call.op !== 'folder-files'); delete fixture.lateFolders; delete fixture.failFolders; delete fixture.folders.shown; fixture.folders.changeSeconds = null`);
  await assert(`${points} === 4 && !document.querySelector('[data-point-held]') && !${changing} && ${calls('folder-files')}.length === 1`, 'The point comes by itself, and the files are read again too');
  await click('[data-action=folder-point-add]');
  await assert(`${calls('folder-point-add')}.length === 2 && ${points} === 5`, 'After that the person can add another one');
}

/** The change is in the record, and sharing on the home network does not know it yet. */
async function checkSaved(tools) {
  const {js, click, assert} = tools;
  const saved = source('os/console/folders.js').match(/const SAVED = '([^']+)'/)[1];
  await openFolder(tools);
  await js(`fixture.folders.shown = structuredClone(fixture.folders.all); fixture.folders.changeSeconds = 2; fixture.lateFolders = {'folder-rename': ${JSON.stringify(saved)}}`);
  await click('main [data-action=folder-rename]');
  await js(`document.querySelector('.dialog [name=name]').value = 'Pictures'`);
  await click('#folder-rename-form [type=submit]');
  await assert(`${text('.dialog .message')} === ${JSON.stringify(saved)}`, 'The dialog says that the server tries again');
  await click('.dialog [data-action=close]');
  await click('[data-action=folder-home]');
  await assert(`${changing} === 'Your change is saved, but this list may show the folder as it was before. Sharing on the home network does not follow the change yet. The server tries again by itself.' && ${main}.includes('Family photos')`, 'The old name in the list has its reason');
  await js('delete fixture.lateFolders; delete fixture.folders.shown; fixture.folders.changeSeconds = null');
  await assert(`!${changing} && ${main}.includes('Pictures')`, 'The new name comes without a click');
}

async function checkReadStops(tools) {
  const {js, click, assert} = tools;
  await visit(tools, 'few', 'fixture.folders.changeSeconds = 3');
  await assert(`!!${changing}`, 'A change runs');
  await click('nav [data-page=Settings]');
  await js('fixture.folders.calls = []');
  await pause(3600);
  await assert(`!${calls('folders')}.length`, 'Another page does not read the folders');
  await click('nav [data-page=Folders]');
  await click('header [data-action=lock]');
  await js('fixture.folders.calls = []');
  await pause(3600);
  await assert(`!${calls('folders')}.length`, 'A locked console does not');
  await unlock(tools);
  await visit(tools, 'few', 'fixture.folders.changeSeconds = 3');
  await js(`fixture.failFolders = {folders: 'The shared folders are unavailable.'}`);
  await assert(`${main}.includes('The last check failed.') && !!${changing}`, 'A read that fails keeps the notice');
  await js('delete fixture.failFolders; fixture.folders.changeSeconds = null');
  await assert(`!${changing} && !${main}.includes('The last check failed.')`, 'And the reading goes on');
  await relock(tools);
}

async function checkDaily(tools) {
  const {assert} = tools;
  const missed = (code, at = 'Math.floor(new Date().setHours(2, 31, 0, 0) / 1000)') => `fixture.folders.all[1].daily = {missed: {code: '${code}', at: ${at}}}`;
  for (const [code, next, person] of [['busy', 'busy with maintenance. The next daily run tries again.', false], ['copying', 'A backup read this folder at that time, or Bring over filled it. The next daily run tries again.', false],
    ['clock_not_set', 'Connect the server to the internet', true], ['no_space', 'Erase folders in Removed', true], ['missing', 'from a restore point or from a backup', true], ['failed', 'If this happens again, restart the server.', true], ['a later one', 'If this happens again, restart the server.', true]]) {
    await visit(tools, 'few', missed(code));
    await assert(`[...document.querySelectorAll('.folder-row .folder-point')][1].textContent.includes('the last daily one was not made') === ${person} && !document.querySelector('main .notice')`, `${code}: the list says it only when a person must look`);
    await openFolder(tools, missed(code), 1);
    await assert(`${daily}.includes('Last daily restore point: yesterday, 04:00.') && ${daily}.includes('The last daily restore point was not made (today, 02:31).') && ${daily}.includes(${JSON.stringify(next)}) && !!document.querySelector('[data-daily] .warning') === ${person}`, `${code}: the page says why and what to do`);
  }
  await openFolder(tools, missed('clock_not_set', 'null'), 1);
  await assert(`${daily}.includes('The last daily restore point was not made. The clock')`, 'Without a clock there is no time');
  const removed = days => `fixture.folders.all[1].daily = {removedForSpace: 3, removedForSpaceAt: Math.floor(Date.now() / 1000) - ${days} * 86400}`;
  await openFolder(tools, removed(0), 1);
  await assert(`${daily}.includes('To make space, the server removed 3 daily restore points, the last one ') && ${daily}.includes('The files in the folder did not change.') && !document.querySelector('[data-daily] .notice')`, 'Points that went for space are told');
  await openFolder(tools, removed(40), 1);
  await assert(`!!${daily} && !${daily}.includes('To make space')`, 'And not for ever');
}

async function checkRoom(tools) {
  const {assert} = tools;
  const at = (state, free) => `Object.assign(fixture.folders.room, {state: '${state}', freeBytes: ${free === null ? null : free * GIB}})`;
  for (const [state, next, tone] of [['removing', 'You do not have to do anything.', 'info'], ['other_files', 'Restore points do not fill it, so the server keeps them. Erase files that you do not need', 'warning'],
    ['kept_points', 'Open a folder and remove the ones that you do not need', 'warning'], ['no_more_points', 'no more restore points that it may remove by itself', 'warning']]) {
    await visit(tools, 'few', at(state, 12));
    await assert(`${room}.startsWith('The drive has little free space. 12.0 GiB is free. ') && ${room}.includes(${JSON.stringify(next)}) && !!document.querySelector('[data-folders-room] .warning') === ${tone === 'warning'}`, `${state} has its next step`);
    await visit(tools, 'few', at(state, null));
    await assert(`!!${room} && !${room}.includes('iB is free')`, `${state}: free space that cannot be read is not told`);
    await visit(tools, 'few', at(state, 900));
    await assert(`document.querySelectorAll('.folder-row').length === 3 && !${room}`, `${state}: space that came back since the last look needs no words`);
  }
  for (const state of ['enough', 'a later one']) {
    await visit(tools, 'few', at(state, 12));
    await assert(`${room}.includes('12.0 GiB is free. Erase files that you do not need')`, `${state}: little space is told also before the server looked`);
  }
}

async function checkThresholds(tools) {
  const {assert} = tools;
  const live = `document.querySelector('[data-folders-changing] [role=status]')`;
  await visit(tools, 'few', 'fixture.folders.changeSeconds = 599');
  await assert(`${live} && !${live}.classList.contains('warning') && !${changing}.includes('restart')`, 'Before ten minutes the live notice gives no restart advice');
  await visit(tools, 'few', 'fixture.folders.changeSeconds = 600');
  await assert(`${live}?.classList.contains('warning') && ${changing}.includes('If this notice stays, restart the server.')`, 'At ten minutes the live notice warns and gives a next step');

  const low = 50 * GIB;
  const enough = 62.5 * GIB;
  const drive = (state, free) => visit(tools, 'few', `Object.assign(fixture.folders.room, {state: '${state}', freeBytes: ${free}, lowBelowBytes: ${low}, enoughAboveBytes: ${enough}})`);
  const quiet = `document.querySelectorAll('.folder-row').length === 3 && !document.querySelector('[data-folders-room]')`;
  await drive('enough', low);
  await assert(quiet, 'At the lower limit there is no new warning');
  await drive('enough', low - 1);
  await assert(`!!document.querySelector('[data-folders-room=low] .warning')`, 'One byte below the lower limit needs a warning even before the server looks');
  await drive('removing', enough - 1);
  await assert(`${room}.includes('The server removes its oldest daily restore points') && !document.querySelector('[data-folders-room] .warning')`, 'While the server still makes room, the person need not erase anything');
  await drive('removing', enough);
  await assert(quiet, 'At the upper limit the old cleanup notice disappears');
}

async function checkLooks(tools) {
  const {js, assert} = tools;
  await visit(tools, 'busy', `fixture.folders.changeSeconds = 900; Object.assign(fixture.folders.room, {state: 'kept_points', freeBytes: ${12 * GIB}}); fixture.folders.all[0].daily = {missed: {code: 'no_space', at: null}}`);
  await assert(`!!${changing} && !!${room}`, 'Both notices are on the page');
  await looks(tools, 'folders-state');
  await js(`document.querySelector('.folder-row').click()`);
  await assert(`!!${daily} && !!document.querySelector('[data-missed]')`, 'The folder opens');
  await looks(tools, 'folder-state');
}
