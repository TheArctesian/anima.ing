import {keyboard} from './backups.mjs';
import {FITS, looks} from './looks.mjs';

/** The Folders page and the page of one folder: states, files, restore points, and each change that asks first. */
export const text = selector => `(document.querySelector(${JSON.stringify(selector)})?.textContent ?? '')`;
export const calls = op => `fixture.folders.calls.filter(call => call.op === '${op}')`;
const main = text('main');
const dialog = text('.dialog');
const closed = `document.querySelector('.overlay').hidden`;
const last = op => `${calls(op)}.at(-1)?.args`;
const named = name => `fixture.folders.all.find(entry => entry.name === ${JSON.stringify(name)})`;
const HOSTILE = '<img data-untrusted-name src=x onerror=alert(1)>';

export async function checkFolders(tools) {
  const {js, click, assert, cmd} = tools;
  await cmd('Emulation.setDeviceMetricsOverride', {width: 1280, height: 800, deviceScaleFactor: 1, mobile: false});
  await assert(`fixture.folderOperations.every(op => Object.hasOwn(fixture.operations, op))`, 'The session publishes each operation of Folders and Bring over');
  await checkStates(tools);
  await checkList(tools);
  await checkFiles(tools);
  await checkChanges(tools);
  await checkTypedNames(tools);
  await checkPoints(tools);
  await checkMany(tools);
  await checkFocus(tools);
  await js('fixture.useFolders()');
  await click('nav [data-page=Overview]');
}

export async function visit({js, click, until}, name = 'few', code = '') {
  await js(`delete fixture.failFolders; delete fixture.folderDelays; fixture.useFolders('${name}'); ${code}`);
  await click('nav [data-page=Overview]');
  await click('nav [data-page=Folders]');
  await until('fixture.pending === 0');
}
/** With the button of the header, which takes no click while a dialog is open. */
export async function relock(tools) {
  await tools.click('header [data-action=lock]');
  await unlock(tools);
}
export async function unlock({js, assert}) {
  await js(`document.querySelector('[name=password]').value = 'synthetic'; document.querySelector('#unlock-form').requestSubmit()`);
  await assert(`${closed} && fixture.pending === 0`, 'The console opens again');
}
const open = async (tools, name) => {
  await tools.js(`document.querySelector('[data-key="' + ${named(name)}.id + '"]').click()`);
  await tools.assert(`${text('main h1')} === ${JSON.stringify(name)} && fixture.pending === 0`, `The page of ${name} opens`);
};
/** Types into a field of the dialog as a person does, over what is there. */
export const type = ({js}, field, value) => js(`{ const input = document.querySelector('.dialog [name=${field}]'); input.focus(); input.value = ${JSON.stringify(value)}; }`);

async function checkStates(tools) {
  const {js, click, assert} = tools;
  await visit(tools, 'few');
  await js('fixture.folderDelays = {folders: 500}');
  await relock({...tools, assert: async () => {}});
  await assert(`${main}.includes('Reading the folders…') && !${main}.includes('No folders yet')`, 'While the folders are read the page says so');
  await assert(`document.querySelectorAll('.folder-row').length === 3`, 'Then the folders are there');
  await js(`delete fixture.folderDelays; fixture.failFolders = {folders: 'The shared folders are unavailable.'}`);
  await click('main [data-action=folders-refresh]');
  await assert(`${main}.includes('The last check failed. What you see is from ') && document.querySelectorAll('.folder-row').length === 3`, 'A failed read keeps the last folders and says so');
  await relock(tools);
  await assert(`${main}.includes('The folders could not be read. The shared folders are unavailable.') && !${main}.includes('No folders yet') && !document.querySelector('main [data-action=folder-create]')`, 'Without any answer the page never looks empty');
  await js(`fixture.failFolders = {folders: 'This version of Anima OS does not have shared folders.'}`);
  await relock(tools);
  await assert(`!!document.querySelector('[data-folders-unsupported]') && !${main}.includes('could not be read')`, 'Without the program the page says that this system has no folders');
  await js(`delete fixture.failFolders; window.folderKinds = {...fixture.operations}; for (const op of fixture.folderOperations) delete fixture.operations[op]; fixture.folders.calls = []`);
  await relock(tools);
  await assert(`!!document.querySelector('[data-folders-unsupported]') && !fixture.folders.calls.length`, 'An older system says so and is asked for nothing');
  await js(`fixture.operations.folders = 'background'`);
  await relock(tools);
  await assert(`document.querySelectorAll('div.folder-row').length === 3 && !document.querySelector('main button.folder-row, main [data-action=folder-create], main [data-action=bring-open], main [data-action=folder-purge]') && ${main}.includes('can show the folders and cannot change them')`, 'A system that can only list them offers nothing that it cannot do');
  await js('fixture.operations = folderKinds');
  await relock(tools);
  await visit(tools, 'none');
  await assert(`${main}.includes('No folders yet') && document.querySelectorAll('main [data-action=folder-create]').length === 1 && !document.querySelector('[data-removed-folders]')`, 'An empty server says what to do first');
  await looks(tools, 'folders-empty');
}

