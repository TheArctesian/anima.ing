// S80: the page System VPN: from the click to its nodes and its drawn globe, and from the click on a node to "Connected".
import { clicked, onDesk, sit, type Desk } from "../code/desk.ts";
import { measured, type Waits } from "../code/steps.ts";
import { worldOf } from "../code/world.ts";
import { MAP_RECORDER, complete, settledMap } from "../devices/atlas/drawn.ts";
import { linkSelector } from "../screens.ts";
import { STALL_MS, until } from "../watch.ts";
import { CITIES, NODES, VPN_SHELL, nodeName, vpnAnswers } from "./nodes.ts";

const LINK = linkSelector("/vpn");
const OPTIONS = { timeout: STALL_MS };
const ROWS = ".vpn-browser .exit-scroll button.exit-row";
const CONNECTED = "() => document.querySelector('.destination strong.active')?.textContent === 'Connected'";
/** A rented node of the first rows, so that the globe turns to its city. */
const CHOSEN = 4;

async function useOnce(desk: Desk): Promise<Waits> {
  const { context, page } = await sit(desk, worldOf([]), { script: `${VPN_SHELL}${MAP_RECORDER}`, answers: vpnAnswers() });
  try {
    await until(page, `document.querySelector('${LINK}')`, STALL_MS);
    await page.evaluate("window.__map.reset()");
    const nodes = await clicked(page, LINK, `() => document.querySelectorAll('${ROWS}').length === ${NODES}`, OPTIONS);
    const { frames } = await settledMap(page, STALL_MS);
    const whole = complete(frames);
    const pins = await page.evaluate<number>("document.querySelectorAll('.atlas button.pin').length");
    if (whole === undefined || pins !== CITIES) throw new Error(`bench: the globe has ${pins} pins, not ${CITIES}`);
    const globe = whole.at - (await page.evaluate<number>("window.__bench.clicked"));
    const connect = await clicked(page, `${ROWS}:nth-of-type(${CHOSEN + 1})`, CONNECTED, OPTIONS);
    const name = await page.evaluate<string>("document.querySelector('.destination b').textContent");
    if (!nodeName(CHOSEN).includes(name)) throw new Error(`bench: connected to ${name}`);
    return { vpn_open: Math.max(nodes, globe), vpn_nodes: nodes, vpn_globe: globe, vpn_connect: connect };
  } finally {
    await context.close();
  }
}

export const s80VpnOpen = onDesk((desk) => measured(desk, "s80", useOnce, {
  notes: [
    `${NODES} nodes that are present and the ${CITIES} cities of the page; vpn_open is the later one of the nodes and the globe`,
    "the stand-in shell and the hub answer at once: no tunnel starts, no route changes, and their time is not inside",
  ],
  clock: { start: "the click event", stop: "the first task after the frame with the content, or the first frame with all draw calls of the settled globe" },
}), useOnce);
