import {looks} from './looks.mjs';
import {calls, relock, text, type, visit} from './folders.mjs';

/** Names that a page cannot show as they are, answers that ask for another look, and requests at their limit. */
const main = text('main');
const dialog = text('.dialog');
const files = text('[data-files]');
const closed = `document.querySelector('.overlay').hidden`;
const last = op => `${calls(op)}.at(-1)?.args`;
const entry = (name, kind = 'file') => `{name: ${JSON.stringify(name)}, kind: '${kind}', bytes: ${kind === 'file' ? 1 : null}, changedAt: null${kind === 'folder' ? ', entries: {}' : ''}}`;
const put = (...entries) => `fixture.folders.all[0].top.entries = Object.fromEntries([${entries.join()}].map(one => [one.name, one]))`;

export async function checkFolderEdges(tools) {
  for (const check of edges) await check(tools);
  await tools.js('fixture.useFolders()');
  await tools.click('nav [data-page=Overview]');
}
export const edges = [checkMarks, checkSameLook, checkKind, checkUnfinished, checkHidden, checkFailedList, checkSystemFolders, checkLongRequest];

async function openFirst(tools, code) {
  await visit(tools, 'few', code);
  await tools.click('main .folder-row');
  await tools.until('fixture.pending === 0');
}
async function press({js, assert, until}, action, key) {
  const button = `[...document.querySelectorAll('[data-action=${action}]')].find(button => button.dataset.key === ${JSON.stringify(key)})`;
  await assert(`!!${button}`, `There is a button ${action} for ${JSON.stringify(key)}`);
  // The console takes no other click while a request is open.
  await js(`${button}.click()`);
  await until('fixture.pending === 0');
}
const settled = tools => tools.until('fixture.pending === 0');

/** A Mac keeps a file "Icon" with a carriage return at its end. */
async function checkMarks(tools) {
  const {js, click, assert} = tools;
  await openFirst(tools, put(entry('Icon\r'), entry('a\nb', 'folder'), entry('a\rb', 'folder')));
  await assert(`[...document.querySelectorAll('.file-row strong')].map(name => name.textContent).sort().join('|') === 'Icon\\\\r|a\\\\nb|a\\\\rb'`, 'A line break in a name is visible');
  await press(tools, 'folder-directory', 'a\rb');
  await assert(`${last('folder-files')}.path === 'a\\rb' && ${text('[data-files-place]')}.endsWith('a\\\\rb')`, 'The folder with this name opens, and not one that looks alike');
  await click('[data-files] [data-action=folder-directory][data-key=""]');
  await js(`fixture.folders.all[0].top.hidden = 3`);
  await click('main [data-action=folders-refresh]');
  await looks(tools, 'folder-marks');
  await press(tools, 'folder-entry', 'Icon\r');
  await assert(`!${closed} && ${dialog}.includes('Icon\\\\r')`, 'Change opens for such a file');
  await click('.dialog [data-action=folder-entry-remove]');
  await type(tools, 'confirm', 'Icon');
  await click('#folder-entry-remove-form [type=submit]');
  await assert(`${dialog}.includes('This is not the name.') && !${calls('folder-file-remove')}.length`, 'The name without its mark is another name');
  await type(tools, 'confirm', 'Icon\\r');
  await click('#folder-entry-remove-form [type=submit]');
  await assert(`${closed} && ${last('folder-file-remove')}.path === 'Icon\\r' && ${last('folder-file-remove')}.confirm === 'Icon\\r' && ${text('[data-folder-told]')} === '“Icon\\\\r” was removed.'`, 'The name is typed as it is shown, and sent as it is');
}

async function checkSameLook(tools) {
  const {js, assert, click} = tools;
  const names = ['plain', 'pla\u200bin', 'pla\u202ein', 'plain ', ' plain', 'two  words', 'two words', 'x\\ry', 'x\ry', 'x\u2028y', 'x\ty'];
  await openFirst(tools, put(...names.map(name => entry(name))));
  const looks = await js(`[...document.querySelectorAll('.file-row strong')].map(name => name.innerText)`);
  if (new Set(looks).size !== names.length) throw Error(`Two names look the same: ${JSON.stringify(looks)}`);
  await assert(`${files}.includes('plain') && ![...document.querySelectorAll('.file-row strong')].some(name => /[\\p{Cc}\\p{Cf}\\p{Zl}]/u.test(name.textContent))`, 'No control mark is in the shown text');
  const family = '\u{1f468}\u200d\u{1f469}\u200d\u{1f467}.jpg', shot = 'Screenshot 10.00\u202fAM.png';
  await openFirst(tools, put(entry(family), entry(shot)));
  await assert(`${files}.includes(${JSON.stringify(family)}) && ${files}.includes(${JSON.stringify(shot)})`, 'A joined picture and a narrow space stay as people know them');
  await press(tools, 'folder-entry', shot);
  await click('.dialog [data-action=folder-entry-remove]');
  await type(tools, 'confirm', 'Screenshot 10.00 AM.png');
  await click('#folder-entry-remove-form [type=submit]');
  await assert(`${closed} && ${last('folder-file-remove')}.confirm === ${JSON.stringify(shot)}`, 'The space of a keyboard stands for each space');
}

