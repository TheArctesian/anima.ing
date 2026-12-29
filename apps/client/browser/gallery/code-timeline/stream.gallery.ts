import { expect, test, type BrowserContext, type Page } from '@playwright/test';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { ON_TITLE } from '../code-shell/draft';
import { installDesktopShell } from '../threads/desktop-shell';
import { EVERY_STATE, IDS } from '../threads/scenario';

interface Chunk {
  readonly at: number;
  readonly text: string;
}

const SEED = 593;
// Keep the paced improvement below the unpaced baseline. Tracking includes the browser's next paint.
const LIMITS = { p95GapMs: 50, charactersPerFrameSd: 25, largestVisibleFrame: 120, firstDrawMs: 75, tailDrawMs: 190 };
const STREAM = '.prose[data-streaming]';

function burstStream(): readonly Chunk[] {
  let state = SEED;
  const random = (range: number): number => {
    state = (Math.imul(state, 1_664_525) + 1_013_904_223) >>> 0;
    return state % range;
  };
  const chunks: Chunk[] = [];
  let next = 25;
  for (let burst = 0; burst < 24; burst++) {
    const deltas = 3 + random(4);
    for (let index = 0; index < deltas; index++) {
      chunks.push({ at: next + index * 4, text: ' word'.repeat(2 + random(7)) });
    }
    next += 65 + random(50);
  }
  return chunks;
}

interface Readings {
  readonly initial: number;
  readonly expected: number;
  readonly firstDelivery: number;
  readonly lastDelivery: number;
  readonly frames: readonly { at: number; length: number; lines: number; tailVisible: boolean }[];
}

async function measureBurst(page: Page): Promise<Readings> {
  const chunks = burstStream();
  return page.evaluate(async ({ chunks, selector, thread }) => {
    const length = () => document.querySelector(selector)?.textContent?.length ?? 0;
    const initial = length();
    const measure = () => {
      const prose = document.querySelector<HTMLElement>(selector);
      const paragraph = prose?.querySelector('p');
      const viewport = prose?.closest('[aria-label="Conversation"]')?.getBoundingClientRect();
      if (paragraph === undefined || paragraph === null || viewport === undefined) return { lines: 0, tailVisible: false };
      const bounds = paragraph.getBoundingClientRect();
      const lineHeight = Number.parseFloat(getComputedStyle(paragraph).lineHeight);
      return { lines: Math.round(bounds.height / lineHeight), tailVisible: bounds.bottom <= viewport.bottom + 1 && bounds.bottom > viewport.top + lineHeight };
    };
    const expected = initial + chunks.reduce((sum, chunk) => sum + chunk.text.length, 0);
    const frames: { at: number; length: number; lines: number; tailVisible: boolean }[] = [];
    let firstDelivery = 0;
    let lastDelivery = 0;
    const start = performance.now();
    for (const [index, chunk] of chunks.entries()) {
      window.setTimeout(() => {
        lastDelivery = performance.now();
        if (index === 0) firstDelivery = lastDelivery;
        window.dispatchEvent(new CustomEvent('gallery-runner-update', {
          detail: { thread, seq: 1_000 + index, change: 'said', event: { kind: 'text_delta', text: chunk.text } },
        }));
      }, chunk.at);
    }
    await new Promise<void>((done) => {
      const sample = (at: number): void => {
        const drawn = length();
        frames.push({ at, length: drawn, ...measure() });
        if (drawn >= expected || at - start > (chunks.at(-1)?.at ?? 0) + 3_000) done();
        else window.requestAnimationFrame(sample);
      };
      window.requestAnimationFrame(sample);
    });
    return { initial, expected, firstDelivery, lastDelivery, frames };
  }, { chunks, selector: STREAM, thread: IDS.talked });

}

