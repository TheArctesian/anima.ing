import {calls, text, visit} from './folders.mjs';
import {FITS, looks} from './looks.mjs';

/** The end of a copy, and a source that is not any more what the person agreed to. The person may erase the old copy after reading this. */
const card = text('[data-bring-job]');
const title = text('[data-bring-job] h3');
const none = '{leftCount: 0, left: []}';

export const ends = [checkCopied, checkChanged, checkSameNumbers, checkPlaced, checkWarnings, checkUnreadable];
export async function checkBringEnd(tools) {
  for (const check of ends) await check(tools);
  await tools.js('fixture.useFolders()');
  await tools.click('nav [data-page=Overview]');
}
const show = (tools, state, rest) => visit(tools, 'few', `fixture.folderJob('${state}', ${rest})`);

async function checkCopied(tools) {
  const {click, assert} = tools;
  await show(tools, 'done', `{check: fixture.checkedCopy(), done: {files: 48000, bytes: 1024 ** 3}}`);
  for (const page of ['Folders', 'Bring over']) {
    await assert(`${card}.includes('Files copied48,000') && ${card}.includes('Size copied1.0 GiB') && !${card}.includes('48,210') && !${card}.includes('182.6')`, `${page}: the end shows what was copied, and not what the check found`);
    await assert(`${title} === 'Done. 3 things stayed behind. The old copy is still there.' && document.querySelectorAll('[data-left-out] li').length === 3`, `${page}: what stayed behind is told before the old copy`);
    if (page === 'Folders') await click('main [data-action=bring-open]');
  }
  await looks(tools, 'bring-done');
  await show(tools, 'done', `{check: fixture.checkedCopy(${none}), done: {files: 48210, bytes: 1024 ** 3}}`);
  await assert(`${title} === 'Done. The old copy is still there.' && !${card}.includes('behind')`, 'When all came over, nothing is said to be missing');
  await show(tools, 'done', `{check: fixture.checkedCopy(${none}), done: {files: 48200, bytes: 1024 ** 3}}`);
  await assert(`${title} === 'Done. 10 files of the check were not copied. The old copy is still there.'`, 'Fewer files than the check found are told, also without a list');
  await show(tools, 'done', `{check: fixture.checkedCopy(${none}), done: null}`);
  await assert(`${card}.includes('Files copiedNot known') && ${card}.includes('Size copiedSize not known') && !${card}.includes('48,210')`, 'An unknown number is not taken from the check');
}

async function checkChanged(tools) {
  const {click, assert} = tools;
  const changed = files => `{check: fixture.checkedCopy(), changed: {files: ${files}, bytes: 100 * 1024 ** 3, leftCount: 1}}`;
  await show(tools, 'ready', changed(50000));
  await assert(`${title} === 'This is not what you agreed to. The copy waits for you.' && ${card}.includes('is not what you agreed to.') && !${card}.includes('Nothing is copied yet')`, 'A source that changed is told plainly');
  await assert(`[...document.querySelectorAll('[data-bring-changed] tbody tr')].map(row => [...row.children].map(cell => cell.textContent).join(' ')).join('|') === 'Files 50,000 48,210|Size 100.0 GiB 182.6 GiB|Stay behind 1 3'`, 'With the numbers before and now');
  await assert(`${text('[data-bring-job] .figures')} === 'Free space287.6 GiB'`, 'And each number is there once');
  await assert(`${card}.includes('The old server now shows fewer files. Check that all its drives are on.')`, 'Fewer files are a strong warning');
  await assert(`document.querySelector('[data-left-out]').open && document.querySelectorAll('[data-left-out] li').length === 3 && [...document.querySelectorAll('[data-bring-job] .actions button')].map(button => button.textContent).join() === 'Copy the rest,Cancel' && ${FITS}`, 'What cannot be copied is open, and the person chooses');
  await click('main [data-action=bring-open]');
  await looks(tools, 'bring-changed');
  await click('[data-action=bring-approve]');
  await assert(`${calls('bring-approve')}.length === 1`, 'Copy the rest approves the new check');
  await show(tools, 'ready', changed(40000));
  await assert(`${card}.includes('is not what you agreed to.') && !${card}.includes('fewer files')`, 'More files are no such warning');
  await show(tools, 'ready', '{changed: null}');
  await assert(`!document.querySelector('[data-bring-changed]') && ${text('[data-action=bring-approve]')} === 'Start copying'`, 'The first check has nothing before it');
}

async function checkSameNumbers(tools) {
  await show(tools, 'ready', `{check: fixture.checkedCopy(), changed: {files: 48210, bytes: fixture.checkedCopy().bytes, leftCount: 3}}`);
  await tools.assert(`${card}.includes('The numbers are the same, but the files are not.') && !${card}.includes('fewer files')`, 'Other files with equal numbers are told');
}

