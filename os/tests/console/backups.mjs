import {reopen} from './home.mjs';

/** The Backups page with the samples of the backup program: states, set-up, recovery key, restore, takeover. */
const PLACE = '0199b1c2-7a10-7c3e-8f21-5d0e6a9b4c11';
const KEY = 'ANMA-PLNT-9Q7X-KEEP-N0WH-ERE5-ZZ42-7777';
const text = selector => `(document.querySelector(${JSON.stringify(selector)})?.textContent ?? '')`;
const state = `document.querySelector('[data-backup-state]')`;
const title = text('[data-backup-state] strong');
const dialogTitle = text('.dialog h2');
const calls = op => `fixture.backups.calls.filter(call => call.op === '${op}')`;

/** The state word of each sample, the words of the page, and the one button that is the next step. */
const states = [
  ['healthy', 'ok', 'Backed up ', 'good', null],
  ['running', 'running', 'A copy is being made', 'quiet', 'backup-cancel'],
  ['away', 'target_away', 'The backup drive is not plugged in', 'warning', 'backups-refresh'],
  ['late', 'late', 'The last good copy is too old', 'warning', 'backups-refresh'],
  ['failed', 'failed', 'The last copy failed', 'down', 'backup-choose'],
  ['incomplete', 'incomplete', 'The last copy is not complete', 'warning', 'backup-run'],
  ['needs-person', 'needs_person', 'The backup drive needs you', 'warning', 'backups-refresh'],
  ['no-place', 'not_set_up', 'Nothing is backed up yet', 'warning', 'backup-choose'],
  ['clock-behind', 'failed', 'The last copy failed', 'down', null],
  ['partly-tested', 'ok', 'Backed up ', 'good', null],
  ['not-tested', 'not_tested', 'The copies are not fully tested', 'warning', 'backup-test'],
  ['test-failed', 'test_failed', 'The last test restore failed', 'down', 'backup-test'],
  ['needs-key', 'not_set_up', 'Nothing is backed up yet', 'warning', 'backup-key-new'],
];

/** The page reads every ten seconds. A refresh during such a read joins it, and can show what was there before a change. */
const REFRESH = 'main [data-action=backups-refresh]';
const settled = tools => ({...tools, async click(selector) {
  if (selector === REFRESH) await tools.until('fixture.pending === 0');
  await tools.click(selector);
}});

export async function checkBackups(given) {
  const tools = settled(given);
  const {js, click, assert, cmd} = tools;
  await cmd('Runtime.enable');
  await cmd('Emulation.setDeviceMetricsOverride', {width: 1280, height: 800, deviceScaleFactor: 1, mobile: false});
  await js(`fixture.useBackups('healthy'); fixture.busyServer(); fixture.home.backups = {state: 'unsupported'};
    window.backupKinds = Object.entries(fixture.operations).filter(([op]) => op.startsWith('backup-'));
    for (const [op] of backupKinds) delete fixture.operations[op]`);
  await reopen(tools, true);
  await assert(`${text('[data-home-backups]')}.startsWith('Not set up')`, 'Home says that this system cannot make copies');
  const card = await js(text('[data-home-backups]'));
  await click('nav [data-page=Backups]');
  await assert(`${state}?.dataset.backupState === 'unsupported' && ${JSON.stringify(card)}.startsWith(${state}.textContent) && !${calls('backup-status')}.length`,
    'A system that cannot make copies says so, with the words of Home, and asks for nothing');
  await js('Object.assign(fixture.operations, Object.fromEntries(backupKinds))');
  await reopen(tools, true);
  await js(`fixture.failBackups = Object.keys(fixture.operations).filter(op => op.startsWith('backup-')); fixture.backupsAbsent = true`);
  await click('nav [data-page=Backups]');
  await assert(`${state}?.dataset.backupState === 'unsupported' && ${JSON.stringify(card)}.startsWith(${state}.textContent) && !${text('main')}.includes('could not be checked')`,
    'Without the backup program the page says the words of Home');
  await js('delete fixture.failBackups; delete fixture.backupsAbsent');
  await click('nav [data-page=Overview]');

  await checkStates(tools);
  await checkDoubt(tools);
  await checkSetup(tools);
  await checkSecret(tools);
  await checkWork(tools);
  await checkSentWork(tools);
  await checkNames(tools);
  await checkRestore(tools);
  await checkReplacement(tools);
  await checkForgotten(tools);
  await checkLostKey(tools);
  await checkLocked(tools);
  await checkTests(tools);
  await checkPhone(tools);
  await js(`fixture.useBackups('healthy'); fixture.home.backups = fixture.homeBackups()`);
  await click('nav [data-page=Overview]');
}

/** Opens the page on a fresh sample. Each code runs after the sample is set. */
async function visit({js, click, until}, name, code = '') {
  await js(`fixture.useBackups('${name}'); ${code}; fixture.home.backups = fixture.homeBackups()`);
  await click('nav [data-page=Overview]');
  await click('main [data-action=home-refresh]');
  await until('fixture.pending === 0');
  const home = await js(`({title: ${text('[data-home-backups] strong')}, tone: document.querySelector('[data-home-backups]').dataset.homeBackups, all: ${text('[data-home-backups]')}})`);
  await click('nav [data-page=Backups]');
  await until('fixture.pending === 0');
  return home;
}

