import { expect, test } from '@playwright/test';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { installDesktopShell } from '../threads/desktop-shell';
import { EVERY_STATE, IDS } from '../threads/scenario';

interface Chunk {
  readonly at: number;
  readonly text: string;
}

const SEED = 593;
// The baseline left room for about two WebKit frames in the gap and 15 characters of variation.
const LIMITS = { p95GapMs: 120, charactersPerFrameSd: 55 };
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
  readonly frames: readonly { at: number; length: number }[];
}

function visibleMetrics(readings: Readings) {
  let previous = readings.initial;
  let lastUpdate: number | undefined;
  const gaps: number[] = [];
  const characters = readings.frames.map(({ at, length }) => {
    const added = length - previous;
    previous = length;
    if (added > 0) {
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
  };
}

test.setTimeout(25_000);
test.use({ viewport: { width: 1280, height: 900 }, reducedMotion: 'no-preference' });
test.skip(process.env['MEASURE_CODE_STREAM'] !== '1', 'The seeded stream timing check runs only when requested.');

test('measures visible characters per frame and p95 update gap in a bursty Code reply', async ({ page, context }) => {
  await installDesktopShell(context, EVERY_STATE);
  await context.addInitScript(() => {
    Reflect.set(window, '__TAURI_EVENT_PLUGIN_INTERNALS__', { unregisterListener: () => undefined });
  });
  await (await installSyntheticHub(context)).signIn();
  await page.goto(`${HUB_ORIGIN}/code`);
  await page.getByRole('button', { name: /Why does the gates run stop at limits/ }).first().click({ timeout: 5_000 });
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

  const chunks = burstStream();
  const readings = await page.evaluate(async ({ chunks, selector, thread }) => {
    const length = () => document.querySelector(selector)?.textContent?.length ?? 0;
    const initial = length();
    const expected = initial + chunks.reduce((sum, chunk) => sum + chunk.text.length, 0);
    const frames: { at: number; length: number }[] = [];
    const start = performance.now();
    for (const [index, chunk] of chunks.entries()) {
      window.setTimeout(() => window.dispatchEvent(new CustomEvent('gallery-runner-update', {
        detail: { thread, seq: 1_000 + index, change: 'said', event: { kind: 'text_delta', text: chunk.text } },
      })), chunk.at);
    }
    await new Promise<void>((done) => {
      const sample = (at: number): void => {
        const drawn = length();
        frames.push({ at, length: drawn });
        if (drawn >= expected || at - start > (chunks.at(-1)?.at ?? 0) + 3_000) done();
        else window.requestAnimationFrame(sample);
      };
      window.requestAnimationFrame(sample);
    });
    return { initial, expected, frames };
  }, { chunks, selector: STREAM, thread: IDS.talked });

  const metrics = visibleMetrics(readings);
  await test.info().attach('visible stream metrics', { body: JSON.stringify(metrics, null, 2), contentType: 'application/json' });
  console.log(JSON.stringify(metrics));
  expect(metrics.p95GapMs).toBeLessThanOrEqual(LIMITS.p95GapMs);
  expect(metrics.charactersPerFrameSd).toBeLessThanOrEqual(LIMITS.charactersPerFrameSd);
});
