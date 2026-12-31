import {keyboard} from './backups.mjs';
import {calls, relock, text, type, visit} from './folders.mjs';
import {FITS, looks} from './looks.mjs';

/** Bring over: the source, the sign-in, the choice, the check, the copy, and a password that leaves no trace. */
const PASSWORD = 'Zebra-7341-Quilt-0098-Lantern';
const plant = `fixture.folders.passwordCodes = ${JSON.stringify([...PASSWORD].map(letter => letter.charCodeAt(0)))}`;
const main = text('main');
const dialog = text('.dialog');
const closed = `document.querySelector('.overlay').hidden`;
const started = `${calls('bring-start')}.at(-1)?.args`;
const tick = path => `[data-bring-tick][data-key="${path}"]`;

export async function checkBringOver(tools) {
  const {js, click} = tools;
  await checkSources(tools);
  await checkChoice(tools);
  await checkServer(tools);
  await checkJobs(tools);
  await js('fixture.useFolders()');
  await click('nav [data-page=Overview]');
}

async function bring(tools, code = '') {
  await visit(tools, 'few', code);
  await tools.click('main [data-action=bring-open]');
  await tools.until('fixture.pending === 0');
}

async function checkSources(tools) {
  const {js, click, assert, until} = tools;
  await bring(tools, `fixture.folders.drives[1].name = '<img data-untrusted-name>'`);
  const drives = text('[data-bring-drives]');
  await assert(`document.activeElement.textContent === 'Bring over' && ${main}.includes('Nothing is changed or erased on the old drive or server.')`, 'The page opens on its title and says that the source stays');
  await assert(`document.querySelectorAll('[data-source]').length === 3 && document.querySelectorAll('[data-source] button').length === 2 && ${drives}.includes('a Mac formatted this way')`, 'A drive that cannot be used says why');
  await assert(`!document.querySelector('[data-untrusted-name]') && ${drives}.includes('<img data-untrusted-name>')`, 'The name of a drive is text');
  await bring(tools);
  await looks(tools, 'bring-sources');
  await js(`fixture.folderDelays = {'bring-sources': 2500}`);
  // The click of the runner waits until nothing is asked any more, and this is about the time before.
  await js(`document.querySelector('[data-action=bring-look]').click(); document.querySelector('[data-action=bring-address]').click()`);
  await type(tools, 'address', '8.8.8.8');
  await js(`document.querySelector('#bring-address-form').requestSubmit()`);
  await assert(`${dialog}.includes('not on your home network') && fixture.folders.calls.at(-1).op === 'bring-probe' && document.querySelector('[data-action=bring-look]').matches('[aria-disabled=true]')`, 'A drive that wakes up slowly does not hold back a form');
  await click('.dialog [data-action=close]');
  await js('delete fixture.folderDelays');
  await until(`!document.querySelector('[data-action=bring-look]').matches('[aria-disabled=true]')`);
  await js('fixture.folders.drives = []');
  await click('[data-action=bring-look]');
  await assert(`${drives}.includes('No drive was found.')`, 'Without a drive the page says so');
  await js(`fixture.failFolders = {'bring-sources': 'The server is busy.'}`);
  await click('[data-action=bring-look]');
  await assert(`${drives}.includes('The last look failed, so this list can be old. The server is busy.')`, 'A failed look is told');
  await relock(tools);
  await click('main [data-action=bring-open]');
  await assert(`${drives}.includes('The drives could not be read. The server is busy.') && !${drives}.includes('No drive was found')`, 'Without an answer the list does not look empty');
  await js(`fixture.failFolders = {'bring-status': 'The server is busy.'}`);
  await click('main [data-action=folders-refresh]');
  await assert(`${main}.includes('The last check of the copies failed, so this can be old.')`, 'A failed check of the copies is told');
  await relock(tools);
  await assert(`${main}.includes('The copies could not be read.')`, 'Copies that could not be read are told');
  await js(`fixture.failFolders = {'bring-status': 'This version of Anima OS cannot bring files over.'}`);
  await click('nav [data-page=Folders]');
  await until('fixture.pending === 0');
  await assert(`!document.querySelector('main [data-action=bring-open]') && !${main}.includes('could not be read')`, 'A system that cannot bring files over does not offer it');
}