async function checkStates(tools) {
  const {js, assert, shot} = tools;
  for (const [name, code, words, tone, step] of states) {
    const home = await visit(tools, name);
    await assert(`${state}?.dataset.backupState === '${code}' && ${title}.startsWith('${words}') && ${state}.dataset.tone === '${tone}'`, `The state ${name} has its words and tone`);
    await assert(`(${state}.querySelector('button')?.dataset.action ?? null) === ${JSON.stringify(step)} && ${state}.querySelectorAll('button').length <= 1`, `The state ${name} has one next step`);
    await assert(`${title} === ${JSON.stringify(home.title)} && '${home.tone}' === '${tone}'`, `Home says the same as the page for ${name}`);
    await assert(`${text('[data-not-covered]')}.includes('Immich, Jellyfin') && ${state}.textContent.includes('2 apps and the agent workspaces are not backed up yet.')
      && ${JSON.stringify(home.all)}.includes('How many things are not backed up yet is not known.')`, `What is not backed up is always beside the state ${name}`);
    await assert(`${text('main')}.split('How many there are is not known').length === 2 && [...document.querySelectorAll('[data-not-covered] .row')].find(row => row.textContent.includes('is not known')).textContent.trim().startsWith('Agent workspaces')`, `Only the unknown kind is called not known, and once, for ${name}`);
    await assert(`!/virtual machine/i.test(${text('main')} + ${JSON.stringify(home.all)})`, `No kind that this system cannot have is named for ${name}`);
    await assert(`!/not backed up yet|removed them/i.test(${text('[data-not-covered]')}) && ['Old scans', 'Folders in Removed stay there. Nothing deletes them by itself.', 'In Removed'].every(part => ${text('[data-not-covered]')}.includes(part))`, `A row says only what the title does not for ${name}`);
    await assert(`fixture.backups.status.things.filter(entry => entry.reason === 'no_space').every(entry => { const {drive} = fixture.backups.status.places.find(place => place.id === entry.place); return drive.freeBytes < drive.sizeBytes / 100 && fixture.backups.places.candidates.find(other => other.fileSystem === drive.fileSystem).freeBytes === drive.freeBytes; })`, `The reason "not enough space" has a nearly full drive in ${name}`);
    await assert(`document.querySelectorAll('main .primary').length <= 1 && ${state}.textContent.includes('Next try: ') === ${['failed', 'incomplete'].includes(code) && name !== 'clock-behind'}`, `The state ${name} has one main button and names a new try`);
    await assert(`!/undefined|null|NaN|Invalid/.test(${text('main')})`, `The state ${name} has no empty value`);
    await shot(`backups-${name}-1280x800`);
  }
  for (const [code, words] of [['waiting', 'The first copy has not started yet'], ['test_failed', 'The last test restore failed'], ['<b>new', 'The state of the copies is not known'], ['constructor', 'The state of the copies is not known']]) {
    const home = await visit(tools, 'healthy', `fixture.backups.status.state = '${code}'`);
    await assert(`${title} === '${words}' && ${state}.dataset.tone !== 'good' && ${JSON.stringify(home.title)} === '${words}'`, `The state word ${code} is never good`);
  }
  await visit(tools, 'away');
  await assert(`document.querySelector('[data-erase-warning]').textContent.includes('can erase a drive that stays plugged in')`, 'The page says what a stolen server can do');
  const counted = await visit(tools, 'healthy', `fixture.backups.plan.notCovered.push({kind: 'machines', why: 'not_backed_up_yet', names: ['router-vm']}); fixture.backups.plan.notCovered.find(entry => entry.kind === 'workspaces').names = ['site']`);
  await assert(`${text('[data-not-covered]')}.includes('router-vm') && ${state}.textContent.includes('2 apps, 1 agent workspace and 1 virtual machine are not backed up yet.') && ${JSON.stringify(counted.all)}.includes('4 things are not backed up yet.') && !${text('main')}.includes('is not known')`, 'A named virtual machine is listed, and each kind has its count');
  const home = await visit(tools, 'healthy', `fixture.backups.plan.notCovered = fixture.backups.plan.notCovered.map(entry => entry.names === null ? {...entry, names: []} : entry)`);
  await assert(`${state}.textContent.includes('2 apps are not backed up yet.') && ${JSON.stringify(home.all)}.includes('2 things are not backed up yet.')`, 'Home and the page count the same');
  await visit(tools, 'healthy', `fixture.backups.plan.notCovered.push({kind: 'machines', why: 'not_backed_up_yet', names: null})`);
  await assert(`!/virtual machine/i.test(${text('main')})`, 'A kind without names that this system cannot have is not listed');
  await visit(tools, 'failed');
  await assert(`${state}.querySelector('button').textContent.trim() === 'Choose another drive' && ${state}.textContent.includes('There was not enough space for ' + fixture.backups.status.things[1].name + '.') && ${text('main')}.includes('2.9 GiB free of 1.8 TiB')`, 'A full drive leads to another drive');
  await visit(tools, 'failed', `fixture.backups.status.things[1].reason = 'target_away'; fixture.backups.status.places.unshift({...fixture.backups.status.places[0], id: 'second', name: 'Red drive'}); fixture.backups.status.places[1].state = 'away'`);
  await assert(`${state}.textContent.includes('Plug in Blue drive. ') && ${state}.querySelector('button').dataset.action === 'backups-refresh'`, 'A drive that is away is named, also beside a drive that is there');
  await assert(`(() => { const glyph = button => button.querySelector('.glyph')?.getAttribute('style'); const mine = glyph(document.querySelector('nav [data-page=Backups]'));
    return mine && [...document.querySelectorAll('nav button, main button')].filter(button => glyph(button) === mine).length === 1; })()`, 'The menu entry has an icon of its own');
  await js(`fixture.home.needsYou.value.items = [{id: 'backup-test-failed', severity: 'warning', page: 'backups', count: 1}]`);
  await tools.click('nav [data-page=Overview]');
  await tools.click('main [data-action=home-refresh]');
  await assert(`document.querySelector('[data-needs] [data-page=Backups]')?.textContent.startsWith('The last test restore failed')`, 'A failed test is a need that opens Backups');
  await js(`fixture.home.needsYou.value.items = [{id: 'backup-failed', severity: 'problem', page: 'backups', count: 1}]; fixture.home.jobs.value.attention = [{...fixture.home.jobs.value.attention[0], kind: 'backup'}]`);
  await tools.click('nav [data-page=Overview]');
  for (const [kind, apart] of [['backup', false], ['backup-test', false], ['backup-cleanup', false], ['backup-restore', true]]) {
    await js(`fixture.home.jobs.value.attention[0].kind = '${kind}'`);
    await tools.click('main [data-action=home-refresh]');
    await tools.until('fixture.pending === 0');
    await assert(`document.querySelector('[data-needs] [data-page=Backups]')?.textContent.startsWith('The last copy failed') && !!document.querySelector('[data-needs] [data-action=job-show]') === ${apart}`,
      `Beside the need of the backups, a failed ${kind} is ${apart ? 'a need of its own' : 'not a second one'}`);
  }
  await js(`fixture.busyServer()`);
}

/** The word "ok" alone never makes the page green. */
async function checkDoubt(tools) {
  const {js, click, assert, until} = tools;
  const status = 'fixture.backups.status';
  for (const [why, code] of [
    ['an old copy', `${status}.things.forEach(entry => { entry.copiedAt -= 3 * 86400; })`], ['one old copy', `${status}.things[1].copiedAt -= 3 * 86400`],
    ['no copy', `${status}.things[0].copiedAt = null`], ['a copy from the future', `${status}.things.forEach(entry => { entry.copiedAt += 3 * 86400; })`],
    ['nothing copied', `${status}.things = []`], ['a thing that is not good', `${status}.things[1].state = 'incomplete'`],
    ['a part left out by accident', `fixture.backups.plan.things[0].leftOut = [{name: 'Videos', why: 'It could not be read.', intended: false}]`],
    ['a failed test', `${status}.places[0].test.state = 'failed'`], ['a held cleanup', `${status}.places[0].cleanup.state = 'held'`],
  ]) {
    await visit(tools, 'healthy', code);
    await assert(`${state}.dataset.tone !== 'good' && !document.querySelector('[data-backup-state] .tone-good')`, `The page is not green with ${why}`);
  }
  await assert(`document.querySelector('[data-held]').textContent.includes('No old copy is deleted until you agree')`, 'A held cleanup is told in plain words');
  await click('[data-action=backup-cleanup]');
  await assert(`${text('.dialog')}.includes('cannot come back') && !${calls('backup-cleanup-agree')}.length`, 'The cleanup asks first');
  await click('.dialog [data-action=backup-agree]');
  await assert(`${calls('backup-cleanup-agree')}[0]?.args.confirmed === true && !document.querySelector('[data-held]') && document.querySelector('.overlay').hidden`, 'The cleanup goes on after a yes');

  await visit(tools, 'healthy');
  await assert(`${state}.dataset.tone === 'good'`, 'A recent complete copy is green');
  await js(`fixture.failBackups = ['backup-status']`);
  await click(REFRESH);
  await assert(`${text('main .notice')}.startsWith('The last check failed. What you see is from ') && ${state}.dataset.tone === 'warning'`, 'A failed read keeps the last answer, says so, and is not green');
  await click('header [data-action=lock]');
  await js(`document.querySelector('[name=password]').value = 'synthetic'; document.querySelector('#unlock-form').requestSubmit()`);
  await assert(`${text('main')}.includes('The backups could not be checked. The backups are unavailable. Do not rely on them until they can be checked.') && !${state}`, 'Without any answer the page claims nothing');
  await js(`fixture.failBackups = ['backup-plan', 'backup-jobs', 'folders']`);
  await click(REFRESH);
  await assert(`${state}?.dataset.backupState === 'ok' && ${text('[data-not-covered]')}.includes('Immich')`, 'Without the plan the page still says what is not backed up');
  await js('delete fixture.failBackups');
  await until('fixture.pending === 0');
}

