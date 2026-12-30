import {readFileSync} from 'node:fs';
import {resolve} from 'node:path';

/** Pictures of one state: as the console is, with light colours, and at 200%. */
const TOKENS = resolve(import.meta.dir, '../../../apps/client/src/styles/tokens.css');
const NORMAL = {width: 1280, height: 800, deviceScaleFactor: 1, mobile: false};
const DOUBLE = {width: 640, height: 400, deviceScaleFactor: 2, mobile: false};

/** Nothing leaves the window at the side, and each control is large enough. */
export const FITS = `document.documentElement.scrollWidth <= innerWidth &&
  [...document.querySelectorAll('main *, .dialog *')].every(element => element.closest('.unseen, #operation-status') || !element.checkVisibility() || element.getBoundingClientRect().right <= innerWidth + 1) &&
  [...document.querySelectorAll('main button, .dialog button')].every(button => !button.checkVisibility() || button.offsetHeight >= 44 && button.offsetWidth >= 44)`;

/** The console ships dark colours only. The light ones of the design system show that no colour here is fixed. */
async function light(js) {
  await js(`{ const style = document.createElement('style'); style.id = 'light-look'; style.textContent = ${JSON.stringify(readFileSync(TOKENS, 'utf8'))} + ':root{color-scheme:light!important}#anima-console{--text-tertiary:inherit}';
    document.head.append(style); document.documentElement.dataset.theme = 'light'; }`);
}
const dark = js => js(`document.querySelector('#light-look').remove(); delete document.documentElement.dataset.theme`);

export async function looks({js, cmd, assert, shot}, name) {
  await js('document.querySelector("main").scrollTop = 0');
  await shot(`${name}-dark`);
  await light(js);
  await shot(`${name}-light`);
  await cmd('Emulation.setDeviceMetricsOverride', DOUBLE);
  await shot(`${name}-light-200`);
  await dark(js);
  await assert(FITS, `${name} fits at 200%`);
  await shot(`${name}-dark-200`);
  await cmd('Emulation.setDeviceMetricsOverride', {width: 390, height: 844, deviceScaleFactor: 1, mobile: false});
  await assert(FITS, `${name} fits 390 pixels with full targets`);
  await shot(`${name}-dark-390`);
  await cmd('Emulation.setDeviceMetricsOverride', NORMAL);
  await js(`document.documentElement.style.fontSize = '200%'`);
  await assert(`document.documentElement.scrollWidth <= innerWidth && [...document.querySelectorAll('main *, .dialog *')].every(element => element.closest('.unseen, #operation-status') || !element.checkVisibility() || element.getBoundingClientRect().right <= innerWidth + 1)`, `${name} fits with text of twice the size`);
  await js(`document.documentElement.style.fontSize = ''`);
}