async function checkList(tools) {
  const {js, assert} = tools;
  await visit(tools, 'busy', `fixture.folders.all[2].usedBytes = null; fixture.folders.all[3].name = ${JSON.stringify(HOSTILE)}`);
  await assert(`${main}.includes('212.4 GiB of 500.0 GiB') && ${main}.includes('1.9 TiB of 2.0 TiB · nearly full')`, 'Each folder has its size and its limit');
  await assert(`${main}.includes('Used space not known · limit 50.0 GiB') && !!document.querySelector('.fill.unknown')`, 'An unknown size is not shown as zero');
  await assert(`${text('.folder-row .folder-point')}.startsWith('Last restore point: yesterday, 20:00') && ${main}.includes('No restore points')`, 'Each folder has its last restore point');
  await assert(`!document.querySelector('[data-untrusted-name]') && ${main}.includes(${JSON.stringify(HOSTILE)})`, 'The name of a folder is text');
  await assert(`${text('[data-removed-folders]')}.includes('Old scans') && ${text('[data-removed-folders]')}.includes('Uses 14.2 GiB') && ${text('[data-removed-folders]')}.includes('Files in Removed still use space')`, 'Removed is apart and says that it uses space');
  await assert(`!/30 days|every day|daily|every night/i.test(${main}) && !/undefined|null|NaN|Invalid/.test(${main})`, 'The page promises no run that is switched off, and has no empty value');
  await assert(`${text('main [data-action=sharing-open]')}.includes('Nobody can open a folder yet')`, 'The way to Sharing says that nobody can open a folder yet');
  await assert(`!!document.querySelector('[data-bring-jobs] progress') && ${text('[data-bring-jobs]')}.includes('42%')`, 'A copy that runs is on the page');
  await js(`fixture.folders.all[3].name = 'Music'`);
  await visit(tools, 'busy');
  await looks(tools, 'folders');
  await visit(tools, 'few', `for (const entry of fixture.folders.all) entry.list = entry.list.map(point => ({...point, createdAt: null}))`);
  await assert(`${text('.folder-row .folder-point')} === 'Last restore point: time not known'`, 'A point without a time says so');
  await assert(`!${calls('folder-details')}.length`, 'The list is one read, without one more for each folder');
  await visit(tools, 'few', 'fixture.folders.oldList = true');
  await assert(`${text('.folder-row .folder-point')} === '3 restore points' && ${main}.includes('No restore points') && !${main}.includes('Last restore point')`, 'An older answer without the time says nothing about it');
}