function visibleMetrics(readings: Readings) {
  let previous = readings.initial;
  let lastUpdate: number | undefined;
  let firstUpdate: number | undefined;
  let previousLines: number | undefined;
  let largestVisibleFrame = 0;
  let linesInThatFrame = 0;
  const gaps: number[] = [];
  const characters = readings.frames.map(({ at, length, lines, tailVisible }) => {
    const added = length - previous;
    previous = length;
    if (tailVisible && added > largestVisibleFrame) {
      largestVisibleFrame = added;
      linesInThatFrame = lines - (previousLines ?? lines);
    }
    previousLines = lines;
    if (added > 0) {
      firstUpdate ??= at;
      if (lastUpdate !== undefined) gaps.push(at - lastUpdate);
      lastUpdate = at;
    }
    return added;
  });
  expect(previous).toBe(readings.expected);
  expect(Math.min(...characters)).toBeGreaterThanOrEqual(0);
  expect(gaps.length).toBeGreaterThan(20);
  gaps.sort((a, b) => a - b);
  const mean = characters.reduce((sum, count) => sum + count, 0) / characters.length;
  const deviation = Math.sqrt(characters.reduce((sum, count) => sum + (count - mean) ** 2, 0) / characters.length);
  return {
    seed: SEED,
    frames: characters.length,
    visibleUpdates: gaps.length + 1,
    p95GapMs: gaps[Math.ceil(gaps.length * 0.95) - 1] ?? Number.POSITIVE_INFINITY,
    charactersPerFrameSd: deviation,
    largestFrame: Math.max(...characters),
    largestVisibleFrame,
    linesInThatFrame,
    firstDrawMs: (firstUpdate ?? 0) - readings.firstDelivery,
    tailDrawMs: (lastUpdate ?? 0) - readings.lastDelivery,
  };
}

async function openStream(page: Page, context: BrowserContext): Promise<void> {
  await installDesktopShell(context, EVERY_STATE);
  await context.addInitScript(() => {
    Reflect.set(window, '__TAURI_EVENT_PLUGIN_INTERNALS__', { unregisterListener: () => undefined });
  });
  await (await installSyntheticHub(context)).signIn();
  await page.goto(`${HUB_ORIGIN}/code`);
  await page.getByRole('button', { name: /Why does the gates run stop at limits/ }).first().click({ ...ON_TITLE, timeout: 5_000 });
  await expect(page.getByRole('region', { name: 'Conversation' }).getByText(/So the way out of a failed limit/)).toBeVisible();
  const initialRow = EVERY_STATE.running.find((row) => row['id'] === IDS.talked);
  expect(initialRow).toBeDefined();
  await page.evaluate(({ thread, initialRow }) => {
    const send = (detail: unknown): void => { window.dispatchEvent(new CustomEvent('gallery-runner-update', { detail })); };
    send({ thread, seq: 997, change: 'state', state: 'working', row: { ...initialRow, state: 'working', started: new Date().toISOString() } });
    send({ thread, seq: 998, change: 'prompt', text: 'Keep writing', source: 'person' });
    send({ thread, seq: 999, change: 'said', event: { kind: 'text_delta', text: 'Seeded stream' } });
  }, { thread: IDS.talked, initialRow });
  await expect(page.locator(STREAM)).toHaveText('Seeded stream');
  await page.evaluate(() => document.fonts.ready);
}

test.setTimeout(25_000);
test.use({ viewport: { width: 1280, height: 900 }, reducedMotion: 'no-preference' });
test.skip(process.env['MEASURE_CODE_STREAM'] !== '1', 'The seeded stream timing check runs only when requested.');

test('measures visible characters per frame and p95 update gap in a bursty Code reply', async ({ page, context }) => {
  await openStream(page, context);
  const readings = await measureBurst(page);
  const metrics = visibleMetrics(readings);
  await test.info().attach('visible stream metrics', { body: JSON.stringify(metrics, null, 2), contentType: 'application/json' });
  await page.screenshot({ path: test.info().outputPath('paced-reply.png') });
  console.log(JSON.stringify(metrics));
  expect(metrics.p95GapMs).toBeLessThanOrEqual(LIMITS.p95GapMs);
  expect(metrics.charactersPerFrameSd).toBeLessThanOrEqual(LIMITS.charactersPerFrameSd);
  expect(metrics.largestVisibleFrame).toBeLessThanOrEqual(LIMITS.largestVisibleFrame);
  expect(metrics.firstDrawMs).toBeLessThanOrEqual(LIMITS.firstDrawMs);
  expect(metrics.tailDrawMs).toBeLessThanOrEqual(LIMITS.tailDrawMs);
});