/** Real key presses: Tab until the wanted control has the focus, then Enter. */
export function keyboard({js, cmd}) {
  const press = async (key, code, keyCode, modifiers = 0, typed) => {
    for (const type of ['keyDown', 'keyUp']) await cmd('Input.dispatchKeyEvent', {type, key, code, windowsVirtualKeyCode: keyCode, modifiers, ...type === 'keyDown' && typed ? {text: typed} : {}});
  };
  const reach = async selector => {
    for (let step = 0; step < 90; step++) {
      if (await js(`!!document.activeElement?.matches(${JSON.stringify(selector)}) && !document.activeElement.closest('[inert]')`)) return;
      await press('Tab', 'Tab', 9);
    }
    throw Error(`The keyboard does not reach ${selector}`);
  };
  return {
    reach, escape: () => press('Escape', 'Escape', 27), type: value => cmd('Input.insertText', {text: value}),
    enter: async selector => { await reach(selector); await press('Enter', 'Enter', 13, 0, '\r'); await Bun.sleep(80); },
    space: async selector => { await reach(selector); await press(' ', 'Space', 32, 0, ' '); },
  };
}

const plant = key => `fixture.backups.keyCodes = ${JSON.stringify([...key].map(letter => letter.charCodeAt(0)))}`;

async function checkSetup(tools) {
  const {js, assert} = tools;
  const keys = keyboard(tools);
  await visit(tools, 'no-place', `${plant(KEY)}; fixture.backups.places.candidates[1].model = '<img data-untrusted-drive>'; fixture.backups.places.candidates[1].holdsCopies = false`);
  await keys.enter('main [data-action=backup-choose]');
  await assert(`${dialogTitle} === 'Choose a drive' && ${text('.dialog')}.includes('Nothing on the drive is erased') && ${text('.dialog')}.includes('Samsung T7') && / free/.test(${text('.dialog')})`, 'The list says the model, size and free space, and that nothing is erased');
  await assert(`!document.querySelector('[data-drive="3"] button') && ${text('[data-drive="3"]')}.includes('This server uses it for itself') && !document.querySelector('[data-drive="2"] button')`, 'The drive of the system cannot be chosen');
  await assert(`!document.querySelector('[data-untrusted-drive]') && ${text('.dialog')}.includes('<img data-untrusted-drive>')`, 'The name of a drive is text');
  await keys.enter('[data-drive="0"] [data-action=backup-use]');
  await keys.enter('#backup-place-form button');
  await assert(`${dialogTitle} === 'Write down the recovery key' && document.activeElement.matches('.recovery-key')`, 'The key follows the drive, with the focus on it');
  await assert(`document.querySelectorAll('.recovery-key li').length === 8 && [...document.querySelectorAll('.recovery-key li')].map(item => item.textContent).join('-').length === 39`, 'The key is shown in groups');
  await assert(`${text('.dialog')}.includes('only this once') && ${text('.dialog')}.includes('on paper') && ${text('.dialog')}.includes('nobody can open the copies. Anima cannot either.')`, 'The step says what a lost key means');

  await keys.escape();
  await keyIsGone(tools, 'after stopping half way');
  await assert(`${title} === 'Nothing is backed up yet' && ${state}.textContent.includes('No copies are made until you type the recovery key back') && ${state}.querySelector('button').dataset.action === 'backup-key-type'`, 'A half finished set-up is clear and makes no copies');
  await keys.enter('main .backup-place [data-action=backup-key-new]');
  await assert(`${calls('backup-key-create')}.length === 2 && ${dialogTitle} === 'Write down the recovery key'`, 'A lost paper gives a new key');
  await keys.enter('.dialog [data-action=backup-key-type]');
  await assert(`!document.querySelector('.recovery-key') && ${dialogTitle} === 'Type the recovery key'`, 'The key is not on the screen while it is typed back');
  await keys.reach('.dialog [name=password]');
  await keys.type(KEY.slice(0, -1) + 'X');
  await keys.enter('#backup-key-form button');
  await assert(`${text('.dialog .message')}.includes('This key does not open the copies.') && document.activeElement.name === 'password' && document.activeElement.value === '' && fixture.backups.status.state === 'not_set_up'`, 'A wrong key turns nothing on, and the field is empty again');
  await keys.type(KEY);
  await keys.space('.dialog [data-reveal-password]');
  await keys.enter('#backup-key-form button');
  await assert(`${dialogTitle} === 'The key works' && !document.querySelector('.dialog input')`, 'The right key ends the set-up');
  await keyIsGone(tools, 'after the set-up');
  await keys.enter('.dialog [data-action=close]');
  await assert(`${title} === 'The first copy has not started yet' && ${text('main')}.includes('Next copy: ')`, 'The page then waits for the first copy');
  await js(`fixture.backups.status.places[0].recoveryKey.state = 'ask_again'`);
  await tools.click(REFRESH);
  await assert(`${text('[data-recovery]')}.includes('Check that you still have it') && document.querySelector('[data-recovery] [data-action=backup-key-type]')`, 'The page asks for the key again after a year');
}

/** Everywhere that the page can keep text: the document, fields, storage, the address, the console and its memory. */
async function keyIsGone({js, cmd, listen, consoleText}, moment) {
  await Bun.sleep(60);
  const held = await js(`(() => {
    const fields = [...document.querySelectorAll('input,textarea')].map(field => field.value + field.defaultValue).join('\\n');
    return [document.documentElement.outerHTML, fields, JSON.stringify({...localStorage}), JSON.stringify({...sessionStorage}), location.href, document.title,
      JSON.stringify(history.state), window.name, String(getSelection()), JSON.stringify(fixture.backups.calls), JSON.stringify(fixture.calls)].join('\\n');
  })()`);
  const memory = [];
  listen('HeapProfiler.addHeapSnapshotChunk', ({chunk}) => memory.push(chunk));
  await cmd('HeapProfiler.collectGarbage');
  await cmd('HeapProfiler.takeHeapSnapshot', {reportProgress: false});
  const pages = {document: held, console: consoleText.join('\n'), memory: memory.join('')};
  if (pages.memory.length < 100_000) throw Error('The memory of the page was not read');
  for (const [where, content] of Object.entries(pages)) {
    if (content.includes(KEY) || content.includes(KEY.slice(0, -1) + 'X') || content.includes(KEY.replaceAll('-', '')) || where === 'document' && KEY.split('-').some(group => content.includes(group))) {
      throw Error(`The recovery key is still in the ${where} ${moment}`);
    }
  }
}