async function checkFiles(tools) {
  const {js, click, assert, until} = tools;
  const files = text('[data-files]');
  await visit(tools, 'few', `fixture.folders.all[0].top.entries['${HOSTILE}'] = {name: '${HOSTILE}', kind: 'file', bytes: null, changedAt: null}; fixture.folders.all[0].top.unreadable = 2`);
  await open(tools, 'Family photos');
  await assert(`[...document.querySelectorAll('.file-row strong')].slice(0, 3).map(name => name.textContent).join() === '2024,2025,Scans' && ${files}.includes('3.6 GiB') && ${files}.includes('2.0 KiB')`, 'The files have their sizes, folders first');
  await assert(`${files}.includes('Size not known') && ${files}.includes('A link or a special file') && ${files}.includes('2 names here cannot be shown')`, 'What is not known or not listed is said');
  await assert(`!document.querySelector('[data-untrusted-name]') && ${files}.includes(${JSON.stringify(HOSTILE)})`, 'The name of a file is text');
  await js(`[...document.querySelectorAll('[data-action=folder-entry]')].find(button => button.dataset.key.startsWith('<img')).click()`);
  await click('.dialog [data-action=folder-entry-rename]');
  await assert(`!document.querySelector('[data-untrusted-name]') && document.querySelector('.dialog [name=name]').value === ${JSON.stringify(HOSTILE)}`, 'It is text in the dialogs and in the field too');
  await click('.dialog [data-action=close]');
  await click('[data-files] [data-key="2025"]');
  await assert(`document.activeElement.matches('[data-files-place]') && ${files}.includes('Summer') && ${text('main h1')} === 'Family photos'`, 'A directory opens on the same page, with the focus on its place');
  await click('[data-files] [data-key="2025/Summer"]');
  await assert(`${last('folder-files')}.path === '2025/Summer' && ${files}.includes('lake.jpg')`, 'The path is built from the open directories');

  await click('[data-action=folder-directory-new]');
  await type(tools, 'name', 'a/b');
  await click('#folder-directory-form [type=submit]');
  await assert(`${dialog}.includes('Type a name without “/”.') && !${calls('folder-make-directory')}.length`, 'A name cannot be a path');
  await type(tools, 'name', 'Boats');
  await click('#folder-directory-form [type=submit]');
  await assert(`${closed} && ${last('folder-make-directory')}.path === '2025/Summer/Boats' && document.activeElement.dataset.key === '2025/Summer/Boats'`, 'A new directory is made where the person is, and has the focus');
  await click('[data-action=folder-entry][data-key="2025/Summer/lake.jpg"]');
  await click('.dialog [data-action=folder-entry-rename]');
  await type(tools, 'name', 'Boats');
  await click('#folder-entry-rename-form [type=submit]');
  await assert(`${dialog}.includes('already has this name') && document.querySelector('.dialog [name=name]').value === 'Boats' && document.activeElement.name === 'name'`, 'A refused name keeps what was typed');
  await type(tools, 'name', 'morning.jpg');
  await click('#folder-entry-rename-form [type=submit]');
  await assert(`${closed} && ${files}.includes('morning.jpg') && document.activeElement.dataset.key === '2025/Summer/morning.jpg'`, 'The file has its new name and the focus');
  await click('[data-action=folder-entry][data-key="2025/Summer/morning.jpg"]');
  await click('.dialog [data-action=folder-entry-move]');
  await assert(`document.querySelector('.dialog [data-action=folder-move-here]').disabled`, 'The place where it is now is no move');
  await click('.dialog [data-action=folder-move-open][data-key="2025"]');
  await click('.dialog [data-action=folder-move-open][data-key=""]');
  await click('.dialog [data-action=folder-move-open][data-key="2024"]');
  await assert(`${text('[data-move-place]')} === 'To: 2024'`, 'The person walks to the new place');
  await click('.dialog [data-action=folder-move-here]');
  await assert(`${closed} && ${last('folder-move-file')}.to === '2024/morning.jpg' && !${files}.includes('morning.jpg')`, 'The file moves');

  await visit(tools, 'few');
  await open(tools, 'Family photos');
  await js(`fixture.failFolders = {'folder-files': 'The server is busy.'}`);
  await click('[data-files] [data-key="Scans"]');
  await assert(`${files}.includes('The files could not be read. The server is busy.') && !${files}.includes('Nothing is in here yet')`, 'A failed read of a directory does not look empty');
  await js('delete fixture.failFolders');
  await click('[data-action=folder-files-again]');
  await assert(`${files}.includes('Nothing is in here yet.')`, 'An empty directory says so');
  await visit(tools, 'few', `fixture.folders.page = 40; fixture.folders.all[2].top.entries = Object.fromEntries(Array.from({length: 95}, (_, at) => 'page ' + String(at).padStart(3, '0') + '.pdf').map(name => [name, {name, kind: 'file', bytes: 9, changedAt: null}]))`);
  await open(tools, 'Papers');
  await assert(`document.querySelectorAll('.file-row').length === 40`, 'A long directory comes in pages');
  await click('[data-action=folder-files-more]');
  await assert(`document.querySelectorAll('.file-row').length === 80 && document.activeElement.dataset.key === 'page 040.pdf'`, 'More files come below, with the focus on the first new one');
  await click('[data-action=folders-refresh]');
  await until('fixture.pending === 0');
  await assert(`document.querySelectorAll('.file-row').length === 80`, 'A refresh keeps the pages that were open');
  await click('[data-action=folder-files-more]');
  await assert(`document.querySelectorAll('.file-row').length === 95 && !document.querySelector('[data-action=folder-files-more]')`, 'The last page ends the list');
}

