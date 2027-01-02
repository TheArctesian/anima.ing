import sample from '../../../apps/client/src/lib/server-home/console/home.json';

const NEW_READS = ['home', 'drives', 'usage', 'drive-job'];

/** Give the console a session whose system has, or has not, the server reads. */
export async function reopen({js, click, assert}, supported) {
  await click('header [data-action=lock]');
  await js(`{
    for (const op of ${JSON.stringify(NEW_READS)}) {
      if (${supported}) fixture.operations[op] = 'background';
      else delete fixture.operations[op];
    }
    document.querySelector('[name=password]').value = 'synthetic';
    document.querySelector('#unlock-form').requestSubmit();
  }`);
  await assert(`document.querySelector('.overlay').hidden && fixture.pending === 0`, 'The console opens again');
  await click('nav [data-page=Overview]');
}

const text = selector => `document.querySelector(${JSON.stringify(selector)})?.textContent`;
const main = text('main');

export async function checkHome(tools) {
  const {js, click, assert, shot} = tools;
  await js('fixture.savedOperations = {...fixture.operations}');
  await checkEarlierSystem(tools);

  await reopen(tools, true);
  await assert(`${text('main h1')} === 'anima-node-demo is on. Nothing needs you.'`, 'A server with every part read says that nothing needs a person');
  await assert(`${text('main [data-not-checked]')} === 'Not checked: backups.'`, 'A good state also says what was not checked');
  await assert(`!document.querySelector('main [data-jobs]') && ${main}.includes('No apps yet')`, 'Without long work the list takes no space');

  await js(`fixture.useBackups('healthy'); fixture.busyServer(); fixture.home.jobs.value.attention[0].subject = '<img data-untrusted-job>'`);
  const differs = differences(shape(await js('fixture.home')), shape(sample));
  await assert(`${differs.length} === 0`, `The fixture has the shape of the shared home sample: ${differs.join(', ')}`);
  await click('main [data-action=home-refresh]');
  await assert(`${text('main h1')} === 'anima-node-demo is on. An app has a problem.' && ${text('[data-home-status]')} === ${text('main h1')}`,
    'The headline names the most serious need and a region that stays tells it');
  await assert(`JSON.stringify([...document.querySelectorAll('[data-job-state]')].map(job => job.dataset.jobState)) === '["running","queued","failed"]'`,
    'What runs is first and a failure stays');
  await assert(`document.querySelectorAll('[data-jobs] progress').length === 1 && document.querySelector('[data-jobs] progress').value === 62`,
    'Only a measured job has a percentage');
  await assert(`${text('[data-jobs]')}.includes('<img data-untrusted-job>') && !document.querySelector('[data-untrusted-job]')`, 'The subject of a job stays text');
  await shot('home-jobs-mixed', 'main');
  await assert(`document.querySelector('main .tile').dataset.app === 'project:workshop-web'`, 'An app with a problem is the first app');
  await assert(`${text('[data-home-drives]')}.includes('A failed drive loses what is on it')`, 'Home tells what the failure of a drive costs');
  await js(`Object.assign(fixture.home.jobs.value.active[0], {kind: 'bring-over', step: 'paused', subject: null})`);
  await click('main [data-action=home-refresh]');
  await assert(`${text('[data-job-state=queued]')} === 'Bringing files overPaused'`, 'Work that a person paused does not wait to start');
  await checkOneTruth(tools);
  await js('fixture.busyServer()');
  await click('main [data-action=home-refresh]');
  await shot('home-busy-1280x800');
  await checkFocus(tools);
  await checkFailures(tools);
  await checkControls(tools);
  await checkSizes(tools);
  await js('fixture.quietServer(); fixture.operations = fixture.savedOperations');
  await click('header [data-action=lock]');
  await js(`document.querySelector('[name=password]').value = 'synthetic'; document.querySelector('#unlock-form').requestSubmit()`);
  await assert(`document.querySelector('.overlay').hidden && fixture.pending === 0`, 'The console opens with its own operations');
}

/** The members and types of a value, so that the fixture has the shape that the system and the client share. */
function shape(value) {
  if (Array.isArray(value)) return value.length ? [shape(value[0])] : [];
  if (value === null || typeof value !== 'object') return value === null ? null : typeof value;
  return Object.fromEntries(Object.keys(value).sort().map(name => [name, shape(value[name])]));
}

/** Where two shapes differ. Null stands for each value that a machine may not know. */
function differences(ours, theirs, path = 'home') {
  if (ours === null || theirs === null) return [];
  if (typeof ours !== 'object' || typeof theirs !== 'object') return ours === theirs ? [] : [path];
  if (Array.isArray(ours)) return ours.length && theirs.length ? differences(ours[0], theirs[0], `${path}[]`) : [];
  return [...new Set([...Object.keys(ours), ...Object.keys(theirs)])].flatMap(name =>
    name in ours && name in theirs ? differences(ours[name], theirs[name], `${path}.${name}`) : [`${path}.${name}`]);
}

