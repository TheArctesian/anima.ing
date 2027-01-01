import {readFileSync} from 'node:fs';
import {resolve} from 'node:path';
import {keyboard} from './backups.mjs';
import {FITS} from './looks.mjs';

/** Two-drive protection on Drives and on Home: each state, the way to an erase, and each refusal. */
const DESKTOP = {width: 1280, height: 800, deviceScaleFactor: 1, mobile: false};
const PHONE = {width: 390, height: 844, deviceScaleFactor: 1, mobile: false};
const part = `document.querySelector('[data-two-drives]')`;
const said = `(${part}?.innerText ?? '')`;
const dialog = `(document.querySelector('.dialog')?.innerText ?? '')`;
const closed = `document.querySelector('.overlay').hidden`;
const spoken = `document.querySelector('[data-home-status]').textContent`;
const needs = `document.querySelector('[data-needs]').innerText`;
const calls = op => `fixture.twoDrives.calls.filter(call => call.op === '${op}')`;
const buttons = `JSON.stringify([...${part}.querySelectorAll('button')].map(button => button.innerText.trim()))`;
/** Words of the trade that the page does not use. */
const JARGON = /\b(raid|mirror|btrfs|degraded|scrub|balance|volume|uuid|boot|partition)\b/i;

/** state, its dot, what the page says, and its buttons. */
const STATES = {
  single: ['quiet', ['Off. No second drive is connected', 'at least 32 GiB'], ['Look for drives']],
  off: ['quiet', ['Off. The other drive cannot be used', 'Small stick · 7.5 GiB'], ['Look for drives', 'See why']],
  ready: ['quiet', ['Off. Ready to turn on', 'Connected: WD Red SA500 · 931.3 GiB · Serial WD-22A0F81C9E3.'], ['Turn on protection']],
  working: ['warning', ['Your files are not protected yet', 'Step 4 of 7: Copying your files, 38%'], []],
  protected: ['good', ['Protected', 'Serial S5Y1NJ0R4417A and WD Red SA500'], []],
  alone: ['down', ['The server runs on one drive', 'Missing: WD Red SA500 · Serial WD-22A0F81C9E3'], ['Replace the drive', 'Look again']],
  returned: ['down', ['A drive came back with old data', 'its copy is old and is not used'], ['Add it back', 'Use another drive']],
  repairing: ['warning', ['Repairing. Your files are not protected yet', 'Step 3 of 7: Adding the new drive, 62%'], []],
  comparing: ['quiet', ['Comparing both drives', '12%', 'Your files are on both drives.'], []],
  differ: ['warning', ['The two drives are not equal'], ['Compare again']],
  unfinished: ['warning', ['Your files are not protected yet', 'not complete'], ['Try again']],
  unknown: ['warning', ['The state of the drives is not known', 'Do not count on a second copy.'], ['Look again']],
  failed: ['down', ['Two-drive protection did not finish', 'Free some space, then try again.'], ['Try again']],
  readonly: ['down', ['The server cannot save anything', 'The new drive was lost during the repair. Files saved before that are on the other drive. Restart the server to go on.'], ['Restart']],
  lost: ['down', ['The repair did not finish', 'The new drive stopped working.', 'Missing: WD Red SA500'], ['Choose a drive']],
};
/** The warning at the top of Home: its words and its button. */
const ONE = ['The server runs on one drive', 'If this drive fails too, you lose your files.'];
const WARNINGS = {
  readonly: [['The server cannot save anything', 'The new drive was lost during the repair. Files saved before that are on the other drive. Restart the server to go on.'], 'Restart'],
  alone: [[...ONE, 'Drive to replace: WD Red SA500 · Serial WD-22A0F81C9E3'], 'Replace the drive'],
  returned: [[...ONE, 'The other drive came back with old data: WD Red SA500 · Serial WD-22A0F81C9E3.'], 'Add the drive back'],
  lost: [[...ONE, 'The repair did not finish. The new drive stopped working.', 'Drive to replace: WD Red SA500'], 'Replace the drive'],
};
/** What Home says in its list: the need and its words, or nothing. */
const NEEDS = {
  repairing: 'The server is not protected yet',
  differ: 'The two drives are not equal', failed: 'Two-drive protection needs you', unfinished: 'The second copy is not complete',
};