async function checkChanges(tools) {
  const {js, click, assert, until} = tools;
  await visit(tools, 'few');
  await click('main [data-action=folder-create]');
  await assert(`${dialog}.includes('no app and no person can open it') && ${dialog}.includes('free on the system drive')`, 'A new folder is private at first');
  await type(tools, 'name', 'A:B');
  await click('#folder-create-form [type=submit]');
  await assert(`${dialog}.includes('A name cannot have “:” in it.') && !${calls('folder-create')}.length`, 'A name that the server refuses is told before');
  await type(tools, 'name', 'films');
  await type(tools, 'limit', '250');
  await click('#folder-create-form [type=submit]');
  await assert(`${dialog}.includes('Something else already has this name.') && document.querySelector('.dialog [name=name]').value === 'films' && document.querySelector('.dialog [name=limit]').value === '250'`, 'A refused folder keeps the name and the limit that were typed');
  await looks(tools, 'folders-refused');
  await type(tools, 'name', 'Recipes');
  await click('#folder-create-form [type=submit]');
  await assert(`${closed} && ${last('folder-create')}.limitBytes === 250 * 1024 ** 3 && ${text('[data-folder-told]')} === '“Recipes” is ready.' && ${text('[data-home-status]')} === '“Recipes” is ready.' && document.querySelectorAll('.folder-row').length === 4`, 'The folder is made and told');
  await open(tools, 'Recipes');
  await click('main [data-action=folder-rename]');
  await type(tools, 'name', 'Cooking');
  await click('#folder-rename-form [type=submit]');
  await assert(`${closed} && ${text('main h1')} === 'Cooking' && document.activeElement.dataset.action === 'folder-rename'`, 'The new name is on the page, and the focus is where it was');
  await click('main [data-action=folder-limit]');
  await assert(`document.querySelector('.dialog [name=limit]').value === '250'`, 'The limit starts from the present one');
  await type(tools, 'limit', '0.5');
  await js(`document.querySelector('.dialog [name=limit]').removeAttribute('min')`);
  await click('#folder-limit-form [type=submit]');
  await assert(`${dialog}.includes('Type a limit of at least 1 GiB.') && !${calls('folder-set-limit')}.length`, 'A limit that is too small is refused');
  await type(tools, 'limit', '300');
  await click('#folder-limit-form [type=submit]');
  await assert(`${closed} && ${text('[data-space]')}.includes('of 300.0 GiB')`, 'The limit changes');
  await until('fixture.pending === 0');
}