async function checkKind(tools) {
  const {js, click, assert} = tools;
  await openFirst(tools, put(entry('thing', 'folder'), entry('pipe', 'other'), entry('note')));
  for (const [name, kind, word] of [['pipe', 'other', 'link or special file'], ['note', 'file', 'file']]) {
    await press(tools, 'folder-entry', name);
    await click('.dialog [data-action=folder-entry-remove]');
    await assert(`${text('.dialog h2')} === 'Remove this ${word}?'`, 'The dialog names the kind');
    await type(tools, 'confirm', name);
    await click('#folder-entry-remove-form [type=submit]');
    await assert(`${closed} && ${last('folder-file-remove')}.kind === '${kind}'`, `The kind that was shown is sent: ${kind}`);
  }
  await press(tools, 'folder-entry', 'thing');
  await click('.dialog [data-action=folder-entry-remove]');
  await js(`fixture.folders.all[0].top.entries.thing = ${entry('thing')}; fixture.folders.calls = []`);
  await type(tools, 'confirm', 'thing');
  await click('#folder-entry-remove-form [type=submit]');
  await assert(`${dialog}.includes('This changed since you looked.') && !document.querySelector('#folder-entry-remove-form') && ${calls('folder-file-remove')}[0].args.kind === 'folder' && ${calls('folder-files')}.length === 1`, 'A thing that changed is not removed, and the list is read again');
  await click('.dialog [data-action=close]');
  await assert(`${closed} && document.activeElement.dataset.key === 'thing' && document.activeElement.dataset.action === 'folder-entry' && document.activeElement.closest('.file-row').querySelector('small').textContent.split(' · ')[0] === '1 byte'`, 'The person is back on it, and sees what it is now');
}

async function checkUnfinished(tools) {
  const {js, click, assert} = tools;
  await openFirst(tools, 'fixture.folders.goes = 2');
  await press(tools, 'folder-entry', '2025');
  await click('.dialog [data-action=folder-entry-remove]');
  await type(tools, 'confirm', '2025');
  for (const go of [1, 2]) {
    await click('#folder-entry-remove-form [type=submit]');
    await assert(`${calls('folder-file-remove')}.length === ${go} && ${text('.dialog .message')} === 'Part of it is erased. Remove it again to go on.' && document.querySelector('.dialog [name=confirm]').value === '2025'`, 'A part of a large folder keeps the dialog and the name');
  }
  await click('#folder-entry-remove-form [type=submit]');
  await assert(`${closed} && ${calls('folder-file-remove')}.length === 3 && !${files}.includes('2025')`, 'And the person goes on to the end');
  await visit(tools, 'few', 'fixture.folders.goes = 1');
  await click('[data-action=folder-purge]');
  await type(tools, 'confirm', 'Old scans');
  await click('#folder-purge-form [type=submit]');
  await assert(`${text('.dialog .message')}.startsWith('Part of it is erased. Choose Erase now again') && document.querySelector('.dialog [name=confirm]').value === 'Old scans'`, 'Erase now keeps its dialog too');
  await click('#folder-purge-form [type=submit]');
  await assert(`${closed} && !document.querySelector('[data-removed-folders]')`, 'Until all of it is erased');
  await js('fixture.folders.goes = 0');
}

async function checkHidden(tools) {
  const {assert} = tools;
  for (const [hidden, words] of [[1, 'One system file here is not shown.'], [3, '3 system files here are not shown.']]) {
    await openFirst(tools, `fixture.folders.all[0].top = {entries: {}, hidden: ${hidden}}`);
    await assert(`${files}.includes('${words}') && !${files}.includes('Nothing is in here yet')`, 'A directory with only system files is not empty');
  }
  await openFirst(tools, 'fixture.folders.all[0].top.hidden = 2');
  await assert(`${files}.includes('2024') && ${files}.includes('2 system files here are not shown.')`, 'Beside other files it is told too');
  for (const hidden of ['0', 'null']) {
    await openFirst(tools, `fixture.folders.all[0].top = {entries: {}, hidden: ${hidden}}`);
    await assert(`${files}.includes('Nothing is in here yet.') && !${files}.includes('system file')`, 'Without them an empty directory is empty');
  }
}

