import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {calls, text, type, visit} from './folders.mjs';

/** The pages with answers of the real programs, which folder-answers.json holds as the session gave them. */
const real = JSON.parse(readFileSync(join(import.meta.dir, 'folder-answers.json'), 'utf8'));
const LATE = 'This takes longer than expected and may still finish. Look at the list before you try again.';
const UNFINISHED = 'Part of it is erased. Choose Erase now again to go on.';
const main = text('main');
const card = text('[data-bring-job]');
const title = text('[data-bring-job] h3');
const buttons = `[...document.querySelectorAll('[data-bring-job] .actions button')].map(button => button.textContent).join()`;
const closed = `document.querySelector('.overlay').hidden`;

export const answers = [checkForms, checkRealJobs, checkCancelling, checkNothingLeft, checkExplained, checkEraseBegan, checkTimes, checkAfterTimeout, checkStartTimeout, checkSameRequest];
export async function checkFolderAnswers(tools) {
  for (const check of answers) await check(tools);
  await tools.js('fixture.useFolders()');
  await tools.click('nav [data-page=Overview]');
}
/** Shows a job of the real program, with the changes of `rest`. */
async function show(tools, name, rest = {}, page = 'Bring over') {
  const job = {...real.jobs[name], cancelling: false, ...rest};
  await visit(tools, 'few', `fixture.folders.jobs = [{...${JSON.stringify(job)}, folder: fixture.folders.all[0].id}]`);
  if (page === 'Bring over') await tools.click('main [data-action=bring-open]');
}

/** What a real answer has, the fixture has. It can have members that a newer program gives. */
async function checkForms({js}) {
  const members = value => Object.keys(value ?? {}).sort();
  const missing = async (what, code, answer) => {
    const own = await js(`Object.keys(${code} ?? {})`);
    const gone = members(answer).filter(name => !own.includes(name));
    if (gone.length) throw Error(`The fixture has no ${gone.join(', ')} in ${what}`);
  };
  const ask = (op, args = '{}') => `fixture.answerFolders('${op}', ${args}).value`;
  await js(`fixture.useFolders(); fixture.folderJob('ready')`);
  const first = 'fixture.folders.all[0].id';
  await missing('a folder', `${ask('folders')}.folders[0]`, real.folder);
  await missing('a removed folder', `${ask('folders')}.folders.at(-1).removed`, real.removed.removed);
  await missing('a restore point', `${ask('folder-details', `{folder: ${first}}`)}.points[0]`, real.details.points[0]);
  await missing('the files', ask('folder-files', `{folder: ${first}, path: ''}`), real.files);
  await missing('a file', `${ask('folder-files', `{folder: ${first}, path: ''}`)}.entries[0]`, real.files.entries[0]);
  await missing('a drive', `${ask('bring-sources')}.drives[0]`, real.sources.drives[0]);
  await missing('a look into a drive', ask('bring-browse', `{source: {kind: 'drive', id: 'usb-1'}, path: ''}`), real.browse);
  await missing('the copies', ask('bring-status'), {jobs: [], unreadable: 0});
  await missing('a copy', `${ask('bring-status')}.jobs[0]`, real.jobs.ready);
  await missing('a check', `${ask('bring-status')}.jobs[0].check`, real.jobs.ready.check);
  if (!await js(`${ask('bring-status')}.unreadable === 0 && ${ask('bring-status')}.jobs[0].cancelling === false`)) throw Error('The fixture gives another value than the program');
}

async function checkRealJobs(tools) {
  const {click, assert} = tools;
  for (const name of Object.keys(real.jobs)) {
    // An older program gives null for what it does not know.
    for (const rest of [{}, {cancelling: null, placed: null, changed: null, cut: null}]) {
      await show(tools, name, rest);
      await assert(`!!document.querySelector('[data-bring-job]') && !/undefined|null|NaN|Invalid|\\[object/.test(${main})`, `The real copy "${name}" is shown`);
    }
  }
  await visit(tools, 'few', `fixture.folders.drives = ${JSON.stringify(real.sources.drives)}`);
  await click('main [data-action=bring-open]');
  await assert(`document.querySelectorAll('[data-source]').length === ${real.sources.drives.length} && document.querySelectorAll('[data-source] button').length === ${real.sources.drives.filter(drive => drive.usable).length} && !/undefined|null|NaN/.test(${main})`, 'The real drives are shown, also one with no format');
}