export async function checkTwoDrives(tools) {
  const {js, click, cmd} = tools;
  await cmd('Emulation.setDeviceMetricsOverride', DESKTOP);
  await checkCodes(tools);
  await checkStates(tools);
  await checkHome(tools);
  await checkTurnOn(tools);
  await checkReplace(tools);
  await checkRefusals(tools);
  await checkWork(tools);
  await checkLateReading(tools);
  await checkRenewed(tools);
  await checkReadOnly(tools);
  await js('delete fixture.twoDrives; delete fixture.drives; fixture.quietServer()');
  await click('nav [data-page=Overview]');
}

async function visit({js, click, until}, scene, code = '') {
  await js(`fixture.useTwoDrives('${scene}'); ${code}`);
  await click('nav [data-page=Overview]');
  await click('nav [data-page=Storage]');
  await until('fixture.pending === 0');
}
const quiet = ({until}) => until('fixture.pending === 0');

const source = path => readFileSync(resolve(import.meta.dir, '../../../crates', path), 'utf8');
const found = (code, pattern) => [...code.matchAll(pattern)].map(([, name]) => name);

/** A code of the programs without words on the page fails here. */
async function checkCodes({js}) {
  const program = name => source(`anima-os-storage/src/protection/${name}`);
  const files = ['plan.rs', 'plan/fitness.rs', 'plan/apply.rs', 'entries.rs', 'job.rs', 'refusal.rs'].map(program).join('\n');
  const session = source('anima-os-session/src/linux/storage/protection.rs');
  const refusals = [...found(files, /Refusal::new\(\s*"([a-z-]+)"/g), ...found(files, /\("([a-z-]+)", [a-z*]+, 4\)/g),
    ...found(session, /coded\(\s*"([a-z-]+)"/g), ...found(session.match(/fn refused[^]*?\n}/)[0], /=> "([a-z-]+)",/g)];
  const failures = [...found(program('job/failure.rs'), /Refusal::new\(\s*"([a-z-]+)"/g), ...found(program('job/failure.rs'), /code: "([a-z-]+)"/g)];
  const kebab = name => name.replace(/(?!^)([A-Z])/g, '-$1').toLowerCase();
  const variants = (code, name) => found(code.match(new RegExp(`enum ${name} \\{([^}]+)\\}`))[1], /^ {4}([A-Z]\w+),/gm).map(kebab);
  const sources = {refusals, failures, warnings: found(program('plan.rs'), /found\.push\("([a-z-]+)"\)/g),
    holds: variants(program('plan.rs'), 'Holds'), phases: variants(program('record.rs'), 'Phase')};
  // So that a change of the form of the sources cannot empty a list without notice.
  const least = {refusals: 24, failures: 15, warnings: 6, holds: 4, phases: 8};
  for (const [list, codes] of Object.entries(sources)) {
    const unique = [...new Set(codes)];
    if (unique.length < least[list]) throw Error(`Only ${unique.length} ${list} were found in the sources: ${unique.join(', ')}`);
    const own = await js(`Object.keys(AnimaDriveWords.codes.${list})`);
    const silent = unique.filter(code => !own.includes(code));
    if (silent.length) throw Error(`The page has no words for the ${list} ${silent.join(', ')}`);
    const idle = own.filter(code => !unique.includes(code));
    if (idle.length) throw Error(`The page has words for ${list} that no program gives: ${idle.join(', ')}`);
  }
  const sign = await js('AnimaDriveWords.readOnly.sign');
  if (!program('job/failure.rs').includes(`"server-read-only",\n    "${sign}`)) throw Error(`The program does not say "${sign}" any more`);
  const words = await js('JSON.stringify(AnimaDriveWords.codes)');
  if (JARGON.test(words.replace(/"[a-z-]+":/g, ''))) throw Error(`Words of the trade: ${words.match(JARGON)[0]}`);
}

async function checkStates(tools) {
  const {js, assert, cmd, shot} = tools;
  for (const [scene, [tone, lines, actions]] of Object.entries(STATES)) {
    await visit(tools, scene);
    await assert(`${lines.map(line => `${said}.includes(${JSON.stringify(line)})`).join(' && ')} && !!${part}.querySelector('.dot.tone-${tone}')`, `${scene}: the page says what is the case`);
    await assert(`${buttons} === ${JSON.stringify(JSON.stringify(actions))}`, `${scene}: the buttons fit the state`);
    await assert(`${said}.includes('This is not a backup: a file that you delete is deleted on both drives. The space is that of the smaller drive.')`, `${scene}: the limits are told`);
    if (await js(`${JARGON}.test(${said} + document.querySelector('[data-drive-risk]').innerText)`)) throw Error(`${scene}: a word of the trade is on the page`);
    await assert(`['data-drive-list', 'data-data-volumes', 'data-drive-risk'].every(name => document.querySelector('main [' + name + ']')) && !!document.querySelector('main [data-action=storage-refresh]') && !!document.querySelector('main [data-page=Updates]')`, `${scene}: every earlier part stays`);
    for (const [name, size] of [['desktop', DESKTOP], ['phone', PHONE]]) {
      await cmd('Emulation.setDeviceMetricsOverride', size);
      await assert(FITS, `${scene} fits ${name}`);
      await shot(`two-drives-${scene}-${name}`);
    }
    await cmd('Emulation.setDeviceMetricsOverride', DESKTOP);
  }
  await visit(tools, 'single', `fixture.drives.drives[0].health = 'good'; fixture.drives.protection = {state: 'protected', canLose: 1}; fixture.drives.age = {state: 'stale', seconds: 50400}`);
  await assert(`${said}.includes('Protected when it was last checked, 14 hours ago') && !${part}.querySelector('.tone-good')`, 'An old reading is not called protection of now');
}

async function checkHome(tools) {
  const {js, click, assert, cmd, shot} = tools;
  for (const scene of Object.keys(STATES)) {
    await js(`fixture.useTwoDrives('${scene}')`);
    await click('nav [data-page=Storage]');
    await click('nav [data-page=Overview]');
    await quiet(tools);
    await checkWarning(tools, scene);
    if (NEEDS[scene]) await assert(`${needs}.includes(${JSON.stringify(NEEDS[scene])}) && !${needs}.includes('is not connected')`, `${scene}: Home tells it once`);
    else await assert(`!/drive|protect/i.test(${needs})`, `${scene}: Home stays calm`);
    if (!['alone', 'returned', 'lost', 'repairing', 'readonly'].includes(scene)) continue;
    for (const [name, size] of [['desktop', DESKTOP], ['phone', PHONE]]) {
      await cmd('Emulation.setDeviceMetricsOverride', size);
      await assert(FITS, `Home with ${scene} fits ${name}`);
      await shot(`two-drives-home-${scene}-${name}`);
    }
    await cmd('Emulation.setDeviceMetricsOverride', DESKTOP);
  }
  await js(`fixture.useTwoDrives('alone')`);
  await click('main [data-action=home-refresh]');
  await assert(`document.querySelector('main h1').textContent.endsWith('One thing needs you.') && ${needs}.includes('Nothing else needs you.') && ${spoken}.endsWith('The server runs on one drive.')`, 'The title counts the warning, the list does not deny it, and it is announced');
  await click('main [data-home-warning] [data-page=Storage]');
  await assert(`${part}?.dataset.twoDrives === 'alone'`, 'One button of Home opens the page');
}

/** First under the title, before the sign-in, over the full width, and only once. */
async function checkWarning({assert}, scene) {
  const warning = `document.querySelector('[data-home-warning]')`;
  if (!WARNINGS[scene]) {
    await assert(`!${warning}`, `${scene}: Home has no large warning`);
    return;
  }
  const [lines, label] = WARNINGS[scene];
  await assert(`${lines.map(line => `${warning}?.innerText.includes(${JSON.stringify(line)})`).join(' && ')} && ${warning}.querySelector('button').innerText === '${label}'`, `${scene}: the warning names the drive and what to do`);
  await assert(`${warning}.matches('.warning') && ${warning}.previousElementSibling.matches('.page-top') && ${warning}.nextElementSibling.matches('.connection') &&
    ${warning}.offsetWidth === document.querySelector('.home-grid').offsetWidth`, `${scene}: the warning is the first thing under the title`);
}

const type = (js, text) => js(`{ const field = document.querySelector('#two-drives-form [name=last]'); field.value = ${JSON.stringify(text)}; field.form.requestSubmit(); }`);

async function picture({cmd, assert, shot}, name) {
  for (const [form, size] of [['desktop', DESKTOP], ['phone', PHONE]]) {
    await cmd('Emulation.setDeviceMetricsOverride', size);
    await assert(FITS, `${name} fits ${form}`);
    await shot(`two-drives-${name}-${form}`);
  }
  await cmd('Emulation.setDeviceMetricsOverride', DESKTOP);
}

async function checkTurnOn(tools) {
  const {js, click, assert, shot} = tools;
  await visit(tools, 'ready', `fixture.drives.drives.push({...fixture.drives.drives[1], id: '99aa99aa99aa99aa', model: 'Backup <disk>', serial: 'K4'});
    fixture.twoDrives.refuse['drive-plan'] = ({drive}) => drive === '99aa99aa99aa99aa' ? 'data-volume' : undefined; fixture.twoDrives.warnings = ['health-unknown', 'another-installation']; fixture.twoDrives.holds = 'another-installation'`);
  await click('[data-two-drives] [data-action=two-drives-choose]');
  await assert(`!!document.querySelector('[data-two-drives-list]')`, 'The drives are listed');
  await assert(`${calls('drive-look')}.length === 1 && ${calls('drive-plan')}.every(call => call.args.kind === 'protect')`, 'The choice reads the drives again first');
  await assert(`['WD Red SA500', '931.3 GiB · Serial WD-22A0F81C9E3', 'It holds another installed system', 'Backup <disk>', 'It is a data drive of this server.'].every(line => ${dialog}.includes(line)) &&
    document.querySelectorAll('[data-two-drives-list] button').length === 1 && !document.querySelector('.dialog disk')`, 'Each drive has its model, size, serial and contents, or why it cannot be used');
  await picture(tools, 'flow-choose');
  await click('.dialog [data-action=two-drives-plan]');
  await assert(`['This drive will be ERASED', 'WD Red SA500', 'Serial WD-22A0F81C9E3', 'Space afterwards 127.0 GiB', 'The health of this drive could not be read.', '794.0 GiB of this drive stays unused, because the other drive is smaller.', 'This is not a backup'].every(line => ${dialog}.replace(/\\s+/g, ' ').includes(line)) && ${dialog}.match(/installed system/gi).length === 1`, 'The plan says what goes and what comes');
  await assert(`document.activeElement === document.querySelector('#two-drives-form [name=last]') && document.querySelector('#two-drives-form [type=submit]').matches('.danger')`, 'The erase is marked and does not have the focus');
  await picture(tools, 'flow-plan');
  await type(js, '9E4X');
  await assert(`document.querySelector('.dialog .message').textContent.includes('not the last characters') && document.activeElement.name === 'last' && ${calls('drive-erase')}.length === 1`, 'Wrong characters stay in the dialog, and the field has the focus');
  await shot('two-drives-flow-wrong-desktop');
  await js(`fixture.twoDrives.refuse['drive-erase'] = 'busy'`);
  await type(js, '9e3');
  await assert(`document.querySelector('.dialog .message').textContent.includes('busy with other work')`, 'A busy server keeps the plan');
  await js(`delete fixture.twoDrives.refuse['drive-erase']`);
  await type(js, 'c9e3');
  await assert(`${closed} && ${part}.dataset.twoDrives === 'working' && ${said}.includes('Step 1 of 7: Getting ready')`, 'After the confirmation the page shows the work');
  const sent = JSON.parse(await js(`JSON.stringify(${calls('drive-erase')}.at(-1).args)`));
  const wanted = {kind: 'protect', plan: 'ab'.repeat(32), drive: {model: 'WD Red SA500', serial: 'WD-22A0F81C9E3'}, lastFour: 'c9e3', confirmed: true};
  if (JSON.stringify(sent) !== JSON.stringify(wanted)) throw Error(`The erase was sent as ${JSON.stringify(sent)}`);
  await checkKeyboard(tools);
}

/** The whole way to the last step with keys only, and Escape out of it. */
async function checkKeyboard(tools) {
  const {assert} = tools;
  const keys = keyboard(tools);
  await visit(tools, 'ready');
  await keys.enter('[data-two-drives] [data-action=two-drives-choose]');
  await assert(`document.activeElement.dataset.action === 'two-drives-plan'`, 'The first drive has the focus');
  await keys.enter('[data-action=two-drives-plan]');
  await assert(`document.activeElement.name === 'last'`, 'The field of the plan has the focus');
  await keys.escape();
  await assert(`${closed} && document.activeElement.dataset.action === 'two-drives-choose' && ${calls('drive-erase')}.length === 0`, 'Escape erases nothing and goes back to the button');
}

async function checkReplace(tools) {
  const {js, click, assert} = tools;
  await visit(tools, 'returned', `fixture.twoDrives.holds = 'old-copy'; fixture.twoDrives.warnings = ['another-drive-is-safer']`);
  await click('[data-two-drives] [data-action=two-drives-add]');
  await assert(`!!document.querySelector('#two-drives-form') && ${calls('drive-plan')}.length === 1 && ${calls('drive-plan')}[0].args.kind === 'replace' && ${dialog}.match(/old copy of this server/g).length === 1 && ${dialog}.includes('Add the drive back') && ${dialog}.includes('An empty drive is safer') && !${dialog}.includes('unused')`, 'Adding back goes to the plan of that drive');
  await picture(tools, 'flow-add-back');
  await click('.dialog [data-action=close]');
  for (const [gib, words] of [[64, '64.6 GiB of the drive in use stays unused, because this drive is smaller.'], [128, 'A small part of one drive stays unused']]) {
    await visit(tools, 'ready', `fixture.drives.drives[1].bytes = ${gib} * 1024 ** 3`);
    await click('[data-two-drives] [data-action=two-drives-choose]');
    await click('.dialog [data-action=two-drives-plan]');
    await assert(`${dialog}.includes('${words}')`, `A new drive of ${gib} GiB: the plan says which drive has the unused space`);
    await click('.dialog [data-action=close]');
  }
  await visit(tools, 'replaceable');
  await click('[data-two-drives] [data-action=two-drives-choose]');
  await click('.dialog [data-action=two-drives-plan]');
  await assert(`${dialog}.includes('Crucial <MX500>') && ${dialog}.includes('of this drive stays unused, because the other drive is smaller.') && ${dialog}.includes('It holds files. You cannot get it back.')`, 'The unused space of a larger drive is told');
  await type(js, '9B1C');
  await assert(`${closed} && ${part}.dataset.twoDrives === 'repairing' && ${calls('drive-erase')}.at(-1).args.kind === 'replace'`, 'The replacement starts');
}

async function checkRefusals(tools) {
  const {js, click, assert, shot} = tools;
  const begin = async code => {
    await visit(tools, 'ready', code);
    await click('[data-two-drives] [data-action=two-drives-choose]');
  };
  for (const [code, words] of [['plan-expired', 'ten minutes'], ['plan-changed', 'Something about the drives changed'], ['brand-new-code', 'did not accept this']]) {
    await begin('');
    await click('.dialog [data-action=two-drives-plan]');
    await js(`fixture.twoDrives.refuse['drive-erase'] = '${code}'`);
    await type(js, 'C9E3');
    await assert(`!!document.querySelector('[data-two-drives-list]') && ${dialog}.includes('${words}') && ${dialog}.includes('Nothing was erased.')`, `${code} goes back to the choice with its reason`);
    if (code === 'plan-expired') await shot('two-drives-flow-expired-desktop');
    await click('.dialog [data-action=close]');
  }
  await begin(`fixture.twoDrives.refuse['drive-plan'] = 'system-drive-failing'`);
  await assert(`${dialog}.includes('Make a backup before anything else.') && !document.querySelector('[data-two-drives-list]')`, 'What is wrong with the server is told once and not for each drive');
  await click('.dialog [data-action=close]');
  await begin(`fixture.twoDrives.refuse['drive-look'] = ''`);
  await assert(`${dialog}.includes('The drives could not be read.')`, 'A failed look is told');
  await click('.dialog [data-action=close]');
  await begin('');
  await click('.dialog [data-action=two-drives-plan]');
  await js(`fixture.twoDrives.refuse['drive-erase'] = ''`);
  await type(js, 'C9E3');
  await assert(`${dialog}.includes('did not say whether the work started')`, 'Without an answer the page does not claim that nothing happened');
  await click('.dialog [data-action=close]');
  await visit(tools, 'failed', `fixture.twoDrives.refuse['drive-resume'] = 'nothing-to-resume'`);
  await click('[data-two-drives] [data-action=two-drives-resume]');
  await assert(`${dialog}.includes('no stopped work to go on with')`, 'A refused second try has its words');
  await click('.dialog [data-action=close]');
  await js(`delete fixture.twoDrives.refuse['drive-resume']`);
  await click('[data-two-drives] [data-action=two-drives-resume]');
  await assert(`${part}.dataset.twoDrives === 'working'`, 'Try again goes on with the work');
  for (const [phase, label] of [['erasing', 'Choose a drive'], ['checking', 'Try again']]) {
    await visit(tools, 'failed', `fixture.twoDrives.job.operation = fixture.driveWork.stopped('protect', '${phase}', 'step-failed')`);
    await assert(`${buttons} === ${JSON.stringify(JSON.stringify([label]))}`, `Work that stopped while ${phase} offers what the program accepts`);
  }
}

async function checkWork(tools) {
  const {js, assert} = tools;
  await visit(tools, 'working');
  await js(`fixture.twoDrives.job.operation.percent = 55`);
  await assert(`${said}.includes('55%') && ${part}.querySelector('progress').value === 55`, 'The page follows the work by itself');
  await js(`Object.assign(fixture.twoDrives.job.operation, {phase: 'checking', percent: null})`);
  await assert(`${spoken}.includes('Step 5 of 7: Comparing both drives') && !${part}.querySelector('progress')`, 'A new step is announced');
  await js(`fixture.twoDrives.found = () => { fixture.drives.protection = {state: 'protected', canLose: 1}; }; fixture.twoDrives.job.start = 'both';
    Object.assign(fixture.twoDrives.job.operation, {phase: 'done', endedAt: new Date().toISOString()})`);
  await assert(`${part}.dataset.twoDrives === 'protected' && ${spoken}.startsWith('Protected.') && ${calls('drive-look')}.length === 1`, 'The end is announced and the drives are read once more');
}

/** The kept reading is from before a start on one drive. */
async function checkLateReading(tools) {
  const {js, click, assert} = tools;
  const start = `fixture.useTwoDrives('alone'); fixture.lateDrives = fixture.drives.drives; fixture.useTwoDrives('protected'); fixture.twoDrives.job.start = 'alone';
    fixture.twoDrives.found = () => { fixture.drives.drives = fixture.lateDrives; fixture.drives.protection = {state: 'degraded', canLose: 0}; }`;
  const told = async when => {
    await click('nav [data-page=Overview]');
    await assert(`document.querySelector('[data-home-warning]')?.innerText.includes('Drive to replace: WD Red SA500 · Serial WD-22A0F81C9E3')`, `A start on one drive is told at once, and the drives are read again to name it${when}`);
    await assert(`${calls('drive-look')}.length === 1`, `The drives are read once for one start${when}`);
  };
  await js(start);
  await told('');
  // A look that began before cannot know of the start, so its end asks again and does not wait for the next round.
  await js(`fixture.useTwoDrives('protected'); fixture.twoDrives.found = () => { fixture.twoDrives.delay = 1500; };
    fixture.twoDrives.job.operation = fixture.driveWork.work('check', 'done', {id: 'late', endedAt: new Date(Date.now() + 1000).toISOString()})`);
  await js(`document.querySelector('nav [data-page=Storage]').click()`);
  await assert(`${calls('drive-look')}.length === 1`, 'The end of work starts a look');
  await js(`${start}; document.querySelector('nav [data-page=Overview]').click()`);
  await told(', also while an earlier look is under way');
  await js('delete fixture.lateDrives');
}

/** Until a restart the server saves nothing. The restart is the one of the footer, with its confirmation. */
async function checkReadOnly(tools) {
  const {js, click, assert} = tools;
  const warning = `(document.querySelector('[data-home-warning]')?.innerText ?? '')`;
  for (const scene of ['protected', 'alone', 'repairing']) {
    await js(`fixture.useTwoDrives('${scene}'); fixture.drives.readOnly = true; fixture.savedCalls = fixture.calls.length`);
    await click('nav [data-page=Storage]');
    await assert(`${part}?.dataset.twoDrives === 'readOnly' && ${buttons} === '["Restart"]' && !${said}.includes('during the repair') && ${said}.includes('Restart the server to go on.')`, `${scene}: a server that cannot save offers no work on the drives`);
    await click('nav [data-page=Overview]');
    await assert(`${warning}.includes('The server cannot save anything') && !${warning}.includes('during the repair') && document.querySelectorAll('[data-home-warning]').length === 1 && document.querySelector('main h1').textContent.endsWith('One thing needs you.')`, `${scene}: that is the one warning at the top of Home`);
  }
  for (const page of ['Overview', 'Storage']) {
    await click(`nav [data-page=${page}]`);
    await click('.page-content [data-action=restart]');
    await assert(`${dialog}.includes('Restart this computer?') && fixture.calls.slice(fixture.savedCalls).includes('maintenance-impact') && !fixture.calls.slice(fixture.savedCalls).includes('restart')`, `${page}: Restart asks first`);
    await click('.dialog [data-action=close]');
  }
  await js(`fixture.useTwoDrives('readonly'); fixture.twoDrives.job.operation.error.message = 'The server had an error with its drives.'`);
  await click('nav [data-page=Overview]');
  await assert(`${warning}.includes('cannot save anything') && !${warning}.includes('The new drive was lost') && !!document.querySelector('[data-home-warning] [data-action=restart]')`, 'Without a known cause the page names none');
  await js(`fixture.twoDrives.job.operation.error.code = 'old-drive-needed'`);
  for (const [page, place] of [['Storage', part], ['Overview', `document.querySelector('[data-home-warning]')`]]) {
    await click(`nav [data-page=${page}]`);
    await assert(`${place}?.innerText.includes('Connect the first drive again, then restart.') && ${place}.innerText.includes('cannot save anything') && !${place}.querySelector('button')`, `${page}: without the first drive no button restarts`);
  }
  await js(`fixture.useTwoDrives('readonly'); delete fixture.drives.readOnly; fixture.drives.readAt = new Date().toISOString(); fixture.drives.protection.state = 'degraded'`);
  await click('nav [data-page=Overview]');
  await assert(`${warning}.includes('The repair did not finish') && !${warning}.includes('cannot save')`, 'A reading from after the restart ends the state');
  await js('delete fixture.savedCalls');
}

/** The server renews its kept reading when a drive goes away. Nobody presses Refresh. */
async function checkRenewed(tools) {
  const {js, click, until} = tools;
  const lose = `{ const job = fixture.twoDrives; fixture.useTwoDrives('alone'); job.job.start = 'both'; fixture.twoDrives = job; }`;
  const appears = async (expression, message) => {
    for (let round = 0; round < 5; round++) if (await until(expression)) return;
    throw Error(message);
  };
  for (const [page, shown] of [['Overview', `!!document.querySelector('[data-home-warning]')`], ['Storage', `${part}?.dataset.twoDrives === 'alone'`]]) {
    await js(`fixture.useTwoDrives('protected')`);
    await click(`nav [data-page=${page === 'Overview' ? 'Storage' : 'Overview'}]`);
    await click(`nav [data-page=${page}]`);
    await until('fixture.pending === 0');
    if (await js(shown)) throw Error(`${page} warns before a drive is lost`);
    await js(lose);
    await appears(shown, `${page} does not pick up a renewed reading by itself`);
    if (await js(`${calls('drive-look')}.length`)) throw Error(`${page} asked for a reading although the server renewed it`);
  }
}