/** One fact has one source, so two parts of the console never disagree. */
async function checkOneTruth({js, click, assert}) {
  const agents = text('[data-home-agents]'), needs = text('[data-needs]'), verdict = text('[data-drive-verdict]');
  await assert(`${needs}.includes('A coding session waits for you') && ${agents}.includes('One waits for you.') && !${agents}.includes('None waits')`,
    'The need and the agents say the same about a session that waits');
  await assert(`${verdict} === '1 of 2 drives needs watching.' && ${needs}.includes('1 of 2 drives needs watching') && ${needs}.includes('Archive disk · Some spots on it are damaged.') &&
    !document.querySelector('main [data-not-checked]')`, 'Drive health is one count, and a drive that was read is not called unchecked');
  await assert(`(() => {
    const card = document.querySelector('[data-needs] .card');
    const links = [...card.querySelectorAll('button')];
    return links.length === 5 && links.every(link => link.querySelector('strong').textContent && link.querySelector('small').textContent && (link.dataset.page || link.dataset.action)) &&
      new Set(links.map(link => link.querySelector('strong').textContent)).size === 5 &&
      card.innerText.trim() === links.map(link => link.innerText.trim()).join('\\n') && !card.textContent.includes('Needs you');
  })()`, 'Each need is one row with what is wrong, what to do and one link, and none repeats the title of the list');
  await click('[data-needs] [data-action=job-show]');
  await assert(`document.activeElement.dataset.jobState === 'failed'`, 'The need of unfinished work goes to that work');

  await js(`fixture.drives.drives.push(fixture.silentDrive); fixture.home.health.value.notChecked.unshift('drive-health'); fixture.attention = {entries: [], complete: true}`);
  await click('main [data-action=home-refresh]');
  await assert(`${verdict} === '1 of 3 drives needs watching. 1 of 3 drives could not be checked.' && ${text('main [data-not-checked]')} === 'Not checked: the health of 1 of 3 drives.'`,
    'Only the silent drive was not checked');
  await assert(`!${needs}.includes('coding session') && ${agents}.includes('None waits for you.')`, 'Without a waiting session both parts say so');
  await click('nav [data-page=Storage]');
  await assert(`${verdict} === '1 of 3 drives needs watching. 1 of 3 drives could not be checked.' &&
    JSON.stringify([...document.querySelectorAll('[data-drive-health]')].map(drive => drive.dataset.driveHealth)) === '["good","watch","unknown"]'`, 'Drives says the same as Home');
  await click('nav [data-page=Overview]');
}

async function checkEarlierSystem(tools) {
  const {js, click, assert, shot} = tools;
  await js(`fixture.asked = fixture.calls.length; fixture.containers = [
    {id: 'a'.repeat(64), name: 'web', state: 'running', project: 'workshop'}, {id: 'b'.repeat(64), name: 'db', state: 'exited', project: 'workshop'}]`);
  await reopen(tools, false);
  await assert(`${main}.includes('workshop') && ${main}.includes('Partly running')`, 'An earlier system shows its apps from the workload inventory');
  await assert(`!fixture.calls.slice(fixture.asked).some(op => ${JSON.stringify(NEW_READS)}.includes(op))`, 'An operation that the session does not publish is not asked');
  await shot('earlier-home-mixed', 'main [data-app]');
  await js('fixture.containers = []');
  await click('main [data-action=home-refresh]');
  await assert(`${text('main h1')} === 'anima-node-demo is on.' && ${text('[data-needs]')}.includes('not everything could be checked') &&
    ${text('main [data-not-checked]')}.includes('the health of the drives')`, 'An earlier system never claims that all is well');
  await js('fixture.failWorkloads = true');
  await click('main [data-action=home-refresh]');
  await assert(`${main}.includes('Apps could not be read.') && !${main}.includes('No apps yet')`, 'A failed inventory is not an empty one');
  await shot('earlier-home-failed', 'main');
  await js('delete fixture.failWorkloads; delete fixture.containers');
  await js(`fixture.workloadDelay = 400; fixture.readsBefore = fixture.calls.filter(op => op === 'workloads').length;
    document.querySelector('main [data-action=home-refresh]').click();
    setTimeout(() => document.querySelector('main [data-action=home-refresh]').click(), 50)`);
  await assert(`fixture.calls.filter(op => op === 'workloads').length === fixture.readsBefore + 2 && fixture.pending === 0`,
    'Refresh during a read is followed by a new read');
  await js('delete fixture.workloadDelay');
}

/** A redraw every few seconds must not move a keyboard user to another link of the same page. */
async function checkFocus({js, assert}) {
  await js(`{
    const links = [...document.querySelectorAll('main button[data-page=Workloads]')];
    links.at(-1).focus();
    fixture.focused = document.activeElement.textContent;
    fixture.home.apps.value.items[2].state = 'stopped';
    document.querySelector('main [data-action=home-refresh]').click();
  }`);
  await assert(`[...document.querySelectorAll('main .tile')].filter(tile => tile.textContent.includes('Stopped')).length === 2 &&
    document.activeElement.textContent === fixture.focused`, 'A redraw keeps the focus on the same link');
}