/** The key leaves on each way out of the step. */
async function checkSecret(tools) {
  const {js, click, assert} = tools;
  const unlock = async () => {
    await js(`document.querySelector('[name=password]').value = 'synthetic'; document.querySelector('#unlock-form').requestSubmit()`);
    await assert(`document.querySelector('.overlay').hidden && fixture.pending === 0`, 'The console opens again');
  };
  await visit(tools, 'needs-key', plant(KEY));
  await click('main [data-action=backup-key-new]');
  await assert(`document.querySelectorAll('.recovery-key li').length === 8`, 'The key is shown');
  await js('consoleBridge.lock()');
  await keyIsGone(tools, 'after a lock');
  await unlock();
  await assert(`${title} === 'Nothing is backed up yet' && !document.querySelector('.recovery-key')`, 'A lock in the middle leaves no copies and no key');

  await js(`document.querySelector('main [data-action=backup-key-new], main .backup-place [data-action=backup-key-new]').click(); consoleBridge.lock()`);
  await Bun.sleep(150);
  await keyIsGone(tools, 'when the answer comes after a lock');
  await unlock();

  await click('main .backup-place [data-action=backup-key-new]');
  await assert(`document.querySelectorAll('.recovery-key li').length === 8`, 'The key is shown again');
  await js(`document.querySelector('nav [data-page=Network]').inert = false; document.querySelector('nav').inert = false; document.querySelector('nav [data-page=Network]').click()`);
  await keyIsGone(tools, 'after leaving the page');
  await click('nav [data-page=Backups]');

  await click('[data-backup-state] [data-action=backup-key-type]');
  await tools.cmd('Input.insertText', {text: KEY});
  await click('.dialog [data-reveal-password]');
  const fading = await js(`(() => {
    const field = document.querySelector('.dialog [name=password]');
    const typed = field.value.length;
    document.querySelector('.dialog [data-action=close]').click();
    return typed === 39 && field.value === '';
  })()`);
  if (!fading) throw Error('A typed key is emptied at once when its step closes, also while it is shown');
  await keyIsGone(tools, 'after closing the typed key');
}

async function checkWork(tools) {
  const {js, click, assert, until} = tools;
  await visit(tools, 'healthy');
  await click('.page-top [data-action=backup-run]');
  await assert(`JSON.stringify(${calls('backup-run-all')}.map(call => call.args)) === '[{"place":"${PLACE}"}]' && ${title} === 'A copy is being made' && ${state}.textContent.includes('It goes on when you leave this page.')`, 'Back up now starts one job for everything');
  await assert(`document.querySelectorAll('main [data-jobs] .job progress').length === 1 && document.querySelector('main [data-jobs] progress').value === 0 && ${text('main [data-jobs]')}.includes('Backing up') && ['backup-restore', 'backup-test', 'backup-cleanup'].map(kind => AnimaJobs.render({state: 'known', value: {active: [{id: 1, kind, state: 'running'}], attention: [], more: 0, complete: true}}).toString()).every((markup, index) => markup.includes(['Bringing files back', 'Testing a backup', 'Tidying old copies'][index]))`, 'The progress comes from the shared list of work');
  await js('fixture.finishThing()');
  await click(REFRESH);
  await assert(`${text('main [data-jobs]')}.includes('1 of 3 done') && document.querySelector('main [data-jobs] progress').value === 33`, 'The progress counts the things');
  await js(`fixture.backups.status.things.forEach(entry => { entry.job = null; entry.state = 'ok'; }); fixture.backups.status.state = 'ok'`);
  await click(REFRESH);
  await assert(`${state}.querySelector('button')?.dataset.action === 'backup-cancel' && !document.querySelector('main [data-action=backup-run]')`, 'Between two things the job still counts as running');
  await js(`Object.assign(fixture.backups.status.things[1], {state: 'running', job: fixture.backups.jobs[0].id}); fixture.finishThing('incomplete'); fixture.finishThing()`);
  await click(REFRESH);
  await assert(`${title} === 'The last copy is not complete' && ${state}.textContent.includes('The last copy of ' + fixture.backups.status.things[1].name + ' missed some files.') && ${calls('backup-run-all')}.length === 1 && !document.querySelector('main [data-jobs]')`, 'The page names the thing that failed, and the others were copied');
  await click('main [data-action=backup-run]');
  await click('[data-backup-state] [data-action=backup-cancel]');
  await assert(`${calls('backup-cancel')}.length === 1 && ${title} === 'The last copy failed' && ${text('main')}.includes('A person stopped it.') && !document.querySelector('main [data-jobs]')`, 'Cancel stops the copy and says so');
  await visit(tools, 'healthy', `fixture.backups.status.places.push({...fixture.backups.status.places[0], id: 'second', name: 'Red drive'}); fixture.backups.status.things.push(...fixture.backups.status.things.map(entry => ({...entry, place: 'second', copiedAt: entry.copiedAt - 86400})))`);
  await click('.page-top [data-action=backup-run]');
  await assert(`${calls('backup-run-all')}[0]?.args.place === 'second' && ${text('main [data-jobs]')}.includes('Red drive')`, 'With two drives, the one with the oldest copy is first');
  await visit(tools, 'failed', `fixture.backups.status.things[0].job = fixture.backups.status.places[0].id; fixture.backups.status.things[0].state = 'running'`);
  await assert(`${title} === 'The last copy failed' && ${state}.querySelector('button').dataset.action === 'backup-cancel' && !document.querySelector('main [data-action=backup-run]')`, 'A copy that runs after a failure can be cancelled, and no second one is offered');
  await visit(tools, 'healthy');
  await click('main [data-action=backup-test]');
  await assert(`${calls('backup-test')}.length === 1 && ${text('[data-test]')}.startsWith('Test restore passed today')`, 'A test can be started');
  await click('main [data-action=backup-forget]');
  await assert(`${text('.dialog')}.includes('The copies stay on the drive. This server stops making copies there, but it can still open them if you add the drive again. Another server needs the recovery key.') && !${calls('backup-place-forget')}.length`, 'Forgetting says that the copies stay, and who can open them');
  await click('.dialog [data-action=backup-agree]');
  await assert(`${calls('backup-place-forget')}[0]?.args.confirmed === true && ${title} === 'Nothing is backed up yet'`, 'The drive is forgotten after a yes');
  await until('fixture.pending === 0');
}

/** The sample is the answer of the session, so the page must find all of its work in it. */
async function checkSentWork(tools) {
  const {js, click, assert} = tools;
  await visit(tools, 'healthy', 'fixture.sampleWork()');
  const work = text('main [data-jobs]');
  await assert(`document.querySelectorAll('main [data-jobs] .job').length === 3 && ['62%', '1 of 3 done', 'Stopped before the end'].every(part => ${work}.includes(part)) && !${work}.includes('Testing a backup')`, 'Running work has its progress, and a restore that stopped is told');
  await assert(`!!document.querySelector('[data-brought-back]') && ${state}.querySelector('button').dataset.action === 'backup-cancel'`, 'A restore of this week is told, and the copy can be cancelled');
  await click('[data-backup-state] [data-action=backup-cancel]');
  await assert(`${calls('backup-cancel')}[0]?.args.job === fixture.sessionSamples['backup-jobs'].jobs.find(row => row.kind === 'backup').id`, 'Cancel names the job of the copy between two things');
  await visit(tools, 'running', `window.answerWork = fixture.answerBackup; fixture.answerBackup = (op, args) => op === 'backup-jobs' ? {value: {...fixture.sessionSamples['backup-jobs'], jobs: [], complete: false}} : answerWork(op, args)`);
  await assert(`${work}.includes('Some work could not be read')`, 'A list that is not complete says so');
  await js('fixture.answerBackup = answerWork');
}

