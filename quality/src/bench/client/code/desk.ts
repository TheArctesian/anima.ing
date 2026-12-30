// The page Code of the desktop application without its shell: the build of the measured tree on the in-browser synthetic hub, with the stand-in shell of the gallery.
import { join } from "node:path";
import type { Command } from "../../command.ts";
import { standIn, type Answers } from "../detail/answers.ts";
import { launch, pinToBrowserCpus, type Browser, type BrowserContext, type Page } from "../engine.ts";
import { linkSelector, START_SCREEN } from "../screens.ts";
import { clientOptions, type ClientOptions } from "../stack.ts";
import { watchTraffic, type Traffic } from "../traffic.ts";
import { STALL_MS, armWhen, install, painted, until } from "../watch.ts";
import { lastWords, type Talk, type World } from "./world.ts";

interface SyntheticHub {
  signIn(): Promise<void>;
}

type Device = Record<string, unknown>;

interface Fixtures {
  devices: Device[];
  extensionsOn?: readonly string[];
}

/** What a metric changes in the fixtures of the synthetic hub (`Options` in `apps/client/browser/synthetic/synthetic-hub.ts`). */
interface HubOptions {
  fixtures?: (loaded: Fixtures) => Fixtures;
}

/** The modules of the browser tests of the measured tree: the harness has no copy of them. */
interface Stage {
  origin: string;
  /** The account of the synthetic hub. */
  operator: { username: string; password: string; code: string };
  installHub(context: BrowserContext, options: HubOptions): Promise<SyntheticHub>;
  installShell(context: BrowserContext, world: World): Promise<void>;
}

async function stageOf(tree: string): Promise<Stage> {
  const folder = join(tree, "apps", "client", "browser");
  const { HUB_ORIGIN, OPERATOR } = (await import(join(folder, "synthetic", "access.ts"))) as { HUB_ORIGIN: string; OPERATOR: Stage["operator"] };
  const { installSyntheticHub } = (await import(join(folder, "synthetic", "synthetic-hub.ts"))) as { installSyntheticHub: Stage["installHub"] };
  const { installDesktopShell } = (await import(join(folder, "gallery", "threads", "desktop-shell.ts"))) as { installDesktopShell: Stage["installShell"] };
  return { origin: HUB_ORIGIN, operator: OPERATOR, installHub: installSyntheticHub, installShell: installDesktopShell };
}

/** The name of the synthetic hub is a real one: what its routes would miss meets a proxy that refuses each connection. */
const NO_WAY_OUT = { server: "http://127.0.0.1:9" };

export interface Desk {
  options: ClientOptions;
  browser: Browser;
  stage: Stage;
}

export interface Seat {
  context: BrowserContext;
  page: Page;
  traffic: Traffic;
}

const DEVICE_ID = "0190d000-0000-7000-8000-";
/** The ID of a generated device, from 0. */
export const deviceId = (at: number): string => `${DEVICE_ID}${at.toString(16).padStart(12, "0")}`;
export const deviceName = (at: number): string => `node-${String(at).padStart(4, "0")}`;

/** Devices like the first of the fixtures that offers SSH, after those of the fixtures. */
const withMore = (count: number, extensions: readonly string[]): HubOptions => ({
  fixtures: (loaded) => {
    const like = loaded.devices.find((device) => device["name"] === "gpu-box");
    if (like === undefined) throw new Error("bench: the fixtures of the synthetic hub have no gpu-box");
    return { ...loaded, extensionsOn: extensions, devices: [...loaded.devices, ...Array.from({ length: count }, (_, at) => ({ ...like, id: deviceId(at), name: deviceName(at) }))] };
  },
});

interface Around {
  /** Runs before the scripts of the page. */
  script?: string;
  counted?: boolean;
  /** Generated devices of the hub. */
  devices?: number;
  /** The extensions that are on, by key. */
  extensions?: readonly string[];
  /** Answers of the harness in place of the synthetic hub. */
  answers?: Answers;
}