async function checkFailures({js, click, assert}) {
  await js('fixture.failHome = true');
  await click('main [data-action=home-refresh]');
  await assert(`${main}.includes('The last check failed. What you see is from') && ${main}.includes('workshop-web')`, 'A failed check keeps the last state and gives its time');
  await js(`delete fixture.failHome; fixture.home.apps.state = 'stale'; fixture.home.agents = {state: 'unavailable', reason: 'failed'}; fixture.home.jobs.value.complete = false`);
  await click('main [data-action=home-refresh]');
  await assert(`${main}.includes('Last read at') && ${main}.includes('Working agents could not be read') && ${main}.includes('Some work could not be read') && !${main}.includes('The last check failed')`,
    'Each part says when it is old, unread or incomplete');
  await js(`fixture.home.agents = {state: 'known', at: 1, value: {working: 0, waiting: 0, complete: false}}`);
  await click('main [data-action=home-refresh]');
  await assert(`${main}.includes('Working agents are not counted') && !${main}.includes('No agent is working')`,
    'An incomplete count does not say that no agent works');
  await js(`fixture.home.health.value = {level: 'ok', reasons: [], notChecked: ['backups']}; fixture.home.needsYou.value = {items: [], more: 0, complete: false}; fixture.home.jobs.value.attention = []; fixture.drives.drives = [fixture.drives.drives[0]]; fixture.attention = {entries: [], complete: true}; fixture.workAdmission = 'clear'`);
  await click('main [data-action=home-refresh]');
  await assert(`${text('main h1')} === 'anima-node-demo is on.' && ${text('[data-needs]')}.includes('not everything could be checked')`,
    'An empty list that is not complete does not mean that nothing needs a person');
  await js('fixture.busyServer()');
  await click('main [data-action=home-refresh]');
}

/** Every control of the first page before the server Home is on it, or one step away. */
async function checkControls({js, click, assert}) {
  await assert(`['sign-in', 'selfhost'].every(name => document.querySelector('main [data-action=' + name + ']')) &&
    ['Network', 'Storage', 'Workloads'].every(name => document.querySelector('main [data-page=' + name + ']')) &&
    ['CPU', 'Memory', 'Uptime'].every(name => ${text('#telemetry-readings')}.includes(name)) &&
    document.querySelector('header [data-action=lock]') && document.querySelector('header [data-remote-connections]') &&
    ['terminal', 'screen-off', 'restart', 'shutdown'].every(name => document.querySelector('footer [data-action=' + name + ']'))`,
  'Home keeps the controls and readings of the earlier first page');
  await js('fixture.enrolled = true');
  await click('main [data-action=home-refresh]');
  await assert(`document.querySelector('main [data-action=connection-details]') && ${main}.includes('Remote access')`, 'An enrolled computer keeps its connection details');
  await js('fixture.enrolled = false');
  await click('main [data-action=home-refresh]');
  await assert(`[...document.querySelectorAll('main button')].every(button => button.dataset.page || button.dataset.action)`, 'Every button of Home does something');
}

async function checkSizes({js, assert, cmd, shot}) {
  for (const [width, height] of [[390, 844], [320, 568]]) {
    await cmd('Emulation.setDeviceMetricsOverride', {width, height, deviceScaleFactor: 1, mobile: false});
    await assert(`document.documentElement.scrollWidth <= innerWidth &&
      [...document.querySelectorAll('main *')].every(element => element.closest('.unseen, #operation-status') || !element.checkVisibility() || element.closest('svg') || element.getBoundingClientRect().right <= innerWidth + 1) &&
      [...document.querySelectorAll('main button')].every(button => button.offsetHeight >= 44 && button.offsetWidth >= 44)`, `Home fits ${width} pixels with full targets`);
    await assert(`[...document.querySelectorAll('footer button .glyph')].length === 4 && [...document.querySelectorAll('footer button .glyph')].every(glyph => glyph.offsetWidth >= 16)`, 'The footer actions keep their icons on a phone');
    await assert(`document.querySelector('[data-needs]').getBoundingClientRect().top < document.querySelector('[data-jobs]').getBoundingClientRect().top`, 'What needs a person is first on a phone');
    await shot(`home-busy-${width}x${height}`);
    await assert(`(() => {
      const page = document.querySelector('main');
      page.scrollTop = page.scrollHeight;
      const gap = page.getBoundingClientRect().bottom - [...document.querySelectorAll('.home-grid .card')].at(-1).getBoundingClientRect().bottom;
      page.scrollTop = 0;
      return gap >= 0 && gap <= 40;
    })()`, 'The last part of Home ends just above the bottom bar');
  }
  await cmd('Emulation.setDeviceMetricsOverride', {width: 1280, height: 800, deviceScaleFactor: 1, mobile: false});
  await js('document.querySelector("main").scrollTop = 0');
}