/** The session refuses a name that is too long or has characters that a person cannot see. */
async function checkNames(tools) {
  const {click, assert, js} = tools;
  const accepted = name => `(() => { const name = ${name}; return typeof name === 'string' && name.length > 0 && [...name].length <= 64 && name === name.trim() && !/[\\p{Cc}\\u200e\\u200f\\u202a-\\u202e\\u2066-\\u2069]/u.test(name); })()`;
  const odd = JSON.stringify(`  \u202e${'My \u0007drive '.repeat(12)} `);
  for (const [label, model, start] of [[odd, 'null', 'My drive My drive'], ["' \\u202e '", odd, 'My drive My drive'], ["' '", 'null', '']]) {
    const drive = `Object.assign(fixture.backups.places.candidates[1], {label: ${label}, model: ${model}, holdsCopies: true, problem: null})`;
    await visit(tools, 'no-place', `${plant(KEY)}; fixture.backups.places.places = []; ${drive}`);
    await click('main [data-action=backup-adopt]');
    await click('.dialog [data-drive="1"] [data-action=backup-open]');
    await js(`document.querySelector('#backup-adopt-form [name=password]').value = String.fromCharCode(...fixture.backups.keyCodes); document.querySelector('#backup-adopt-form').requestSubmit()`);
    await assert(`${dialogTitle} === 'What the copies hold'`, 'The step ends');
    await assert(`${accepted(`${calls('backup-adopt')}[0]?.args.name`)} && ${calls('backup-adopt')}[0].args.name.startsWith('${start || 'Earlier copies'}')`, 'The name of an opened drive is one that the session accepts');
    await click('.dialog [data-action=close]');
    await visit(tools, 'no-place', `fixture.backups.places.places = []; ${drive}`);
    await click('main [data-action=backup-choose]');
    await click('.dialog [data-drive="1"] [data-action=backup-use]');
    await click('#backup-place-form button');
    await assert(`${dialogTitle} === 'Write down the recovery key'`, 'The step ends');
    await assert(`${accepted(`${calls('backup-place-add')}[0]?.args.name`)} && ${calls('backup-place-add')}[0].args.name.startsWith('${start || 'Backup drive'}')`, 'The name of an added drive is one that the session accepts');
    await click('.dialog [data-action=close]');
  }
}

async function checkRestore(tools) {
  const {js, click, assert, shot} = tools;
  await visit(tools, 'healthy', `fixture.backups.files.entries[1].name = '<img data-untrusted-file>'; fixture.backups.copies.away = ['${PLACE}']; fixture.backups.copies.copies.push({...fixture.backups.copies.copies[0], thing: 'server'})`);
  await click('.page-top [data-action=backup-restore]');
  await assert(`${text('.dialog .notice')}.startsWith('Blue drive is not plugged in') && ${text('.dialog')}.includes('Your current files do not change.')`, 'Copies that cannot be read are named');
  await click('.dialog [data-action=backup-restore-thing]');
  await assert(`document.querySelectorAll('.dialog [data-action=backup-restore-copy]').length === 3 && ${text('.dialog')}.includes('Not complete: some files are missing from it.')`, 'Each copy has its day, and an incomplete one says so');
  await click('.dialog [data-index="1"][data-action=backup-restore-copy]');
  await click('.dialog [data-action=backup-restore-more-files]');
  await assert(`${calls('backup-files')}.at(-1).args.first === 1000 && ['2026', 'zebra.jpg'].every(name => ${text('.dialog')}.includes(name)) && document.activeElement.getAttribute('aria-label') === 'Choose zebra.jpg' && !document.querySelector('.dialog [data-more]')`, 'Show more adds the rest of a long folder and goes to it');
  await click('.dialog [data-action=backup-restore]');
  await click('.dialog [data-action=backup-restore-thing]');
  await click('.dialog [data-index="1"][data-action=backup-restore-copy]');
  await click('.dialog [data-action=backup-restore-open]');
  await assert(`${text('.backup-path')}.includes('/2026') && !document.querySelector('[data-untrusted-file]') && ${text('.dialog')}.includes('<img data-untrusted-file>4.0 MiB')`, 'A folder opens, and the name of a file is text');
  await click('.dialog [data-action=backup-restore-pick]');
  await assert(`${text('[data-restore-target]')}.includes('It goes into a new shared folder. ') && !${text('.dialog')}.includes('(restored') && ${text('.dialog')}.includes('This copy is not complete') && !/replace/i.test(${text('.dialog')}) && !${calls('backup-restore')}.length`, 'The last step says where the files go and offers no replacement');
  await shot('backup-restore-incomplete', '.dialog [data-restore-target]');
  await click('.dialog [data-action=backup-restore-start]');
  await assert(`JSON.stringify(Object.keys(${calls('backup-restore')}[0]?.args ?? {}).sort()) === '["copy","path","thing"]' && ${calls('backup-restore')}[0].args.path === '/2026/beach.jpg'`, 'The request names the copy and the file');
  await click('.dialog [data-action=close]');
  await assert(`${text('main [data-jobs]')}.includes('Bringing files back') && !document.querySelector('[data-brought-back]')`, 'The restore is in the list of work');
  await js('fixture.finishRestore()');
  await click(REFRESH);
  await assert(`${text('[data-brought-back]')}.includes('“Family photos (restored 2026-12-29)”') && ${text('[data-brought-back]')}.includes('Nothing that you use now was changed.')`, 'The page says in which folder the files are');
  await js(`window.mine = fixture.backups.status.restored.find(entry => entry.job === fixture.backups.jobs[0].id)`);
  const [other, mine] = [`{...mine, job: 'other', name: 'Family photos (restored 2026-12-29 2)'}`, 'mine'];
  await js(`fixture.backups.status.restored = [${other}, ${mine}, ${other}]`);
  await click(REFRESH);
  await assert(`${text('[data-brought-back]')}.includes('“Family photos (restored 2026-12-29)”')`, 'Of two restores with one name, each has the folder of its own job');
  await js(`fixture.backups.status.restored = [${other}]`);
  await click(REFRESH);
  await assert(`${text('[data-brought-back]')}.includes('Where these files are is not known.') && !${text('[data-brought-back]')}.includes('(restored')`, 'Without the record of the job the page names no folder');

  const gone = (index, bytes) => `{...fixture.backups.copies.copies[0], thing: 'folder:gone-${index}', copy: 'c${index}', name: null, bytes: ${bytes}}`;
  await visit(tools, 'healthy', `fixture.backups.copies.copies.push(${gone(1, 5e9)}, ${gone(2, 7e9)}); fixture.backups.copies.more = 3; fixture.backups.copies.unreachable = [{place: 'gone', reason: 'check_failed'}]`);
  await click('.page-top [data-action=backup-restore]');
  await assert(`JSON.stringify(${calls('backup-copies')}.map(call => call.args)) === '[{"newest":true}]' && document.querySelectorAll('.dialog [data-restore-thing]').length === 4 && ${text('.dialog [data-more]')} === '3 things are not shown yet. This version of Anima OS cannot show the rest.' && !document.querySelector('.dialog [data-more] button')`, 'The first list has the newest copy of each thing and says when it is cut');
  await assert(`(() => { const names = [1, 2].map(index => document.querySelector('[data-restore-thing="folder:gone-' + index + '"] strong').textContent);
    return names.every(name => name.startsWith('Folder with no known name, copied ' + AnimaBackupWords.when(fixture.backups.copies.copies[0].at) + ', ')) && names[0].endsWith('4.7 GiB') && names[1].endsWith('6.5 GiB'); })()`, 'Two folders without a name can be told apart');
  await assert(`${text('.dialog .notice')} === 'A drive could not be read, so its copies are missing from this list.The copies did not pass the check.'`, 'A place that cannot be read is told beside the others');
  await click('.dialog [data-restore-thing="folder:gone-2"] button');
  await assert(`${text('.dialog')}.includes('copied ' + AnimaBackupWords.when(fixture.backups.copies.copies[0].at) + ', 6.5 GiB') && ${text('.dialog [data-more]')}.startsWith('3 older copies are not shown yet.')`, 'The list of one thing says when it is cut too');
  await click('.dialog [data-action=close]');
  await checkMore(tools, gone);

  await visit(tools, 'healthy', `fixture.backups.copies.copies = [{...fixture.backups.copies.copies[0], thing: 'server'}]`);
  await click('.page-top [data-action=backup-restore]');
  await click('.dialog [data-restore-thing=server] button');
  await click('.dialog [data-action=backup-restore-copy]');
  await click('.dialog [data-action=backup-restore-all]');
  await assert(`${text('[data-restore-target]')}.includes('that only an administrator can open. The settings in use do not change.') && !${text('.dialog')}.includes('shared folder')`, 'The settings do not go into a shared folder');
  await click('.dialog [data-action=backup-restore-start]');
  await click('.dialog [data-action=close]');
  await js('fixture.finishRestore()');
  await click(REFRESH);
  await assert(`(() => { const {job, path} = fixture.backupSamples['restore-server'].data; const mine = fixture.backups.jobs[0].id;
    return ${text('[data-brought-back=server] .backup-path')} === path.replace(job, mine) && !${text('[data-brought-back]')}.includes('shared folder'); })()`, 'The page says where the settings went, as the program does');
}