/** The program accepts a cancel, and stops a moment later. */
async function checkCancelling(tools) {
  const {js, click, assert} = tools;
  await visit(tools, 'few', `fixture.folderJob('ready')`);
  await click('main [data-action=bring-open]');
  await click('[data-action=bring-cancel]');
  await assert(`${title} === 'Cancelling' && ${buttons} === '' && !${card}.includes('Nothing is copied yet')`, 'After Cancel the copy is cancelling, and has no other buttons');
  await assert(`${title} === 'Cancelled' && ${buttons} === 'Remove from this list' && ${calls('bring-cancel')}.length === 1`, 'Without a click the page shows the end');
  for (const name of ['copying', 'paused', 'placed']) {
    await show(tools, name, {cancelling: true}, 'Folders');
    await assert(`${title} === 'Cancelling' && ${buttons} === '' && !document.querySelector('[data-bring-job] progress') && !${card}.includes('goes on when')`, `${name}: only the word, also on the page Folders`);
  }
  await js('fixture.folders.calls = []');
  await assert(`${calls('bring-status')}.length > 0`, 'The status is read again by itself');
  await show(tools, 'interrupted', {cancelling: true});
  await assert(`${title} === 'The cancel is not finished' && ${buttons} === 'Cancel'`, 'A cancel that stopped half way can be given again');
  await tools.shot('bring-cancel-interrupted', 'main [data-bring-job]');
  await show(tools, 'cancelled', {cancelling: true});
  await assert(`${title} === 'Cancelled' && ${buttons} === 'Remove from this list'`, 'A copy that ended is not cancelling');
}

async function checkNothingLeft(tools) {
  const {assert} = tools;
  for (const name of ['nothing left', 'all items gone']) {
    await show(tools, name);
    await assert(`${title} === 'Nothing is left to bring over.' && ${buttons} === 'Cancel' && ${card}.includes('What you chose is not there any more.') && !${card}.includes('Refresh the page')`, `${name}: the person can only cancel, and reads why`);
    await assert(`${card}.includes('gone1It is not there any more.') && ${card}.includes('gone2It is not there any more.')`, 'Each missing folder has its reason');
    if (name === 'all items gone') await tools.shot('bring-all-missing', 'main [data-bring-job]');
  }
  await show(tools, 'one item gone');
  await assert(`${buttons} === 'Copy the rest,Cancel' && ${card}.includes('gone1It is not there any more.') && ${card}.includes('fewer files')`, 'With one of two folders the rest can come');
  await assert(`[...document.querySelectorAll('[data-bring-changed] tbody tr')].some(row => row.cells[0].textContent === 'Size' && row.cells[1].textContent === '2 bytes' && row.cells[2].textContent === '1 byte')`, 'The comparison shows plural bytes before and a single byte now');
  await tools.shot('bring-part-missing', 'main [data-bring-job]');
  await show(tools, 'placed');
  await assert(`${buttons} === 'Copy the rest,Cancel'`, 'A taken name can be made free, so that copy can go on');
}

/** Files that the page lists as not read are not missing at the old server. */
async function checkExplained(tools) {
  const {assert} = tools;
  const {check, changed} = real.jobs['unreadable and changing'];
  await show(tools, 'unreadable and changing');
  await assert(`${card}.includes('is not what you agreed to.') && ${card}.includes('Some files could not be read or kept changing, so they stay behind.') && !${card}.includes('fewer files')`, 'Fewer files with a reason are no drive that is off');
  await show(tools, 'unreadable and changing', {changed: {...changed, files: 40}});
  await assert(`${card}.includes('The old server now shows fewer files. Check that all its drives are on.')`, 'More missing files than reasons are');
  await show(tools, 'unreadable and changing', {changed: {...changed, leftCount: check.leftCount}});
  await assert(`${card}.includes('The old server now shows fewer files.')`, 'What stayed behind before explains nothing new');
}