async function checkChoice(tools) {
  const {js, click, assert} = tools;
  const keys = keyboard(tools);
  await bring(tools);
  await click('[data-action=bring-drive]');
  await assert(`document.activeElement.matches('[data-files-place]') && document.querySelector('[data-action=bring-check]').disabled && ${text('#bring-missing')} === 'Tick at least one folder.'`, 'The folders of the drive are there, and nothing is ticked');
  await keys.space(tick('photos'));
  await assert(`document.activeElement.matches('${tick('photos')}') && document.activeElement.checked && ${text('#bring-missing')} === 'Choose the folder that receives them.'`, 'A tick with the keyboard keeps the focus');
  await click('[data-action=bring-directory][data-key=photos]');
  await assert(`[...document.querySelectorAll('[data-bring-tick]')].every(box => box.checked)`, 'The parts of a ticked folder come over');
  await assert(`!${main}.includes('stay behind. To bring them')`, 'In a ticked folder no file is lost');
  await click(tick('photos/cache'));
  await assert(`${text('[data-bring-summary]')}.includes('Without photos/cache') && !document.querySelector('[data-action=bring-directory][data-key="photos/cache"]')`, 'A part can stay behind');
  await click('[data-action=bring-directory][data-key=""]');
  await assert(`${main}.includes('Comes over, without some parts')`, 'The folder above says that a part is missing');
  await js(`{ const field = document.querySelector('#bring-folder'); field.focus(); field.value = fixture.folders.all[0].id; field.dispatchEvent(new Event('change', {bubbles: true})); }`);
  await assert(`document.activeElement.id === 'bring-folder' && document.activeElement.value === fixture.folders.all[0].id && !document.querySelector('[data-action=bring-check]').disabled`, 'The folder that receives them stays chosen');
  await looks(tools, 'bring-choice');
  await click('[data-bring-into] [data-action=folder-create]');
  await type(tools, 'name', 'From the old drive');
  await click('#folder-create-form [type=submit]');
  await assert(`${closed} && document.querySelector('#bring-folder').selectedOptions[0].textContent === 'From the old drive' && document.querySelector('${tick('photos')}').checked`, 'A folder that is made here is chosen, and the ticks stay');
  await js(`fixture.failFolders = {'bring-start': 'There is not enough space in the folder.'}`);
  await click('[data-action=bring-check]');
  await assert(`${dialog}.includes('There is not enough space') && ${calls('bring-start')}.length === 1`, 'A refused start says why');
  await click('.dialog [data-action=close]');
  await assert(`document.querySelector('${tick('photos')}').checked`, 'And keeps the choice');
  await js('delete fixture.failFolders');
  await click('[data-action=bring-check]');
  await assert(`${calls('bring-start')}.length === 2 && ${calls('bring-start')}[0].args.requestId === ${started}.requestId && JSON.stringify(${started}.source) === '{"kind":"drive","id":"usb-1"}' && JSON.stringify(${started}.items) === '[{"path":"photos","skip":["photos/cache"]}]'`, 'The same choice is sent again as the same request');
  await assert(`!!document.querySelector('[data-bring-state=checking]') && !document.querySelector('[data-bring-pick]')`, 'The check is on the page');
  await assert(`(() => { const {tick, untick, stateOf, refusal} = AnimaBringChoice; let items = tick(tick([], 'a/b'), 'a'); items = untick(untick(items, 'a/b/c'), 'a/b');
    const held = stateOf(items, 'a/b/c').state; items = tick(items, 'a/b');
    return held === 'held' && JSON.stringify(items) === '[{"path":"a","skip":[]}]' && stateOf(items, 'ab').state === 'off' && refusal(tick(tick([], 'a/Photos'), 'b/photos')).includes('“photos”') && !refusal(tick([], 'a'))
      && refusal([{path: 'a', skip: Array(1001).fill('a/b')}]).startsWith('Leave out at most 1,000 parts') && !refusal([{path: 'a', skip: Array(1000).fill('a/b')}]); })()`, 'Ticks above and below each other never overlap');
  await bring(tools, `fixture.folders.source.entries = Object.fromEntries(Array.from({length: 101}, (_, at) => 'f' + at).map(name => [name, {name, kind: 'folder', entries: {}}]))`);
  await click('[data-action=bring-drive]');
  await js(`for (let at = 0; at < 101; at++) document.querySelector('[data-bring-tick][data-key="f' + at + '"]').click()`);
  await assert(`${text('#bring-missing')} === 'Tick at most 100 folders for one copy. You ticked 101.' && document.querySelector('[data-action=bring-check]').disabled`, 'Too many folders are told before the check');
  await click(tick('f7'));
  await assert(`${text('#bring-missing')} === 'Choose the folder that receives them.'`, 'A hundred are accepted');
  await checkWhole(tools);
  await bring(tools, `fixture.folders.page = 2`);
  await click('[data-action=bring-drive]');
  await click('[data-action=bring-more]');
  await assert(`document.querySelectorAll('[data-bring-tick]').length === 4 && document.activeElement.matches('${tick('photos')}') && !document.querySelector('[data-action=bring-more]')`, 'More folders come below, with the focus on the first new one');
  await bring(tools, `fixture.folders.source.entries = {}; `);
  await click('[data-action=bring-drive]');
  await assert(`${text('[data-bring-pick]')}.includes('There is no folder in here.') && !!document.querySelector('[data-bring-tick][data-key=""]')`, 'An empty drive says so');
  await js(`fixture.failFolders = {'bring-browse': 'The drive or the old server is not connected any more.'}`);
  await click('[data-action=bring-again]');
  await click('[data-action=bring-drive]');
  await assert(`${text('[data-bring-pick]')}.includes('This place could not be read. The drive or the old server is not connected any more.')`, 'A drive that went away does not look empty');
}