async function checkMore(tools, gone) {
  const {js, assert, until} = tools;
  const keys = keyboard(tools);
  const count = name => `document.querySelectorAll('.dialog [data-action=${name}]').length`;
  await visit(tools, 'healthy', `fixture.backups.copies.copies = [${[1, 2, 3, 4, 5].map(index => gone(index, index * 1e9)).join()}, ...fixture.backups.copies.copies.slice(0, 3)]; fixture.backups.part = 2`);
  await keys.enter('.page-top [data-action=backup-restore]');
  await assert(`${count('backup-restore-thing')} === 2 && ${text('.dialog [data-more] p')} === '4 things are not shown yet.'`, 'A list that is cut says how much is left');
  await js(`fixture.failBackups = ['backup-copies']`);
  await keys.enter('.dialog [data-action=backup-restore-more-things]');
  await until('fixture.pending === 0');
  await assert(`${count('backup-restore-thing')} === 2 && ${text('.dialog .message')} === 'The backups are unavailable.' && ${count('backup-restore-more-things')} === 1`, 'When the next part cannot be read, the list stays and can be tried again');
  await js('delete fixture.failBackups');
  await keys.enter('.dialog [data-action=backup-restore-more-things]');
  await assert(`${count('backup-restore-thing')} === 4 && document.activeElement.dataset.index === '2' && ${text('.dialog [data-more] p')} === '2 things are not shown yet.' && JSON.stringify(${calls('backup-copies')}.at(-1).args) === '{"newest":true,"first":2}'`, 'Show more adds the next part and goes to it');
  await keys.enter('.dialog [data-action=backup-restore-more-things]');
  await assert(`${count('backup-restore-thing')} === 6 && !document.querySelector('.dialog [data-more]')`, 'Every thing can be reached');
  await keys.enter('.dialog [data-restore-thing^="folder:0199"] button');
  await assert(`${count('backup-restore-copy')} === 2 && ${text('.dialog [data-more] p')} === '1 older copy is not shown yet.'`, 'The copies of one thing come in parts too');
  await js(`fixture.backups.copies.copies.splice(5, 0, {...fixture.backups.copies.copies[5], copy: 'new'})`);
  await keys.enter('.dialog [data-action=backup-restore-more-copies]');
  await assert(`${count('backup-restore-copy')} === 3 && document.activeElement.dataset.index === '2' && !document.querySelector('.dialog [data-more]')`, 'Every copy can be reached, and none comes twice');
  await keys.escape();
}

async function checkReplacement(tools) {
  const {js, click, assert} = tools;
  await visit(tools, 'no-place', plant(KEY));
  await click('main [data-action=backup-adopt]');
  await assert(`document.querySelectorAll('.dialog [data-drive] button').length === 1 && ${text('[data-drive="0"]')}.includes('No copies of a server are on it.')`, 'Only a drive with copies can be opened');
  await click('.dialog [data-action=backup-open]');
  await tools.cmd('Input.insertText', {text: KEY});
  await click('#backup-adopt-form button');
  await assert(`${dialogTitle} === 'What the copies hold' && ${text('.dialog')}.includes('These are the copies of attic.') && ${text('.dialog')}.includes('A folder with no known name') &&  ${text('.dialog')}.includes('Not complete') && ${text('.dialog')}.includes('Nothing was brought back yet.')`, 'The preview says what the drive holds');
  await keyIsGone(tools, 'after opening the copies of an earlier server');
  await click('.dialog [data-action=backup-restore]');
  await assert(`!!document.querySelector('.dialog [data-action=backup-restore-thing]')`, 'Files can come back beside, before the takeover');
  await click('.dialog [data-action=close]');
  await assert(`${text('main')}.includes('Copies of an earlier server. This server can only read them.') && !${calls('backup-take-over')}.length && !document.querySelector('main [data-action=backup-run]')`, 'The copies stay read only until a person confirms');
  await click('main [data-action=backup-take-over]');
  await js(`document.querySelector('#backup-take-over-form button').click()`);
  await assert(`!${calls('backup-take-over')}.length && ${dialogTitle} === 'Is the old server off?'`, 'The takeover needs its own confirmation');
  await click('#backup-take-over-form [name=off]');
  await click('#backup-take-over-form button');
  await assert(`${calls('backup-take-over')}[0]?.args.confirmed === true && !${text('main')}.includes('Copies of an earlier server')`, 'The confirmation takes the copies over');
}

/** A forgotten drive comes back with its copies and its key. Keyboard only. */
async function checkForgotten(tools) {
  const {assert} = tools;
  const keys = keyboard(tools);
  await visit(tools, 'healthy');
  await keys.enter('main [data-action=backup-forget]');
  await keys.enter('.dialog [data-action=backup-agree]');
  await keys.enter('[data-backup-state] [data-action=backup-choose]');
  await keys.enter('.dialog [data-action=backup-use]');
  await keys.enter('#backup-place-form button');
  await assert(`${dialogTitle} === 'The drive is back' && ${text('.dialog')}.includes('The recovery key stays the same.') && !${calls('backup-key-create')}.length`, 'A drive that comes back keeps its recovery key');
  await keys.escape();
  await assert(`${title}.startsWith('Backed up ')`, 'The copies on the drive count again');
  await visit(tools, 'healthy', `fixture.backups.status.places[0].access = 'read_only'`);
  await keys.enter('main [data-action=backup-forget]');
  await assert(`${text('.dialog')}.includes('This server can no longer read them. To open them later, you need the recovery key.') && !${text('.dialog')}.includes('add the drive again')`, 'The key of an earlier server is not kept');
  await keys.escape();
}