async function checkEraseBegan(tools) {
  const {js, click, assert} = tools;
  const removed = text('[data-removed-folders]');
  const undelete = `!!document.querySelector('[data-action=folder-undelete]')`;
  for (const began of ['false', 'null', 'undefined']) {
    await visit(tools, 'few', `fixture.folders.all.at(-1).removed.eraseBegan = ${began}`);
    await assert(`${undelete} && !${removed}.includes('Part of it')`, 'A whole folder can come back');
  }
  await visit(tools, 'few', 'fixture.folders.goes = 1');
  await click('[data-action=folder-purge]');
  await type(tools, 'confirm', 'Old scans');
  await click('#folder-purge-form [type=submit]');
  await assert(`${text('.dialog .message')} === '${UNFINISHED}'`, 'A part is erased');
  await tools.shot('folder-erase-partial', '.dialog');
  await click('.dialog [data-action=close]');
  await assert(`${closed} && !${undelete} && ${removed}.includes('Part of it is erased already, so it cannot come back.') && ${text('[data-action=folder-purge]')} === 'Erase now'`, 'The list is read again: the folder cannot come back, and the person can go on');
  await tools.shot('folder-erase-retry', 'main [data-removed-folders]');
  await click('[data-action=folder-purge]');
  await type(tools, 'confirm', 'Old scans');
  await click('#folder-purge-form [type=submit]');
  await assert(`${closed} && !document.querySelector('[data-removed-folders]')`, 'To the end');
  await js('fixture.folders.goes = 0');
}

async function checkTimes(tools) {
  const {click, assert} = tools;
  const NEVER = 1e300;
  await visit(tools, 'few', `{ const [first] = fixture.folders.all; first.top.entries['2024'].changedAt = ${NEVER}; first.createdAt = ${NEVER}; first.list[0].createdAt = ${NEVER}; fixture.folders.all.at(-1).removed.at = ${NEVER}; }`);
  await assert(`${main}.includes('Last restore point: time not known') && ${text('[data-removed-folders]')}.includes('Time not known') && !${main}.includes('Invalid')`, 'The list has no invalid time');
  await click('main .folder-row');
  await assert(`${text('.file-row')}.includes('Time not known') && ${text('[data-space]')}.includes('Time not known') && ${text('[data-points]')}.includes('Time not known') && !${main}.includes('Invalid')`, 'Nor has the page of a folder');
}

/** The program can go on after the session stopped waiting for it. */
async function checkAfterTimeout(tools) {
  const {js, click, assert, until} = tools;
  const late = op => `fixture.lateFolders = {'${op}': ${JSON.stringify(LATE)}}`;
  await visit(tools, 'few', late('folder-create'));
  await click('[data-action=folder-create]');
  await type(tools, 'name', 'Late folder');
  await click('#folder-create-form [type=submit]');
  await assert(`${text('.dialog .message')} === ${JSON.stringify(LATE)} && ${text('.folder-list')}.includes('Late folder')`, 'The list behind the dialog has the new folder');
  await click('.dialog [data-action=close]');
  await visit(tools, 'few', late('folder-purge'));
  await click('[data-action=folder-purge]');
  await type(tools, 'confirm', 'Old scans');
  await click('#folder-purge-form [type=submit]');
  await assert(`!document.querySelector('[data-removed-folders]')`, 'So has Removed');
  await click('#folder-purge-form [type=submit]');
  await assert(`${text('.dialog .message')} === 'This folder is not there any more. Close this and look at the list.'`, 'A second try says what happened');
  await click('.dialog [data-action=close]');
  await click('main .folder-row');
  await until('fixture.pending === 0');
  await js(late('folder-file-remove'));
  await js(`[...document.querySelectorAll('[data-action=folder-entry]')].find(button => button.dataset.key === '2025').click()`);
  await click('.dialog [data-action=folder-entry-remove]');
  await type(tools, 'confirm', '2025');
  await click('#folder-entry-remove-form [type=submit]');
  await assert(`${text('.dialog .message')} === ${JSON.stringify(LATE)} && !${text('[data-files]')}.includes('2025')`, 'So have the files');
  await click('.dialog [data-action=close]');
  await visit(tools, 'few', `fixture.folderJob('ready'); ${late('bring-approve')}`);
  await click('[data-action=bring-approve]');
  await assert(`!!document.querySelector('[data-bring-state=copying]')`, 'So has the copy');
  await click('.dialog [data-action=close]');
  await visit(tools, 'few', `fixture.failFolders = {'folder-point-add': 'There is not enough space.'}`);
  await click('main .folder-row');
  await until('fixture.pending === 0');
  await js('fixture.folders.calls = []');
  await click('[data-action=folder-point-add]');
  await assert(`${text('.dialog')}.includes('There is not enough space.') && !${calls('folders')}.length && !${calls('folder-files')}.length`, 'A plain refusal changed nothing, so nothing is read');
  await click('.dialog [data-action=close]');
}