/** Everywhere that the page can keep text. The fixture has the password as numbers only. */
async function noPassword({js, cmd, listen, consoleText}, moment) {
  await Bun.sleep(80);
  const held = await js(`[document.documentElement.outerHTML, ...[...document.querySelectorAll('input')].map(field => field.value + field.defaultValue), JSON.stringify({...localStorage}), JSON.stringify({...sessionStorage}),
    location.href, String(getSelection()), JSON.stringify(fixture.folders), JSON.stringify(fixture.calls)].join('\\n')`);
  const memory = [];
  listen('HeapProfiler.addHeapSnapshotChunk', ({chunk}) => memory.push(chunk));
  await cmd('HeapProfiler.collectGarbage');
  await cmd('HeapProfiler.takeHeapSnapshot', {reportProgress: false});
  const places = {page: held, console: consoleText.join('\n'), memory: memory.join('')};
  if (places.memory.length < 100_000) throw Error('The memory of the page was not read');
  for (const [where, content] of Object.entries(places)) if (content.includes(PASSWORD)) throw Error(`The password is still in the ${where} ${moment}`);
}
const unseen = `!document.documentElement.outerHTML.includes(${JSON.stringify(PASSWORD)}) && ![...document.querySelectorAll('input')].some(field => field.value.includes(${JSON.stringify(PASSWORD)}))`;

async function signIn(tools, name, password) {
  await type(tools, 'name', name);
  await tools.js(`document.querySelector('.dialog [name=password]').focus()`);
  await tools.cmd('Input.insertText', {text: password});
  await tools.click('#bring-sign-in-form [type=submit]');
}

async function checkWhole(tools) {
  const {js, click, assert, shot} = tools;
  await bring(tools);
  await click('[data-action=bring-drive]');
  await click(tick('films'));
  await click('[data-action=bring-directory][data-key=photos]');
  await click(tick('photos/2023'));
  await assert(`${main}.includes('Files that are here and in no folder stay behind. To bring them, tick “photos” itself.')`, 'In an open folder that is not ticked the page says which files stay');
  await click('[data-action=bring-directory][data-key=""]');
  await assert(`!${main}.includes('in no folder stay behind') && !document.querySelector('${tick('')}').checked`, 'A drive has no such note, because all of it can be ticked');
  await click(tick(''));
  await assert(`[...document.querySelectorAll('[data-bring-tick]')].every(box => box.checked) && document.querySelectorAll('[data-bring-summary] li').length === 1 && ${text('[data-bring-summary] strong')} === 'Everything on this drive'`, 'The whole drive takes the place of the other ticks');
  await click(tick('homes'));
  await click('[data-action=bring-directory][data-key=photos]');
  await click(tick('photos/cache'));
  await js(`{ const field = document.querySelector('#bring-folder'); field.value = fixture.folders.all[0].id; field.dispatchEvent(new Event('change', {bubbles: true})); }`);
  await click('[data-action=bring-directory][data-key=""]');
  await shot('bring-whole-dark');
  await click('[data-action=bring-check]');
  await assert(`JSON.stringify(${started}.items) === '[{"path":"","skip":["homes","photos/cache"]}]'`, 'It goes as one item with the parts that stay');
  await assert(`${text('[data-bring-job]')}.includes('Everything on this drive') && ${text('[data-bring-skipped]')} === 'Without homes, photos/cache'`, 'And the check names both');
}

