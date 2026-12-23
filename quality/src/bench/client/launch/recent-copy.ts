// S19: the desktop start without its hub: from the start of the navigation to the first row of the kept copy of the devices (FND-007).
// The shell is a stand-in that gives the token and refuses every other command; the real window belongs to the desktop metrics.
import type { Command } from "../../command.ts";
import { launch, pinToBrowserCpus, type Browser, type BrowserContext, type Page, type Route } from "../engine.ts";
import { DEVICE_ROW } from "../screens.ts";
import { clientOptions, print, startStack, stopStack, visit, write, type Stack } from "../stack.ts";
import { operationOf } from "../traffic.ts";
import { painted } from "../watch.ts";

/** An answer with a longer text is not kept (`DESKTOP_LIMITS` in apps/client/src/lib/hub/recent/copy.ts). */
const LONGEST_COPY = 1_000_000;

const shell = (origin: string, token: string): string => `(() => {
  if (location.origin !== ${JSON.stringify(origin)}) return;
  window.isTauri = true;
  let callbacks = 0;
  window.__TAURI_INTERNALS__ = {
    metadata: { currentWindow: { label: 'main' }, currentWebview: { windowLabel: 'main', label: 'main' } },
    transformCallback: () => ++callbacks,
    invoke: (command) => command === 'access_token_read' ? Promise.resolve(${JSON.stringify(token)})
      : command === 'plugin:event|listen' ? Promise.resolve(++callbacks) : Promise.reject({ code: 'unavailable' }),
  };
  localStorage.setItem('anima.hubAddress', ${JSON.stringify(origin)});
})();`;

const KEPT = `new Promise((resolve, reject) => {
  const opening = indexedDB.open('anima-recent');
  opening.onerror = () => reject(new Error('no store'));
  opening.onsuccess = () => {
    const database = opening.result;
    const done = (answer) => { database.close(); resolve(answer); };
    if (!database.objectStoreNames.contains('copies')) return done(0);
    const all = database.transaction('copies').objectStore('copies').getAll();
    all.onsuccess = () => done(Math.max(0, ...all.result.filter((copy) => copy.key.includes('\\nDevices\\n')).map((copy) => copy.text.length)));
  };
})`;

interface DevicesAnswer {
  data?: { devices?: { totalCount: number; pageInfo: { hasNextPage: boolean }; edges: unknown[] } };
}

/** The answer of the hub with as many devices as a kept copy can hold. */
export function shortened(text: string, longest = LONGEST_COPY): { body: string; devices: number } {
  const answer = JSON.parse(text) as DevicesAnswer;
  const devices = answer.data?.devices;
  if (devices === undefined) return { body: text, devices: 0 };
  let body = text;
  while (body.length > longest && devices.edges.length > 1) {
    devices.edges.length = Math.min(devices.edges.length - 1, Math.floor((devices.edges.length * longest) / body.length));
    devices.totalCount = devices.edges.length;
    devices.pageInfo.hasNextPage = false;
    body = JSON.stringify(answer);
  }
  return { body, devices: devices.edges.length };
}

/** Between the page and the hub: the first start gets a short list; then each request fails as it does with no hub. */
class Between {
  reachable = true;
  devices = 0;

  async install(context: BrowserContext): Promise<void> {
    await context.route("**/graphql", (route) => this.#answer(route));
    await context.routeWebSocket(/\/graphql$/, (socket) => {
      if (this.reachable) socket.connectToServer();
      else void socket.close();
    });
  }

  async #answer(route: Route): Promise<void> {
    if (!this.reachable) return route.abort("connectionrefused");
    if (operationOf(route.request().postData()) !== "Devices") return route.continue();
    const response = await route.fetch();
    const { body, devices } = shortened(await response.text());
    this.devices = devices;
    return route.fulfill({ response, body });
  }
}

async function waitForCopy(page: Page): Promise<number> {
  for (let attempt = 0; attempt < 200; attempt++) {
    const length = await page.evaluate<number>(KEPT);
    if (length > 0) return length;
    await Bun.sleep(50);
  }
  throw new Error("bench: the client kept no copy of the devices in 10 s");
}

async function startWithoutHub(context: BrowserContext, origin: string): Promise<number> {
  const page = await context.newPage();
  await page.goto(`${origin}/`, { waitUntil: "commit" });
  const { shown } = await painted(page);
  if (!(await page.evaluate<string>("document.body.innerText")).includes("Not on the network")) throw new Error("bench: the client does not say that the hub is unreachable");
  await page.close();
  return shown;
}

async function samplesOf(browser: Browser, stack: Stack, count: number): Promise<{ samples: number[]; counts: Record<string, number> }> {
  const { origin } = stack.signed;
  const { context, page } = await visit(browser, stack.signed, { firstSelector: DEVICE_ROW, script: shell(origin, stack.hub.token), timed: true });
  const between = new Between();
  try {
    await between.install(context);
    await page.goto(`${origin}/`);
    await painted(page);
    const characters = await waitForCopy(page);
    await page.goto("about:blank");
    between.reachable = false;
    await startWithoutHub(context, origin);
    const samples: number[] = [];
    for (let sample = 0; sample < count; sample++) samples.push(await startWithoutHub(context, origin));
    return { samples, counts: { devices: between.devices, copy_characters: characters } };
  } finally {
    await context.close();
  }
}

export const s19RecentCopy: Command = async (root, args) => {
  const options = clientOptions(root, args, 18458);
  pinToBrowserCpus();
  const stack = await startStack(options);
  const browser = await launch(options.tree, options.browser);
  try {
    for (let run = 0; run < options.runs; run++) {
      const { samples, counts } = await samplesOf(browser, stack, options.samples);
      write(options, {
        metric: "s19-recent-copy", unit: "ms", samples, counts,
        clock: { start: "navigation start of the document, each request to the hub refused at once", stop: `the first task after the frame of the first \`${DEVICE_ROW}\``, where: `${options.browser} headless in the page, the shell is a stand-in` },
      });
      print("recent_copy", samples, counts);
    }
    return 0;
  } finally {
    await browser.close();
    await stopStack(stack);
  }
};