/** Each change that takes something away needs the exact name, and sends nothing before. */
async function checkTypedNames(tools) {
  const {js, click, assert} = tools;
  const asks = async (form, op, name, args) => {
    for (const wrong of ['', name.toLowerCase(), `${name} `]) {
      await type(tools, 'confirm', wrong);
      await js(`document.querySelector('.dialog [name=confirm]').required = false`);
      await click(`#${form} [type=submit]`);
      await assert(`!${calls(op)}.length && !${closed} && ${dialog}.includes('This is not the name. Type it exactly as it is shown.') && document.querySelector('.dialog [name=confirm]').value === ${JSON.stringify(wrong)}`, `${op} does nothing with the name “${wrong}”`);
    }
    await type(tools, 'confirm', name);
    await click(`#${form} [type=submit]`);
    await assert(`${closed} && ${calls(op)}.length === 1 && ${last(op)}.confirm === ${JSON.stringify(name)} && ${last(op)}.confirmed === true && ${args}`, `${op} goes on with the right name`);
  };
  await visit(tools, 'few');
  await open(tools, 'Family photos');
  await js(`document.querySelector('[data-action=folder-entry][data-key="Album list.txt"]').click()`);
  await click('.dialog [data-action=folder-entry-remove]');
  await asks('folder-entry-remove-form', 'folder-file-remove', 'Album list.txt', `${last('folder-file-remove')}.path === 'Album list.txt' && document.activeElement.matches('[data-files-place]')`);
  await assert(`(() => {
    const main = document.body.appendChild(document.createElement('div'));
    const pages = AnimaPages.create({main, reduced: () => true});
    const place = told => '<p>' + told + '</p><div data-files-place tabindex="-1">Photos</div>';
    try {
      pages.show('Folders', place('before'));
      main.querySelector('[data-files-place]').focus();
      pages.show('Folders', place('after'));
      return main.textContent.startsWith('after') && document.activeElement === main.querySelector('[data-files-place]');
    } finally {
      main.remove();
      document.querySelector('.page-content [data-files-place]').focus();
    }
  })()`, 'The place of the list keeps the focus when the page is drawn again');
  await click('[data-point] [data-action=folder-point-remove]');
  await asks('folder-point-remove-form', 'folder-point-remove', 'Family photos', `document.querySelectorAll('[data-point]').length === 2`);
  await click('.folder-actions [data-action=folder-remove]');
  await assert(`${dialog}.includes('Its files stay there and still use space.')`, 'Remove says that the files still use space');
  await asks('folder-remove-form', 'folder-remove', 'Family photos', `${text('main h1')} === 'Folders' && ${text('[data-removed-folders]')}.includes('Family photos')`);
  await js(`document.querySelector('[data-action=folder-undelete][data-key="' + ${named('Family photos')}.id + '"]').click()`);
  await assert(`${calls('folder-undelete')}.length === 1 && !${text('[data-removed-folders]')}.includes('Family photos') && ${text('[data-folder-told]')}.includes('is back')`, 'Put back brings it to the list again');
  await click('[data-action=folder-purge]');
  await assert(`${dialog}.includes('It cannot be undone.')`, 'Erase now says what it means');
  await asks('folder-purge-form', 'folder-purge', 'Old scans', `!document.querySelector('[data-removed-folders]')`);
  // A Mac writes é as two codes, and a keyboard types one.
  await visit(tools, 'few', `fixture.folders.all[2].name = 'Cafe\\u0301'`);
  await js(`document.querySelector('[data-key="' + fixture.folders.all[2].id + '"]').click()`);
  await assert(`fixture.pending === 0 && !!document.querySelector('[data-files]')`, 'The folder opens');
  await click('.folder-actions [data-action=folder-remove]');
  await type(tools, 'confirm', 'Caf\u00e9');
  await click('#folder-remove-form [type=submit]');
  await assert(`${closed} && ${last('folder-remove')}.confirm === 'Cafe\\u0301'`, 'The same name in other codes is the same name');
}

async function checkPoints(tools) {
  const {js, click, assert} = tools;
  await visit(tools, 'few', `fixture.folders.all[0].list[1] = {...fixture.folders.all[0].list[1], kind: 'daily', complete: false}`);
  await open(tools, 'Family photos');
  const points = text('[data-points]');
  await assert(`${points}.includes('On the same drive, so this is not a backup.') && ${points}.includes('Not complete') && document.querySelectorAll('[data-point]').length === 3`, 'The points say that they are no backup, and which one is not complete');
  await assert(`[...document.querySelectorAll('.folder-actions button')].map(button => button.textContent.trim()).join() === 'Rename,Change the limit,Refresh,Remove'`, 'Remove is the last action of the page');
  await assert(`[...document.querySelectorAll('[data-action=folder-entry]')].every(button => button.offsetHeight >= 44 && button.offsetWidth >= 44 && button.tabIndex === 0 && getComputedStyle(button).borderTopColor === 'rgba(0, 0, 0, 0)' && button.getAttribute('aria-label').startsWith('Change '))`, 'The action of a file is quiet, and is still a full target with a name');
  await looks(tools, 'folder');
  await click('[data-action=folder-point-add]');
  await assert(`document.querySelectorAll('[data-point]').length === 4 && document.activeElement.dataset.action === 'folder-point-add' && ${text('[data-point] strong')}.startsWith('today, ')`, 'A new point is first, and the focus stays');
  await click('[data-point] [data-action=folder-point-restore]');
  await assert(`${dialog}.includes('go into a new folder. This folder does not change') && /^Family photos \\(restored \\d{4}-\\d\\d-\\d\\d\\)$/.test(document.querySelector('.dialog [name=name]').value)`, 'A restore makes a new folder with a name of its own');
  await click('#folder-restore-form [type=submit]');
  await assert(`${closed} && ${last('folder-point-restore')}.point === fixture.folders.all[0].list.at(-1).id && fixture.folders.all.length === 5 && ${text('main h1')} === 'Family photos'`, 'The restore does not change the folder');
  await js(`fixture.folders.all[0].list = Array.from({length: 20}, (_, at) => ({...fixture.folders.all[0].list[0], id: 'point-' + at}))`);
  await click('[data-action=folders-refresh]');
  await assert(`document.querySelectorAll('[data-point]').length === 6`, 'Many points are cut');
  await click('[data-action=folder-points-all]');
  await assert(`document.querySelectorAll('[data-point]').length === 20`, 'And can be shown');
  await visit(tools, 'few', `fixture.failFolders = {'folder-details': 'The server is busy.'}`);
  await open(tools, 'Family photos');
  await assert(`${main}.includes('This folder could not be read. The server is busy.') && !${main}.includes('There is no restore point yet')`, 'A failed read of a folder does not look like no points');
}