async function checkServer(tools) {
  const {js, click, assert, cmd} = tools;
  const reach = async () => {
    await click('[data-action=bring-address]');
    await type(tools, 'address', '192.168.1.20');
    await click('#bring-address-form [type=submit]');
  };
  await bring(tools, plant);
  await click('[data-action=bring-address]');
  await type(tools, 'address', '8.8.8.8');
  await click('#bring-address-form [type=submit]');
  await assert(`${dialog}.includes('not on your home network') && document.querySelector('.dialog [name=address]').value === '8.8.8.8' && !document.querySelector('.dialog [name=password]')`, 'A refused address stays in the field');
  await js('fixture.folders.signIn = false');
  await type(tools, 'address', '192.168.1.20');
  await click('#bring-address-form [type=submit]');
  await assert(`${closed} && ${text('[data-bring-pick]')}.includes('films') && !document.querySelector('${tick('')}')`, 'A server that is open to all asks for no sign-in');
  await js('fixture.folders.signIn = true');
  await click('[data-action=bring-again]');
  await reach();
  await assert(`${text('.dialog h2')} === 'Sign in to the old server' && fixture.folders.signIns.at(-1).password === null && document.querySelector('.dialog [name=password]').type === 'password' && ${text('.dialog .message')} === ''`, 'The sign-in comes for the refusal of the server, and does not blame a person who typed nothing yet');
  const asked = await js(`${calls('bring-browse')}.length`);
  await type(tools, 'name', 'sam');
  await js(`document.querySelector('.dialog [name=password]').value = 'é'.repeat(129)`);
  await click('#bring-sign-in-form [type=submit]');
  await assert(`${dialog}.includes('This password is too long.') && ${calls('bring-browse')}.length === ${asked} && document.activeElement.name === 'password'`, 'A password of more than 256 bytes is told before it is sent');
  await js(`document.querySelector('.dialog [name=password]').value = 'é'.repeat(128)`);
  await click('#bring-sign-in-form [type=submit]');
  await assert(`${calls('bring-browse')}.length === ${asked} + 1 && ${dialog}.includes('did not accept this name and password')`, 'One of 256 bytes is sent');
  await looks(tools, 'bring-sign-in');
  await signIn(tools, 'sam', `${PASSWORD}x`);
  await assert(`${dialog}.includes('did not accept this name and password') && document.querySelector('.dialog [name=name]').value === 'sam' && document.querySelector('.dialog [name=password]').value === '' && document.activeElement.name === 'password' && ${unseen}`, 'A wrong password empties its field and keeps the name');
  await js(`fixture.folderDelays = {'bring-browse': 300}`);
  await type(tools, 'name', 'sam');
  await js(`document.querySelector('.dialog [name=password]').focus()`);
  await cmd('Input.insertText', {text: PASSWORD});
  const emptied = await js(`(async () => { document.querySelector('#bring-sign-in-form').requestSubmit(); await new Promise(done => setTimeout(done, 60)); return fixture.pending > 0 && document.querySelector('.dialog [name=password]').value === ''; })()`);
  if (!emptied) throw Error('The password leaves its field before the server answers');
  await assert(`${closed} && fixture.pending === 0 && ${text('[data-bring-pick]')}.includes('photos') && ${unseen}`, 'The right password opens the shared folders and is nowhere on the page');
  await js('delete fixture.folderDelays');
  await click(tick('photos'));
  await js(`{ const field = document.querySelector('#bring-folder'); field.value = fixture.folders.all[0].id; field.dispatchEvent(new Event('change', {bubbles: true})); }`);
  await click('[data-action=bring-check]');
  await assert(`${started}.source.password === true && ${started}.source.name === 'sam' && fixture.folders.signIns.at(-1).password === true && !!document.querySelector('[data-bring-state=checking]')`, 'The check starts with the sign-in');
  await noPassword(tools, 'after the check started');

  for (const [moment, leave] of [['after leaving the page', () => click('nav [data-page=Network]')], ['after a lock', () => js('consoleBridge.lock()')]]) {
    await bring(tools, plant);
    await reach();
    await signIn(tools, 'sam', PASSWORD);
    await assert(`${closed} && ${text('[data-bring-pick]')}.includes('photos')`, 'The person is signed in');
    await leave();
    await noPassword(tools, moment);
  }
  await js(`document.querySelector('[name=password]').value = 'synthetic'; document.querySelector('#unlock-form').requestSubmit()`);
  await assert(`${closed} && fixture.pending === 0`, 'The console opens again');
}