/** The person approved two folders. One has its name in the folder, and the other name was taken meanwhile. */
async function checkPlaced(tools) {
  const {click, assert} = tools;
  const parts = text('[data-bring-placed]');
  const amount = '{files: 40000, bytes: 1024 ** 3}';
  const rest = (left, files) => `{items: ['photos', 'films'], placed: ['photos'], done: ${amount}, changed: {files: 48210, bytes: 100 * 1024 ** 3, leftCount: 0}, check: fixture.checkedCopy({files: ${files}, leftCount: ${left ? 1 : 0}, left: ${left ? `[{path: 'films', code: 'name_taken'}]` : '[]'}})}`;
  await show(tools, 'ready', rest(true, 0));
  await assert(`${parts}.includes('In the folder alreadyphotos') && ${parts}.includes('Not there yetfilms')`, 'The page shows which are there and which are not');
  await assert(`${card}.includes('A name in the folder was taken meanwhile, or the old server shows fewer files.') && !${card}.includes('What is on the old')`, 'A taken name is not told as a drive that is off');
  await click('main [data-action=bring-open]');
  await looks(tools, 'bring-placed');
  await click('[data-action=bring-cancel]');
  await assert(`${text('.dialog')}.includes('What is in the folder already stays there: photos.') && !${calls('bring-cancel')}.length`, 'Cancel asks first, because copied files go, and it says what stays');
  await click('.dialog [data-action=close]');
  await show(tools, 'ready', rest(false, 8210));
  await assert(`!${card}.includes('fewer files')`, 'What is in the folder already is not missing at the old server');
  for (const state of ['cancelled', 'failed']) {
    await show(tools, state, `{items: ['photos', 'films'], placed: ['photos'], done: ${amount}}`);
    await click('main [data-action=bring-open]');
    await assert(`${parts}.includes('In the folder alreadyphotos') && ${parts}.includes('Not therefilms')`, `${state}: a part of it is in the folder, and the page says which`);
  }
  await show(tools, 'cancelled', `{items: [''], placed: ['photos', 'films'], done: ${amount}}`);
  await click('main [data-action=bring-open]');
  await assert(`${parts}.includes('photos, films') && ${parts}.includes('Not thereThe rest of the drive')`, 'For a whole drive the rest has no names');
  await show(tools, 'ready', '{placed: []}');
  await assert(`!document.querySelector('[data-bring-placed]')`, 'Without such a part there is no such line');
}

async function checkWarnings(tools) {
  const {click, assert} = tools;
  const left = `[{path: 'a.jpg', code: 'unreadable'}, {path: 'b.db', code: 'changing'}, {path: 'c', code: 'new_code'}, {path: 'd', code: 'other_code'}]`;
  await show(tools, 'ready', `{check: fixture.checkedCopy({warnings: [{code: 'not_closed_well'}, {code: 'part_not_found', path: 'photos/ca\\rche'}, {code: 'later'}], leftCount: 4, left: ${left}, words: {later: 'A later warning.', new_code: 'The session knows this one.', unreadable: 'x'}})}`);
  await assert(`${card}.includes('This drive was not switched off properly. Its newest files can be missing.')`, 'A drive that was not closed well is a warning');
  await assert(`${card}.includes('“photos/ca\\\\rche” was to stay behind, but nothing there has this name now.') && ${card}.includes('A later warning.')`, 'So is a left-out part that has another name now');
  await assert(`['a.jpgThe old drive could not read this file.', 'b.dbThis file kept changing while it was read.', 'cThe session knows this one.', 'dOther code'].every(part => ${card}.includes(part))`, 'Each code has its words, from the page, the session or itself');
  await click('main [data-action=bring-open]');
  await show(tools, 'ready', '{check: fixture.checkedCopy({warnings: null, words: null})}');
  await assert(`!${card}.includes('switched off') && !document.querySelector('[data-bring-job] .notice')`, 'Without a warning there is none');
}

async function checkUnreadable(tools) {
  const {click, assert} = tools;
  const pick = text('[data-bring-pick]');
  for (const [unreadable, words] of [[1, 'One folder here cannot be shown'], [4, '4 folders here cannot be shown']]) {
    await visit(tools, 'few', `fixture.folders.source = {entries: {}, unreadable: ${unreadable}}`);
    await click('main [data-action=bring-open]');
    await click('[data-action=bring-drive]');
    await assert(`${pick}.includes('${words}') && !${pick}.includes('There is no folder in here')`, 'A drive with names that are not text is not empty');
  }
}