/** The job has the identity of its request, so the page knows its copy again. */
async function checkStartTimeout(tools) {
  const {js, click, assert} = tools;
  if (real.start.requestId !== real.start.value.job) throw Error('The job has another identity than its request');
  const choose = async () => {
    await click('main [data-action=bring-open]');
    await click('[data-action=bring-drive]');
    await click('[data-bring-tick][data-key=photos]');
    await js(`{ const field = document.querySelector('#bring-folder'); field.value = fixture.folders.all[0].id; field.dispatchEvent(new Event('change', {bubbles: true})); }`);
    await click('[data-action=bring-check]');
  };
  await visit(tools, 'few', `fixture.lateFolders = {'bring-start': ${JSON.stringify(LATE)}}`);
  await choose();
  await assert(`${closed} && !!document.querySelector('[data-bring-state=checking]') && !document.querySelector('[data-bring-pick]')`, 'A check that started after all is shown');
  await visit(tools, 'few', `fixture.failFolders = {'bring-start': ${JSON.stringify(LATE)}}`);
  await choose();
  await assert(`${text('.dialog')}.includes('longer than expected') && !!document.querySelector('[data-bring-pick]') && document.querySelector('[data-bring-tick][data-key=photos]').checked`, 'One that did not start keeps the choice');
  await click('.dialog [data-action=close]');
}

/** A folder that was made before its answer was lost is not made twice. */
async function checkSameRequest(tools) {
  const {js, click, assert, until} = tools;
  const sent = op => `${calls(op)}.map(call => call.args.requestId)`;
  const late = op => `fixture.lateFolders = {'${op}': ${JSON.stringify(LATE)}}`;
  const send = id => click(`#${id} [type=submit]`);
  await visit(tools, 'few', late('folder-create'));
  await click('[data-action=folder-create]');
  await type(tools, 'name', 'Once');
  await send('folder-create-form');
  await assert(`${text('.dialog .message')} === ${JSON.stringify(LATE)}`, 'The answer is late');
  await tools.shot('folder-create-timeout', '.dialog');
  await js('delete fixture.lateFolders');
  await send('folder-create-form');
  await assert(`${closed} && fixture.folders.all.filter(folder => folder.name === 'Once').length === 1 && ${sent('folder-create')}.length === 2 && new Set(${sent('folder-create')}).size === 1 && /^[0-9a-f-]{36}$/.test(${sent('folder-create')}[0])`, 'A second try is the same request, and finds its folder');
  await assert(`[...document.querySelectorAll('main .folder-name strong')].filter(name => name.textContent === 'Once').length === 1`, 'The list shows the retried folder once');
  await tools.shot('folder-create-retried', 'main .folder-list');
  await click('[data-action=folder-create]');
  await type(tools, 'name', 'Films');
  await send('folder-create-form');
  await type(tools, 'name', 'Films 2');
  await js(`fixture.failFolders = {'folder-create': 'There is not enough space.'}`);
  await send('folder-create-form');
  await type(tools, 'limit', '2');
  await js('delete fixture.failFolders');
  await send('folder-create-form');
  await assert(`${closed} && new Set(${sent('folder-create')}).size === 4`, 'Another dialog, another name and another limit are other requests');
  await click('main .folder-row');
  await until('fixture.pending === 0');
  await js(late('folder-point-restore'));
  await click('[data-action=folder-point-restore]');
  await type(tools, 'name', 'Back');
  await send('folder-restore-form');
  await js('delete fixture.lateFolders');
  await send('folder-restore-form');
  await assert(`${closed} && fixture.folders.all.filter(folder => folder.name === 'Back').length === 1 && ${sent('folder-point-restore')}.length === 2 && new Set(${sent('folder-point-restore')}).size === 1 && !!${sent('folder-point-restore')}[0]`, 'So it is for a restore point');
}