/** A person who lost the paper gets a new key, and a forgotten drive can be used again. Keyboard only. */
async function checkLostKey(tools) {
  const {js, assert} = tools;
  const keys = keyboard(tools);
  for (const asked of ['checked', 'ask_again']) {
    await visit(tools, 'healthy', `${plant(KEY)}; fixture.backups.status.places[0].recoveryKey.state = '${asked}'`);
    await assert(`!!document.querySelector('[data-recovery] [data-action=backup-key-type]') === ${asked === 'ask_again'}`, 'The page asks for the key only when it is time');
    await keys.enter('[data-recovery] [data-action=backup-key-lost]');
    await assert(`${dialogTitle} === 'Make a new recovery key?' && ${text('.dialog')}.includes('Until then the old key still works, and copies go on.') && ${text('.dialog')}.includes('the old key no longer opens the copies') && ${text('.dialog')}.includes('the new one is the one to keep') && !${calls('backup-key-create')}.length`, 'A new key is explained before it is made');
    if (asked === 'checked') await keys.escape();
  }
  await keys.enter('.dialog [data-action=backup-key-new]');
  await assert(`${dialogTitle} === 'Write down the recovery key' && document.querySelectorAll('.recovery-key li').length === 8 && ${text('.dialog')}.includes('the old key still works, and copies go on') && !${text('.dialog')}.includes('No copies are made')`, 'The new key is shown');
  await keys.escape();
  await assert(`${title}.startsWith('Backed up ') && ${text('[data-recovery]')}.includes('The new key is not typed back yet') && ${text('[data-recovery]')}.includes('Until then the old key still opens the copies') && document.querySelector('[data-recovery] [data-action=backup-key-type]')`, 'A new key that waits stops nothing');
  await keys.enter('[data-recovery] [data-action=backup-key-lost]');
  await keys.enter('.dialog [data-action=backup-key-new]');
  await keys.enter('.dialog [data-action=backup-key-type]');
  await keys.type('ANMA-0LD0-KEY0');
  await keys.enter('#backup-key-form button');
  await assert(`${text('.dialog .message')} === 'This is not the new key. If it is the old one, it still opens the copies. Type the newest key.' && document.activeElement.name === 'password' && document.activeElement.value === ''`, 'The old key is not called wrong while a new one waits');
  await js(`fixture.failBackups = ['backup-key-check']`);
  await keys.type(KEY);
  await keys.enter('#backup-key-form button');
  await assert(`${text('.dialog .message')} === 'The backups are unavailable.'`, 'Another refusal keeps its own words');
  await js('delete fixture.failBackups');
  await keys.type(KEY);
  await js(`window.answerKey = fixture.answerBackup; fixture.answerBackup = (op, args) => op === 'backup-run-all' ? {error: 'Other backup work is using these copies.'} : answerKey(op, args)`);
  await keys.enter('#backup-key-form button');
  await assert(`${dialogTitle} === 'The key works'`, 'The new key is typed back');
  await keyIsGone(tools, 'after a new key');
  for (const time of ['first', 'second']) {
    await keys.enter('.dialog [data-action=backup-run]');
    await Bun.sleep(400);
    await assert(`${dialogTitle} === 'The key works' && ${text('.dialog .message')} === 'Other backup work is using these copies.' && !document.querySelector('.overlay').hidden && !document.querySelector('.dialog').inert`, `The ${time} refusal of a copy stays on the screen`);
    await js(`document.querySelector('.dialog .message').textContent = ''`);
  }
  await js('fixture.answerBackup = answerKey');
  await keys.enter('.dialog [data-action=backup-run]');
  await assert(`document.querySelector('.overlay').hidden && ${title} === 'A copy is being made'`, 'The dialog closes when the copy is accepted');

  await visit(tools, 'no-place', `${plant(KEY)}; fixture.backups.places.places = []; fixture.backups.places.candidates[1].holdsCopies = true`);
  await keys.enter('main [data-action=backup-choose]');
  await assert(`${text('[data-drive="1"]')}.includes('They stay if you use the drive.') && document.querySelectorAll('[data-drive="1"] button').length === 2`, 'A drive with copies can be used, or its copies opened');
  await keys.enter('[data-drive="1"] [data-action=backup-use]');
  await assert(`${text('[data-holds-copies]')}.includes('This server goes on with copies that it made itself. Copies of another server stay, and new ones go beside them') && ${text('[data-holds-copies]')}.includes('open them with their recovery key instead')`, 'The step says what happens to the copies on the drive');
  await keys.enter('#backup-place-form button');
  await assert(`${calls('backup-place-add')}[0]?.args.fileSystem === '8A1B-22C4' && ${dialogTitle} === 'Write down the recovery key'`, 'A forgotten drive is used again');
  await keys.escape();
}

/** A replacement server forgets the key of the earlier one at a restart. */
async function checkLocked(tools) {
  const {js, assert} = tools;
  const keys = keyboard(tools);
  const locked = `const earlier = structuredClone(fixture.backupSamples.adopt.data.place); earlier.state = 'needs_person'; earlier.id = 'earlier'; earlier.drive.fileSystem = 'OLD-1';
    fixture.backups.places.places = [earlier]; fixture.backups.places.candidates.push({...fixture.backups.places.candidates[1], fileSystem: 'OLD-1', holdsCopies: false, problem: 'already_added'})`;
  const typed = async () => {
    await assert(`${dialogTitle} === 'Type the key again' && ${text('.dialog')}.includes('forgets it at each restart')`, 'The step says why the key is needed again');
    await keys.type(KEY);
    await keys.enter('#backup-adopt-form button');
    await assert(`${calls('backup-adopt')}.at(-1)?.args.fileSystem === 'OLD-1' && ${calls('backup-adopt')}.at(-1).args.name === 'Copies of attic' && ${dialogTitle} === 'What the copies hold'`, 'The key opens the same place again');
    await keyIsGone(tools, 'after typing the key of an earlier server again');
    await keys.enter('.dialog [data-action=close]');
  };
  await visit(tools, 'no-place', `${plant(KEY)}; { ${locked}; fixture.backups.status.places = [earlier]; }`);
  await assert(`${text('main .backup-place')}.includes('Needs its recovery key again') && ${state}.textContent.includes('Copies of attic needs its recovery key again.')`, 'The page says what the place needs');
  await keys.enter('[data-backup-state] [data-action=backup-key-again]');
  await typed();
  await assert(`!document.querySelector('main [data-action=backup-key-again]') && document.querySelector('main [data-action=backup-take-over]')`, 'The place can be read again');

  await visit(tools, 'healthy', `${plant(KEY)}; { ${locked}; fixture.backups.status.places.push(earlier); fixture.backups.copies.unreachable = [{place: 'earlier', reason: 'needs_person'}]; }`);
  await assert(`document.querySelectorAll('main .backup-place [data-action=backup-key-again]').length === 1 && ${title}.startsWith('Backed up ')`, 'The place is beside the others');
  await keys.enter('.page-top [data-action=backup-restore]');
  await assert(`${text('.dialog .notice')}.startsWith('Copies of attic needs its recovery key again, so its copies are missing from this list.') && document.querySelectorAll('.dialog [data-restore-thing]').length === 2`, 'A place that needs its key does not hide the copies at the others');
  await keys.enter('.dialog [data-action=backup-key-again]');
  await typed();
  await js(`fixture.backups.status.places.at(-1).state = 'needs_person'`);
  await keys.enter('main [data-action=backup-adopt]');
  await assert(`document.querySelectorAll('.dialog [data-drive] button').length === 2 && ${text('[data-drive="4"] button')} === 'Type the key again'`, 'The list for a replacement server offers the known drive too');
  await keys.enter('.dialog [data-drive="4"] button');
  await typed();
}