async function checkMany(tools) {
  const {js, assert, cmd, shot} = tools;
  const long = 'Holiday-photos-and-films-of-the-whole-family-since-nineteen-eigh';
  await visit(tools, 'many', `fixture.folders.all[0].name = '${long}'; fixture.folders.all[0].top.entries['${'very-long-name-'.repeat(16)}.jpg'] = {name: '${'very-long-name-'.repeat(16)}.jpg', kind: 'file', bytes: 1, changedAt: null}`);
  await assert(`document.querySelectorAll('.folder-row').length === 100 && ${main}.includes('100 folders')`, 'A hundred folders are listed');
  for (const width of [1280, 640, 320]) {
    await cmd('Emulation.setDeviceMetricsOverride', {width, height: 800, deviceScaleFactor: 1, mobile: false});
    await assert(FITS, `A long name of a folder fits ${width} pixels`);
  }
  await shot('folders-many-320');
  await open(tools, long);
  await assert(FITS, 'A long name of a file fits 320 pixels');
  await js(`document.querySelector('.file-row [data-action=folder-entry]').click()`);
  await assert(`!${closed} && ${FITS}`, 'And its dialog');
  await tools.click('.dialog [data-action=close]');
  await cmd('Emulation.setDeviceMetricsOverride', {width: 1280, height: 800, deviceScaleFactor: 1, mobile: false});
}

async function checkFocus(tools) {
  const {js, assert, until} = tools;
  const keys = keyboard(tools);
  await visit(tools, 'few');
  await js(`document.querySelector('nav [data-page=Folders]').focus()`);
  await keys.enter(`main .folder-row`);
  await assert(`document.activeElement.matches('h1') && document.activeElement.textContent === 'Family photos'`, 'With the keyboard the folder opens on its title');
  await until('fixture.pending === 0');
  await keys.reach('[data-action=folder-entry][data-key="Grandma at the lake.jpg"]');
  await js(`fixture.folders.all[0].top.entries['0 first.txt'] = {name: '0 first.txt', kind: 'file', bytes: 1, changedAt: null}; window.scrolled = document.querySelector('main').scrollTop; AnimaTestRefresh = document.querySelector('[data-action=folders-refresh]'); AnimaTestRefresh.click()`);
  await assert(`${text('[data-files]')}.includes('0 first.txt') && document.activeElement.dataset.key === 'Grandma at the lake.jpg' && document.querySelector('main').scrollTop === scrolled`, 'After a refresh the focus is on the same file, also when the list moved');
  await keys.enter('[data-action=folder-entry]');
  await keys.escape();
  await assert(`${closed} && document.activeElement.dataset.key === 'Grandma at the lake.jpg'`, 'A closed dialog gives the focus back to the file');
  await js(`document.querySelector('nav [data-page=Folders]').focus()`);
  await keys.enter('[data-action=folder-home]');
  await assert(`document.activeElement.dataset.key === fixture.folders.all[0].id && ${text('main h1')} === 'Folders'`, 'The way back ends on the folder that was open');
  await until('fixture.pending === 0');
}
