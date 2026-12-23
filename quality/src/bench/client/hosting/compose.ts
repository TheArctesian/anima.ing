// S43: the Compose editor with files of 1,000 lines: the paste, then from each key to the screen in the Compose file and in the environment file.
import type { Command } from "../../command.ts";
import { composeFile } from "../../hub/compose-text.ts";
import { summarise } from "../../samples.ts";
import { standIn, type Answers } from "../detail/answers.ts";
import { launch, pinToBrowserCpus, type Browser, type Page } from "../engine.ts";
import { clientOptions, print, startStack, stopStack, visit, write, type ClientOptions, type Stack } from "../stack.ts";
import { STALL_MS, armWhen, painted, sampled, until } from "../watch.ts";
import { ROW, hostingAnswers } from "./fleet.ts";

const COMPOSE = composeFile(63);
/** One line in 50 is no variable, so the list of problems below the field has 20 rows. */
const ENVIRONMENT = Array.from({ length: 1000 }, (_, at) => (at % 50 === 49 ? `not a variable ${at}` : `VARIABLE_${at}=value of ${at}`)).join("\n");
const KEYS = 12;

/** From the key to the first task after the next frame: the text of a field is no change of the document that a watch could see. */
const KEY_WATCH = `(() => {
  const keys = [];
  document.addEventListener('keydown', (event) => {
    requestAnimationFrame(() => {
      const after = new MessageChannel();
      after.port1.onmessage = () => { keys.push(performance.now() - event.timeStamp); after.port1.close(); };
      after.port2.postMessage(null);
    });
  }, true);
  window.__keys = keys;
})();`;

const FIELD = { compose: ".editor .code textarea", environment: '.editor textarea[placeholder="NAME=value"]' };
const LINES = "document.querySelectorAll('.editor .gutter > span').length";

const answers = (): Answers => ({ ...hostingAnswers(), HostingApplyTargets: () => ({ applicationApplyTargets: [{ id: "00000000-0000-7000-8000-000000000001", name: "device-0002" }] }) });

/** Presses a key in the middle of the text, each after the one before is on the screen; the pause moves each key to a different part of a frame. */
async function presses(page: Page, field: string, key: string): Promise<number[]> {
  await page.evaluate(`(() => {
    const field = document.querySelector(${JSON.stringify(field)});
    field.focus();
    const middle = field.value.indexOf('\\n', field.value.length / 2);
    field.setSelectionRange(middle, middle);
    window.__before = field.value.length;
    window.__keys.length = 0;
  })()`);
  for (let at = 0; at < KEYS; at++) {
    await page.keyboard.press(key);
    await until(page, `window.__keys.length === ${at + 1}`, STALL_MS);
    await Bun.sleep(40 + (at % 7) * 3);
  }
  const added = await page.evaluate<number>(`document.querySelector(${JSON.stringify(field)}).value.length - window.__before`);
  if (added !== KEYS) throw new Error(`bench: ${KEYS} keys added ${added} characters`);
  return page.evaluate<number[]>("[...window.__keys]");
}

type Edited = Record<"compose_paste" | "compose_key" | "compose_line" | "environment_key", number[]>;

async function editOnce(browser: Browser, stack: Stack): Promise<Edited> {
  const { context, page } = await visit(browser, stack.signed, { timed: true, script: KEY_WATCH });
  try {
    await standIn(context, answers());
    await page.goto(`${stack.signed.origin}/hosting`);
    await until(page, `document.querySelector('${ROW}')`, STALL_MS);
    await page.waitForLoadState("networkidle");
    await page.click('button:has-text("Deploy Compose")');
    await until(page, `document.querySelector('${FIELD.compose}')`, STALL_MS);
    await armWhen(page, `() => ${LINES} >= 1000`);
    await page.fill(FIELD.compose, COMPOSE);
    const { shown, typed } = await painted(page, STALL_MS);
    if (typed === null) throw new Error("bench: the paste has no input event");
    const compose = { compose_paste: [shown - typed], compose_key: await presses(page, FIELD.compose, "x") };
    const before = await page.evaluate<number>(LINES);
    const lines = await presses(page, FIELD.compose, "Enter");
    if ((await page.evaluate<number>(LINES)) !== before + KEYS) throw new Error("bench: the new lines have no number");
    await page.click('.editor [data-value="environment"]');
    await page.fill(FIELD.environment, ENVIRONMENT);
    await until(page, "document.querySelectorAll('.editor ul[aria-label=\"Environment file problems\"] li').length === 20", STALL_MS);
    return { ...compose, compose_line: lines, environment_key: await presses(page, FIELD.environment, "x") };
  } finally {
    await context.close();
  }
}

async function measureRun(options: ClientOptions, browser: Browser, stack: Stack): Promise<void> {
  const { all, stalls } = await sampled(options.samples, () => editOnce(browser, stack));
  const names = ["compose_paste", "compose_key", "compose_line", "environment_key"] as const;
  const medians = names.map((name) => {
    const samples = all.flatMap((one) => one[name]);
    const { median, p95, max } = summarise(samples);
    const counts = { p95_ms: p95, worst_ms: max, stalls };
    write(options, {
      metric: `s43-compose-edit-${name.replaceAll("_", "-")}`, unit: "ms", samples, counts,
      clock: { start: name === "compose_paste" ? "the input event" : "the keydown event", stop: "the first task after the next frame", where: `${options.browser} headless in the page, loopback` },
      notes: [`files of ${COMPOSE.split("\n").length} and ${ENVIRONMENT.split("\n").length} lines, ${KEYS} keys in the middle of each; the wait for the next frame is inside`],
    });
    print(name, samples, counts);
    return name === "compose_paste" ? 0 : median;
  });
  console.log(`METRIC slowest_key ${Math.max(...medians).toFixed(3)} ms`);
}

export const s43ComposeEdit: Command = async (root, args) => {
  const options = clientOptions(root, args, 18483);
  pinToBrowserCpus();
  const stack = await startStack(options);
  const browser = await launch(options.tree, options.browser);
  try {
    await sampled(1, () => editOnce(browser, stack));
    for (let run = 0; run < options.runs; run++) await measureRun(options, browser, stack);
    return 0;
  } finally {
    await browser.close();
    await stopStack(stack);
  }
};