/** A new context on a screen with a link to Code, once the shell sent the updates of its threads. */
export async function sit({ browser, stage }: Desk, world: World, { script, counted = false, devices = 0, extensions = [], answers }: Around = {}): Promise<Seat> {
  const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, proxy: NO_WAY_OUT });
  try {
    if (script !== undefined) await context.addInitScript(script);
    await install(context);
    // The event module of Tauri asks for it when a watch ends.
    await context.addInitScript("window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener: () => undefined };");
    await stage.installShell(context, world);
    await (await stage.installHub(context, withMore(devices, extensions))).signIn();
    // A worker of WebKit reads a file that the page gives it through the routes too, and the synthetic hub would answer with its page.
    await context.route(/^blob:/, (route) => route.continue());
    if (answers !== undefined) await standIn(context, answers);
    const page = await context.newPage();
    const traffic = watchTraffic(page, counted);
    await page.goto(`${stage.origin}${START_SCREEN}`);
    await until(page, `document.querySelector('${linkSelector("/code")}')`, STALL_MS);
    await page.waitForLoadState("networkidle");
    return { context, page, traffic };
  } catch (error) {
    await context.close();
    throw error;
  }
}

/** A new context of a browser that is not signed in, without the shell of the desktop application; `first` is armed in each document. */
export async function signedOut({ browser, stage }: Desk, devices: number, first: string, script: string): Promise<{ context: BrowserContext; page: Page }> {
  const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, proxy: NO_WAY_OUT });
  try {
    await context.addInitScript(script);
    await install(context, first);
    await stage.installHub(context, withMore(devices, []));
    return { context, page: await context.newPage() };
  } catch (error) {
    await context.close();
    throw error;
  }
}

export const rowOf = (talk: Talk): string => `[data-thread="${talk.id}"] button.main`;

/** The actions of a row cover its middle while the pointer is over it: a click goes to the start of the title. */
export const ON_TITLE = { position: { x: 24, y: 12 }, timeout: STALL_MS };

/** The source of a condition: the last turn of a thread, with the end of its answer, is in the conversation. */
export const shows = (talk: Talk): string =>
  `() => [...document.querySelectorAll('[aria-label="Conversation"] [data-turn-key]')].at(-1)?.textContent.includes(${JSON.stringify(lastWords(talk))}) === true`;

/** From the click to the first task after the frame that shows the content. */
export async function clicked(page: Page, target: string, condition: string, options: { timeout: number; position?: { x: number; y: number } } = ON_TITLE): Promise<number> {
  await armWhen(page, condition);
  await page.click(target, options);
  const { shown, clicked: at } = await painted(page, STALL_MS);
  if (at === null || shown < at) throw new Error(`bench: ${target} showed its content before the click`);
  return shown - at;
}

/** Each key after the one before is on the screen, from its keydown event (`KEY_WATCH`); the pause moves each to a different part of a frame. */
export async function eachKey(page: Page, keys: readonly string[]): Promise<number[]> {
  await page.evaluate("window.__keys.length = 0");
  for (const [at, key] of keys.entries()) {
    await page.keyboard.press(key);
    await until(page, `window.__keys.length === ${at + 1}`, STALL_MS);
    await Bun.sleep(40 + (at % 7) * 3);
  }
  return page.evaluate<number[]>("[...window.__keys]");
}

/** The key of the commands of the page on this system. */
export const MOD = process.platform === "darwin" ? "Meta" : "Control";

/** From a key of the page to the first task after the frame that shows what it opens. */
export async function openedByKey(page: Page, key: string, condition: string): Promise<number> {
  await armWhen(page, condition);
  await page.keyboard.press(key);
  const { shown, keyed } = await painted(page, STALL_MS);
  if (keyed === null || shown < keyed) throw new Error(`bench: ${key} showed its content before the key`);
  return shown - keyed;
}

export const whereOf = (desk: Desk): string => `${desk.options.browser} headless in the page, in-browser synthetic hub and stand-in shell`;

/** The page Code with a thread open. */
export async function openTalk(page: Page, talk: Talk): Promise<void> {
  await page.click(linkSelector("/code"));
  await until(page, `document.querySelector('${rowOf(talk)}')`, STALL_MS);
  await page.click(rowOf(talk), ON_TITLE);
  await until(page, `(${shows(talk)})()`, STALL_MS);
  await page.waitForLoadState("networkidle");
}

/** One browser for a metric: a run that is not measured, then `--runs`. */
export const onDesk = (measure: (desk: Desk) => Promise<void>, warm: (desk: Desk) => Promise<unknown>): Command => async (root, args) => {
  const options = clientOptions(root, args, 0);
  pinToBrowserCpus();
  const stage = await stageOf(options.tree);
  const browser = await launch(options.tree, options.browser);
  try {
    const desk = { options, browser, stage };
    await warm(desk);
    for (let run = 0; run < options.runs; run++) await measure(desk);
    return 0;
  } finally {
    await browser.close();
  }
};