async function checkJobs(tools) {
  const {js, click, assert, until} = tools;
  const card = text('[data-bring-job]');
  await visit(tools, 'few', `fixture.folderJob('ready')`);
  await assert(`${card}.includes('The check is done. Nothing is copied yet.') && ['Files48,210', 'Size182.6 GiB', 'Free space287.6 GiB', '3 things stay behind', 'It is a link to another place.', 'From 192.168.1.20 into Family photosphotos, filmsWithout photos/cache'].every(part => ${card}.includes(part))`, 'The check says how much there is, the space, and what stays behind and why');
  await click('main [data-action=bring-open]');
  await js(`document.querySelector('[data-left-out]').open = true`);
  await looks(tools, 'bring-check');
  await click('[data-action=bring-approve]');
  await assert(`${calls('bring-approve')}.length === 1 && !!document.querySelector('[data-bring-state=copying]') && document.activeElement.closest('[data-bring-job]')`, 'Start copying starts it, and the focus stays on the copy');
  await js(`fixture.folders.jobs[0].done = {files: 20100, bytes: 76.7 * 1024 ** 3}`);
  await assert(`${card}.includes('42%') && document.querySelector('[data-bring-job] progress').value === 42 && ${card}.includes('20,100 of 48,210') && ${text('[data-bring-skipped]')} === 'Without photos/cache'`, 'The progress moves without a click');
  await looks(tools, 'bring-progress');
  await click('nav [data-page=Overview]');
  await relock(tools);
  await click('nav [data-page=Folders]');
  await assert(`${card}.includes('42%') && ${card}.includes('This goes on when you leave this page.')`, 'After the page was closed the copy is there again');
  await click('[data-action=bring-pause]');
  await assert(`!!document.querySelector('[data-bring-state=paused]') && ${card}.includes('42%') && document.activeElement.closest('[data-bring-job]') && ${text('[data-action=bring-resume]')} === 'Go on' && !${card}.includes('This goes on when')`, 'Pause holds the copy');
  await click('[data-action=bring-resume]');
  await assert(`!!document.querySelector('[data-bring-state=copying]')`, 'And it goes on');
  await click('[data-action=bring-cancel]');
  await assert(`${dialog}.includes('The old copy is not changed.') && !${calls('bring-cancel')}.length`, 'Cancel asks first');
  await click('.dialog [data-action=bring-stop]');
  await assert(`${closed} && ${text('[data-bring-job] h3')} === 'Cancelling' && !document.querySelector('[data-bring-job] .actions button')`, 'The program needs a moment to stop');
  await assert(`!!document.querySelector('[data-bring-state=cancelled]') && ${calls('bring-cancel')}.length === 1`, 'Then it stops');
  await click('[data-action=bring-dismiss]');
  await assert(`!document.querySelector('[data-bring-job]')`, 'It can go from the list');

  await visit(tools, 'few', `fixture.folderJob('done', {done: {files: 48207, bytes: 182.6 * 1024 ** 3}})`);
  await assert(`${text('[data-bring-job] h3')} === 'Done. 3 things stayed behind. The old copy is still there.' && ![...document.querySelectorAll('[data-bring-job] button')].some(button => /delete|erase/i.test(button.textContent))`, 'The end says that the old copy is there, and offers no way to delete it');
  await click('[data-bring-job] [data-action=folder-open]');
  await assert(`${text('main h1')} === 'Family photos'`, 'The folder opens from the copy');
  await visit(tools, 'few', `fixture.folderJob('ready', {check: fixture.checkedCopy({fits: false, freeBytes: 1024 ** 3})})`);
  await assert(`${card}.includes('This does not fit.') && ${card}.includes('Then choose Start copying.') && !!document.querySelector('[data-action=bring-approve]')`, 'What does not fit can start after the person made space');
  await visit(tools, 'few', `fixture.folderJob('interrupted', {check: fixture.checkedCopy({fits: false, freeBytes: 0}), error: {code: 'no_space', message: 'There is not enough space in the folder.'}})`);
  await assert(`${card}.includes('Then choose Go on.') && !!document.querySelector('[data-action=bring-resume]')`, 'A full folder keeps the copy and says how to go on');
  await visit(tools, 'few', `fixture.folderJob('ready', {check: fixture.checkedCopy({fits: null, freeBytes: null, left: [], leftCount: 0})})`);
  await assert(`${card}.includes('It is not known whether this fits.') && ${card}.includes('Size not known') && ${card}.includes('Nothing was left out') && !!document.querySelector('[data-action=bring-approve]')`, 'An unknown space is told');
  await visit(tools, 'few', `fixture.folderJob('failed', {error: {code: 'no_space', message: 'There is not enough space in the folder.'}})`);
  await assert(`${card}.includes('There is not enough space') && !document.querySelector('[data-action=bring-resume]') && !!document.querySelector('[data-action=bring-dismiss]')`, 'A copy that failed says why and does not offer to go on');
  await visit(tools, 'few', `fixture.folderJob('failed', {skipped: ['<img data-untrusted-name>', ...Array.from({length: 99}, (_, at) => 'part ' + at)], folder: 'gone', error: {code: 'x', message: '<img data-untrusted-name> went away.'}, from: {kind: 'drive', name: '<img data-untrusted-name>'}, check: fixture.checkedCopy({leftCount: 900, left: [{path: '<img data-untrusted-name>', code: 'new-code'}]})})`);
  await click('main [data-action=bring-open]');
  await assert(`!document.querySelector('[data-untrusted-name]') && ${card}.includes('went away.') && ${card}.includes('a folder that is not there any more') && ${card}.includes('899 more are not listed') && ${text('[data-bring-skipped]')} === 'Without <img data-untrusted-name>, part 0, part 1, part 2, part 3 and at least 95 more' && ${card}.includes('New code')`, 'Names and reasons of a copy are text, and a new code is shown');
  for (const [lost, words] of [[1, 'One copy could not be read.'], [3, '3 copies could not be read.']]) {
    await visit(tools, 'few', `fixture.folders.lost = ${lost}`);
    await assert(`${text('[data-bring-jobs]')}.includes('${words}')`, 'A copy whose record is damaged is told on the page Folders');
    await click('main [data-action=bring-open]');
    await assert(`${text('[data-bring-jobs]')}.includes('${words}')`, 'And on the page Bring over');
  }
  for (const lost of [0, null]) {
    await visit(tools, 'few', `fixture.folders.lost = ${lost}`);
    await assert(`!document.querySelector('[data-bring-jobs]')`, 'Without one there is no such line');
  }
  await visit(tools, 'few', `fixture.folderJob('interrupted', {done: null})`);
  await assert(`${card}.includes('Stopped before the end') && !!document.querySelector('[data-action=bring-resume]') && !/undefined|null|NaN/.test(${main})`, 'A copy that a restart stopped can go on');
  for (const state of ['checking', 'surprise']) {
    await visit(tools, 'few', `fixture.folderJob('${state}')`);
    await assert(`!!document.querySelector('[data-bring-state=${state}]') && ${FITS} && !/undefined|null|NaN/.test(${main})`, `The state ${state} is shown`);
  }
  await until('fixture.pending === 0');
}