async function checkFailedList(tools) {
  const {js, click, assert} = tools;
  await visit(tools, 'busy', `fixture.failFolders = {folders: 'The shared folders are unavailable.'}`);
  await relock(tools);
  await assert(`${main}.includes('The folders could not be read.') && !!document.querySelector('main [data-action=bring-open]') && !!document.querySelector('[data-bring-state=copying] [data-action=bring-pause]') && !!document.querySelector('[data-action=bring-cancel]')`, 'Without the list of folders a running copy keeps its controls');
  await assert(`${text('[data-bring-job]')}.includes('a folder whose name could not be read') && !${main}.includes('not there any more') && !${main}.includes('No folders yet')`, 'And the page does not say that its folder is gone');
  await looks(tools, 'folders-failed');
  await click('[data-action=bring-pause]');
  await assert(`!!document.querySelector('[data-bring-state=paused]')`, 'They work');
  await click('main [data-action=bring-open]');
  await click('[data-action=bring-another]');
  await click('[data-action=bring-drive]');
  await assert(`${text('[data-bring-into]')}.includes('The folders could not be read.')`, 'The choice of a folder says why it is empty');
  await js('delete fixture.failFolders');
  await settled(tools);
}

async function checkSystemFolders(tools) {
  const {click, assert} = tools;
  await visit(tools, 'few', `fixture.folderJob('ready', {check: fixture.checkedCopy({leftCount: 1, left: [{path: '$RECYCLE.BIN', code: 'system'}]})})`);
  await click('main [data-action=bring-open]');
  await assert(`${text('[data-left-out]')}.includes('$RECYCLE.BINIt belongs to the system of the old drive, such as its bin.')`, 'A system folder of the old drive has its own reason');
}

/** The session reads at most 65,536 bytes for one request, and a letter can be more than one byte. */
async function checkLongRequest(tools) {
  const {js, click, assert} = tools;
  const missing = text('#bring-missing');
  // Each click draws the page again, so the clicks go in groups that one command of the browser has time for.
  const toggle = async (from, to) => {
    for (let at = from; at < to; at += 50) await js(`for (let at = ${at}; at < ${Math.min(at + 50, to)}; at++) document.querySelectorAll('[data-bring-tick]')[at].click()`);
  };
  const parts = (count, letter) => `Object.fromEntries(Array.from({length: ${count}}, (_, at) => String(at).padStart(3, '0') + '${letter}'.repeat(100)).map(name => [name, {name, kind: 'folder', entries: {}}]))`;
  for (const [letter, over, under] of [['x', 600, 400], ['é', 400, 250]]) {
    await visit(tools, 'few', `fixture.folders.page = 1000; fixture.folders.source.entries.photos.entries = ${parts(over, letter)}`);
    await click('main [data-action=bring-open]');
    await click('[data-action=bring-drive]');
    await click('[data-bring-tick][data-key=photos]');
    await js(`{ const field = document.querySelector('#bring-folder'); field.value = fixture.folders.all[0].id; field.dispatchEvent(new Event('change', {bubbles: true})); }`);
    await click('[data-action=bring-directory][data-key=photos]');
    await toggle(0, over);
    await assert(`${missing}.startsWith('Choose fewer parts') && document.querySelector('[data-action=bring-check]').disabled && document.querySelectorAll('[data-bring-tick]:not(:checked)').length === ${over}`, `A request that is too long is told before it is sent, and nothing is lost: ${letter}`);
    await assert(`document.querySelectorAll('[data-bring-summary] small').length === 6 && ${text('[data-bring-summary]')}.includes('And ${over - 5} more')`, 'Many parts do not push the reason away');
    if (letter === 'x') await tools.shot('bring-too-long');
    await toggle(under, over);
    await assert(`!document.querySelector('#bring-missing') && !document.querySelector('[data-action=bring-check]').disabled`, 'With fewer parts it can go on');
    await click('[data-action=bring-check]');
    await assert(`${last('bring-start')}.items[0].skip.length === ${under}`, 'And all of them are sent');
  }
}