/** What a test proved, a test that failed, and a clock that is behind. */
async function checkTests(tools) {
  const {js, assert} = tools;
  const keys = keyboard(tools);
  const test = 'fixture.backups.status.places[0].test';
  await visit(tools, 'healthy');
  await assert(`/^Test restore passed (?!in part)/.test(${text('[data-test]')}) && !/tested/i.test(${text('[data-test]')})`, 'A test of everything stands alone');
  await visit(tools, 'partly-tested');
  await assert(`/^Test restore passed (?!in part)/.test(${text('[data-test]')}) && ${text('[data-test]')}.includes('Family photos: a sample was tested.') && ${state}.dataset.tone === 'good'`, 'A sample is named and is no warning');
  await visit(tools, 'partly-tested', `${test}.things[1].at -= 30 * 86400; ${test}.things[2].at -= 30 * 86400; window.day = AnimaBackupWords.when(${test}.things[1].at)`);
  await assert(`/^Test restore passed (?!in part)/.test(${text('[data-test]')}) && ${text('[data-test]')}.includes('Films and Server settings: last tested ' + day + '.')`, 'A thing that this test did not reach has the day of its last test');
  const passed = `${text('[data-test]')}.startsWith('Test restore passed in part ')`;
  for (const [name, code, line] of [['not-tested', '', 'Never tested: Films.'], ['healthy', `${test}.things[1] = {...${test}.things[1], result: 'new', at: null}`, 'Never tested: Films.'], ['healthy', `${test}.things.splice(1, 2)`, 'Never tested: Films and Server settings.']]) {
    await visit(tools, name, code);
    await assert(`${passed} && ${text('[data-test]')}.includes('${line}')`, `A partial test names the rest: ${line}`);
  }
  await visit(tools, 'not-tested', `${test}.things[1].at = ${test}.at - 60 * 86400; window.day = AnimaBackupWords.when(${test}.things[1].at)`);
  await assert(`${passed} && ${text('[data-test]')}.includes('Not tested since ' + day + ': Films.') && ${state}.textContent.includes('Not tested since ' + day + ': Films. A test brings files back and compares them.')`, 'An old test has its day, also beside the state');
  await visit(tools, 'test-failed', `window.day = AnimaBackupWords.when(${test}.things[0].at)`);
  await assert(`${state}.textContent.includes('The last test restore from Blue drive did not bring the files back as they were. No old copy is deleted until a test passes.') && ${text('[data-test]')}.startsWith('Test restore failed ') && ${text('[data-test]')}.includes('No old copy is deleted until a test passes.') && ${text('[data-test]')}.includes('Family photos, Films and Server settings: last tested ' + day + '.') && ${text('[data-test] button')} === 'Test again'
    && !${text('main')}.includes('A lot changed') && !document.querySelector('main [data-action=backup-cleanup]')`, 'A failed test keeps the old copies, says so, and does not blame a large change');
  await keys.enter('[data-backup-state] [data-action=backup-test]');
  await assert(`${calls('backup-test')}.length === 1 && ${text('[data-test]')}.startsWith('Test restore passed today') && ${title}.startsWith('Backed up ')`, 'The test can be made again');

  await visit(tools, 'clock-behind');
  await assert(`${state}.textContent.includes('The clock of this server is behind, so nothing is copied. Connect the server to the internet. It must reach a time server once') && ${state}.textContent.includes('by hand is not enough') && !/set the date/i.test(${text('main')}) && !document.querySelector('main [data-action=backup-run]') && ${text('main')}.includes('Last try: The clock of this server is behind.')`, 'A clock that is behind says what to do and offers no copy');
  await keys.enter('[data-backup-state] button');
  await assert(`document.querySelector('nav [data-page=Network]').getAttribute('aria-current') === 'page'`, 'The button opens Network');
  for (const reason of ['clock_behind', 'clock_not_set']) {
    const kept = 'Old copies are not cleaned up until the clock of this server is set.';
    const hold = `Object.assign(fixture.backups.status.places[0].cleanup, {state: 'held', reason: '${reason}'})`;
    await visit(tools, 'healthy', hold);
    await assert(`${text('[data-held]')}.includes('${kept}') && !/A lot changed|agree/.test(${text('main')}) && !document.querySelector('main [data-action=backup-cleanup]')`, `A cleanup held by ${reason} says what it waits for and asks for no yes`);
    await visit(tools, 'failed', hold);
    await assert(`${state}.textContent.includes('There was not enough space for') && ${state}.textContent.includes('${kept}')`, `A full drive says that ${reason} holds the cleanup`);
    await visit(tools, 'clock-behind', `for (const entry of fixture.backups.status.things) if (entry.reason) entry.reason = '${reason}'`);
    await assert(`${state}.textContent.includes('It must reach a time server once') && !document.querySelector('main [data-action=backup-run]')`, `Copies that ${reason} stops have the same next step`);
  }
}

async function checkPhone(tools) {
  const {js, click, assert, cmd, shot} = tools;
  const fits = `document.documentElement.scrollWidth <= innerWidth &&
    [...document.querySelectorAll('main *, .dialog *')].every(element => element.closest('.unseen, #operation-status') || !element.checkVisibility() || element.getBoundingClientRect().right <= innerWidth + 1) &&
    [...document.querySelectorAll('main button, .dialog button')].every(button => button.offsetHeight >= 44 && button.offsetWidth >= 44)`;
  for (const [width, height] of [[390, 844], [320, 568]]) {
    await cmd('Emulation.setDeviceMetricsOverride', {width, height, deviceScaleFactor: 1, mobile: false});
    for (const name of ['healthy', 'failed', 'needs-key']) {
      await visit(tools, name);
      await assert(`document.querySelector('main h1').offsetHeight < 45`, 'The heading stays on one line');
      if (name !== 'needs-key') await assert(`(() => { const [run, restore, refresh] = [...document.querySelectorAll('.page-top .actions button')].map(button => ({name: button.dataset.action, box: button.getBoundingClientRect()}));
        return run.name === 'backup-run' && Math.abs(run.box.width - document.querySelector('.page-top').getBoundingClientRect().width) < 1 && restore.box.top >= run.box.bottom && restore.box.top === refresh.box.top && Math.abs(restore.box.width - refresh.box.width) < 1 && Math.abs(refresh.box.right - run.box.right) < 1; })()`, `Back up now is first and full width in ${name} at ${width} pixels`);
      await assert(fits, `The state ${name} fits ${width} pixels with full targets`);
      await shot(`backups-${name}-${width}x${height}`);
    }
    await click('main [data-action=backup-key-new]');
    await assert(`document.querySelectorAll('.recovery-key li').length && ${fits}`, `The recovery key fits ${width} pixels`);
    await click('.dialog [data-action=backup-key-type]');
    await assert(`(() => { const [box, label] = ['.reveal-password input', '.reveal-password'].map(name => document.querySelector('.dialog ' + name).getBoundingClientRect()); return box.width < 24 && box.left - label.left < 2; })()`, 'The check box stands beside its words');
    await assert(fits, `Typing the key fits ${width} pixels`);
    await click('.dialog [data-action=close]');
    await click('main [data-action=backup-choose]');
    await assert(`document.querySelectorAll('[data-drive]').length === 4 && ${fits}`, `The drives fit ${width} pixels`);
    await shot(`backups-choose-${width}x${height}`);
    await click('.dialog [data-action=close]');
  }
  await cmd('Emulation.setDeviceMetricsOverride', {width: 1280, height: 800, deviceScaleFactor: 1, mobile: false});
  await js('document.querySelector("main").scrollTop = 0');
}
