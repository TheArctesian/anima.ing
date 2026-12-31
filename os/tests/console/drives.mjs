import {reopen} from './home.mjs';

const list = `document.querySelector('[data-drive-list]')?.textContent`;
const risk = `document.querySelector('[data-drive-risk]')?.textContent`;
const main = `document.querySelector('main').textContent`;

export async function checkDrives(tools) {
  const {js, click, assert, cmd, shot} = tools;
  await js('fixture.savedOperations = {...fixture.operations}');
  await reopen(tools, false);
  await click('nav [data-page=Storage]');
  await assert(`${list}.includes('This version of Anima OS does not check the health of drives.') && ${main}.includes('/dev/nvme0n1') && ${risk}.includes('cannot confirm a second copy')`,
    'An earlier system keeps its disk list and says that it does not check health');
  await js('fixture.drives = null');
  await reopen(tools, true);
  await click('nav [data-page=Storage]');
  await assert(`${list}.includes('Drive health has not been read yet.') && ${main}.includes('has not been measured yet')`, 'Before the first check there is no health and no invented sizes');

  await js(`fixture.busyServer(); fixture.drives.drives[1].model = 'Archive <disk>'; fixture.drives.drives.push(fixture.silentDrive);
    fixture.usage.kinds = fixture.usage.kinds.filter(share => !share.kind.startsWith('app')); fixture.usage.kinds.at(-1).bytes = 11 * 1024 ** 3;
    fixture.usage.notMeasured = ['apps', 'app-data'].map(kind => ({kind, reason: 'docker-unavailable'}))`);
  await click('main [data-action=storage-refresh]');
  await assert(`JSON.stringify([...document.querySelectorAll('[data-drive-health]')].map(drive => drive.dataset.driveHealth)) === '["good","watch","unknown"]'`,
    'A drive without a reading is not shown as healthy');
  await assert(`${list}.includes('Some spots on it are damaged.') && ${list}.includes('Its USB adapter does not pass on health readings.') &&
    ${list}.includes('41 °C') && ${list}.includes('6% worn') && ${list}.includes('Temperature not known') && ${list}.includes('2 errors seen')`,
  'Each drive gives its reason in words, its temperature, its wear and its errors');
  await assert(`${list}.includes('Archive <disk>') && !document.querySelector('main disk')`, 'The model of a drive stays text');
  await assert(`${risk}.includes('A failed drive loses what is on it') && ![...document.querySelectorAll('main button')].some(button => /protect/i.test(button.textContent))`,
    'Without protection the page says that a failure loses data, and offers nothing it cannot do');
  await assert(`${main}.includes('Agent workspaces3.0 GiB') &&
    document.querySelector('[data-not-measured]').textContent.includes('App programs (Docker did not answer), App data (Docker did not answer)')`, 'The page says what fills the space and what was not measured');
  await assert(`document.querySelector('[data-data-volumes]') && ${main}.includes('Used') && ${main}.includes('Available') && ${main}.includes('Total') &&
    ${main}.includes('If you go back to the previous system, your data stays as it is.') && document.querySelector('main [data-action=storage-refresh]')`, 'The earlier storage readings and controls stay');
  await assert(`document.querySelector('[data-drive-health=watch] .drive-state').innerText.startsWith('Keep an eye on it · Some spots on it are damaged.') &&
    document.querySelector('[data-drive-health=watch] strong').nextElementSibling.matches('.drive-state')`, 'The reason stands next to the state, before the numbers of the drive');
  await assert(`${list}.includes('3.6 TiB') && ${list}.includes('128.0 GiB') && !/\\d{4,}\\.\\d GiB/.test(document.querySelector('main').innerText)`, 'A large size is in TiB');
  await shot('drives-watch-unknown', 'main [data-drive-health=watch]');
  await js('fixture.busyServer()');
  await click('main [data-action=storage-refresh]');
  await assert(`document.querySelector('[data-drive-verdict]').textContent === '1 of 2 drives needs watching.'`, 'Drives gives the same count as Home');
  await assert(`${main}.includes('App dataAbout 5.0 GiB') && !document.querySelector('[data-not-measured]')`, 'An estimate is called one');
  await shot('drives-busy-1280x800');
  for (const [width, height] of [[390, 844], [320, 568]]) {
    await cmd('Emulation.setDeviceMetricsOverride', {width, height, deviceScaleFactor: 1, mobile: false});
    await assert(`document.documentElement.scrollWidth <= innerWidth && [...document.querySelectorAll('main .card *')].every(element =>
      !element.checkVisibility() || element.closest('svg') || element.getBoundingClientRect().right <= innerWidth + 1)`, `Drives fits ${width} pixels`);
    await shot(`drives-busy-${width}x${height}`);
  }
  await cmd('Emulation.setDeviceMetricsOverride', {width: 1280, height: 800, deviceScaleFactor: 1, mobile: false});
  await checkOldReadings(tools);
  await js('fixture.quietServer()');
  await js('fixture.operations = fixture.savedOperations');
}

async function checkOldReadings({js, click, assert}) {
  await js('fixture.failDrives = true');
  await click('main [data-action=storage-refresh]');
  await assert(`${list}.includes('They may be out of date.') && ${list}.includes('Archive')`, 'A failed read keeps the last drives and says that they are old');
  const verdict = `document.querySelector('[data-drive-verdict]').textContent`, first = `document.querySelector('[data-drive-health] .drive-state').innerText`;
  const states = `[...document.querySelectorAll('[data-drive-health]')].map(drive => drive.dataset.driveHealth).join()`;
  await js(`delete fixture.failDrives; fixture.drives.drives.pop(); fixture.drives.age = {state: 'stale', seconds: 50400}; fixture.usage.age = {state: 'stale', seconds: 14400}`);
  await click('main [data-action=storage-refresh]');
  await assert(`${verdict} === 'The drive was healthy 14 hours ago.' && ${first} === 'Healthy 14 hours ago' && ${list}.includes('These readings are from 14 hours ago.') &&
    ${main}.includes('These readings are from 4 hours ago.')`, 'A good result that the system calls stale is shown only with its age');
  await click('nav [data-page=Overview]');
  await assert(`${verdict} === 'The drive was healthy 14 hours ago.'`, 'Home gives the age too');
  await click('nav [data-page=Storage]');
  await js(`fixture.drives.age = {state: 'unknown'}; fixture.drives.drives[0].temperatureC = 41`);
  await click('main [data-action=storage-refresh]');
  await assert(`${verdict} === 'The drive could not be checked.' && ${states} === 'unknown' && ${list}.includes('The time of its last reading is not known.') && !${list}.includes('41 °C')`,
    'A reading that is dated in the future says nothing about a drive');
  await js(`fixture.busyServer(); fixture.drives.drives[0].healthAt = new Date(Date.now() - 3 * 86400000).toISOString(); fixture.drives.drives[0].temperatureC = null`);
  await click('main [data-action=storage-refresh]');
  await assert(`${verdict} === '1 of 2 drives needs watching. 1 of 2 drives was healthy when it last answered.' && ${first}.startsWith('Healthy when it last answered, ')`,
    'The earlier answer of a drive that sleeps is not called its health of now');
  await js(`fixture.drives.drives[0].health = 'surprise'; fixture.drives.drives[1].reason = 'new-code'; fixture.drives.protection = {state: 'new-state'}`);
  await click('main [data-action=storage-refresh]');
  await assert(`document.querySelector('[data-drive-health]').dataset.driveHealth === 'unknown' && ${list}.includes('No reason was given.') &&
    ${risk}.includes('cannot confirm a second copy')`, 'A state that this console does not know is never shown as good');
}