test('a finished stream reveals and copies its full reply on the next frame', async ({ page, context }) => {
  await openStream(page, context);
  const reply = `Seeded stream${' words from the runner'.repeat(9)}`;
  const shown = await emitAndRead(page, [{ kind: 'text_delta', text: reply.slice('Seeded stream'.length) }], STREAM);
  expect(shown).not.toBe(reply);
  expect(reply.startsWith(shown)).toBe(true);
  const selected = await page.locator(STREAM).evaluate((node) => {
    const selection = window.getSelection();
    if (selection === null) throw new Error('No selection');
    const range = document.createRange();
    range.selectNodeContents(node);
    selection.removeAllRanges();
    selection.addRange(range);
    const text = selection.toString();
    selection.removeAllRanges();
    return { text, visible: node.textContent };
  });
  // Selecting a whole paragraph can include its trailing block separator.
  expect(selected.text.trimEnd()).toBe(selected.visible?.trimEnd());

  await page.evaluate(() => {
    Object.defineProperty(navigator, 'clipboard', {
      configurable: true,
      value: { writeText: async (text: string) => { Reflect.set(window, '__copiedStream', text); } },
    });
  });
  // The runner sets the thread idle when the turn ends: only then is the turn done and its reply whole.
  const row = EVERY_STATE.running.find((each) => each['id'] === IDS.talked);
  const final = await page.evaluate(async ({ thread, reply, row }) => {
    const send = (detail: unknown): void => { window.dispatchEvent(new CustomEvent('gallery-runner-update', { detail })); };
    send({ thread, seq: 1100, change: 'said', event: { kind: 'message', text: reply, parent: null } });
    send({ thread, seq: 1101, change: 'said', event: { kind: 'turn_ended', outcome: 'completed', detail: null } });
    send({ thread, seq: 1102, change: 'state', state: 'idle', row: { ...row, state: 'idle', started: new Date(Date.now() - 60_000).toISOString() } });
    await new Promise<void>((done) => window.requestAnimationFrame(() => { done(); }));
    return [...document.querySelectorAll('.final:last-child .prose')].at(-1)?.textContent ?? '';
  }, { thread: IDS.talked, reply, row });
  expect(final).toBe(reply);
  const finished = page.locator('.final').filter({ hasText: reply });
  await finished.getByRole('button', { name: 'Copy message' }).focus();
  await finished.getByRole('button', { name: 'Copy message' }).press('Enter');
  expect(await page.evaluate(() => Reflect.get(window, '__copiedStream'))).toBe(reply);
});

test('reduced motion paints a newly received suffix on the next frame', async ({ page, context }) => {
  await openStream(page, context);
  const pending = ' words from the runner'.repeat(9);
  expect(await emitAndRead(page, [{ kind: 'text_delta', text: pending }], STREAM)).not.toBe(`Seeded stream${pending}`);
  await page.emulateMedia({ reducedMotion: 'reduce' });
  const suffix = ' with reduced motion';
  const shown = await emitAndRead(page, [{ kind: 'text_delta', text: suffix }], STREAM, 1001);
  expect(shown).toBe(`Seeded stream${pending}${suffix}`);
});

test('reopening a live reply displays all received text on its first render', async ({ page, context }) => {
  await openStream(page, context);
  const suffix = ' words already received'.repeat(12);
  expect(await emitAndRead(page, [{ kind: 'text_delta', text: suffix }], STREAM)).not.toBe(`Seeded stream${suffix}`);
  const firstRender = await page.evaluate(async ({ other, original, selector }) => {
    const button = (id: string) => document.querySelector<HTMLButtonElement>(`[data-thread="${id}"] > button.main`);
    button(other)?.click();
    await new Promise<void>((done) => window.requestAnimationFrame(() => { done(); }));
    if (document.querySelector(selector) !== null) throw new Error('The old reply was not unmounted');
    return new Promise<string>((done, fail) => {
      const observer = new MutationObserver(() => {
        const next = document.querySelector(selector);
        if (next === null) return;
        observer.disconnect();
        clearTimeout(timeout);
        done(next.textContent ?? '');
      });
      const timeout = setTimeout(() => {
        observer.disconnect();
        fail(new Error('The live reply did not reopen'));
      }, 2000);
      observer.observe(document.body, { childList: true, subtree: true });
      button(original)?.click();
    });
  }, { other: IDS.asks, original: IDS.talked, selector: STREAM });
  expect(firstRender).toBe(`Seeded stream${suffix}`);
});

function emitAndRead(page: Page, events: readonly Record<string, unknown>[], selector: string, seq = 1000): Promise<string> {
  return page.evaluate(async ({ thread, events, selector, seq }) => {
    for (const [index, event] of events.entries()) {
      window.dispatchEvent(new CustomEvent('gallery-runner-update', {
        detail: { thread, seq: seq + index, change: 'said', event },
      }));
    }
    await new Promise<void>((done) => window.requestAnimationFrame(() => { done(); }));
    return [...document.querySelectorAll(selector)].at(-1)?.textContent ?? '';
  }, { thread: IDS.talked, events, selector, seq });
}
