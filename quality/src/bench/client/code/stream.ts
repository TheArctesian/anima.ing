// S49: frame gaps while a reply of 20 KB of Markdown comes at 50 chunks a second into a thread of 2,000 entries and into a short one; the control is the same thread at work with no text.
import { besideControl, frameCounts, recorded } from "../frames.ts";
import { print, write } from "../stack.ts";
import { until } from "../watch.ts";
import { onDesk, openTalk, sit, type Desk } from "./desk.ts";
import { LONG, TYPICAL, nextSeq, runningRow, worldOf, type Talk } from "./world.ts";

const CHUNK_MS = 20;
const CONTROL_MS = 3000;
/** The page keeps 20,000 characters of a reply that comes (`OUTPUT_CHARS`). */
const REPLY_CHARS = 19_900;
const END = "End of the reply.";
const REPLY = '[aria-label="Conversation"] .prose[data-streaming]';

const PART = [
  "## A part of the answer",
  "The store reads the rows of **one device** in one statement, and `graphql.rs` gives them to the page in the order of the names. The test counts the statements of the request, so a second read fails it.",
  "- The first point names `store.rs` and its index.\n- The second point says what the page shows.\n- The third point is the test `api_005`.",
  "```rust\nfn rows(device: DeviceId) -> Vec<Row> {\n    store.read(device).into_iter().filter(Row::is_shown).collect()\n}\n```",
  "| File | Lines |\n|---|---|\n| store.rs | 214 |\n| graphql.rs | 96 |",
].join("\n\n");

/** The whole reply, cut where a chunk ends (pure). */
export function chunksOf(chunks: number): string[] {
  const body = `${PART}\n\n`.repeat(Math.ceil(REPLY_CHARS / PART.length)).slice(0, REPLY_CHARS - END.length - 8);
  const text = `${body}\n\`\`\`\n\n${END}`;
  const size = Math.ceil(text.length / chunks);
  return Array.from({ length: Math.ceil(text.length / size) }, (_, at) => text.slice(at * size, (at + 1) * size));
}

const world = worldOf([LONG, TYPICAL]);
const chunks = chunksOf(400);

const TAIL = `document.querySelector('${REPLY}')?.textContent.endsWith(${JSON.stringify(END)}) === true`;

/** Runs in the page: the shell gives each chunk at its time, late when the page is busy, as the events of the shell do; `end` is the frame that finds the end of the reply. */
const send = (talk: Talk): string => `(() => {
  const chunks = ${JSON.stringify(chunks)};
  const sent = { count: 0, last: 0, end: 0 };
  window.__sent = sent;
  const start = performance.now();
  const next = () => {
    while (sent.count < chunks.length && performance.now() - start >= sent.count * ${CHUNK_MS}) {
      window.dispatchEvent(new CustomEvent('gallery-runner-update', { detail: { thread: '${talk.id}', seq: ${nextSeq(talk) + 2} + sent.count, change: 'said', event: { kind: 'text_delta', text: chunks[sent.count] } } }));
      sent.count++;
      sent.last = performance.now();
    }
    if (sent.count < chunks.length) setTimeout(next, Math.max(0, start + sent.count * ${CHUNK_MS} - performance.now()));
  };
  // Only after the last chunk, and once a frame: to read the text of the reply takes the time of the page.
  const ended = () => {
    if (sent.count === chunks.length && ${TAIL}) sent.end = performance.now();
    else requestAnimationFrame(ended);
  };
  next();
  ended();
})()`;

/** Runs in the page: the person asks, and the program of the thread is at work. */
export const begin = (talk: Talk): string => `(() => {
  const send = (detail) => window.dispatchEvent(new CustomEvent('gallery-runner-update', { detail }));
  send({ thread: '${talk.id}', seq: ${nextSeq(talk)}, change: 'state', state: 'working', row: ${JSON.stringify(runningRow(talk, "working"))} });
  send({ thread: '${talk.id}', seq: ${nextSeq(talk) + 1}, change: 'prompt', text: 'Write the whole answer.', source: 'person' });
})()`;


async function streamOnce(desk: Desk, name: string, talk: Talk): Promise<void> {
  const { context, page } = await sit(desk, world);
  try {
    await openTalk(page, talk);
    await page.evaluate(begin(talk));
    await until(page, `document.querySelector('[aria-label="Conversation"]').textContent.includes('Write the whole answer.')`);
    const idle = await recorded(page, CONTROL_MS, async (stop) => {
      while (!stop()) await Bun.sleep(50);
      return {};
    });
    const busy = await recorded(page, 0, async () => {
      await page.evaluate(send(talk));
      await until(page, "window.__sent.end > 0");
      return page.evaluate<Record<string, number>>("({ chunks_sent: window.__sent.count, tail_ms: window.__sent.end - window.__sent.last })");
    });
    const drawn = await page.evaluate<Record<string, number>>(`({ reply_characters: document.querySelector('${REPLY}').textContent.length, reply_blocks: document.querySelector('${REPLY}').children.length, turns: document.querySelectorAll('[data-turn-key]').length })`);
    const counts = { ...frameCounts(busy.log), ...busy.driven, ...drawn, window_wall_ms: busy.wallMs, ...besideControl(busy.log, idle.log) };
    write(desk.options, {
      metric: `s49-${name.replaceAll("_", "-")}`, unit: "ms", samples: busy.log.deltas, counts,
      clock: { start: "the first animation frame after the recorder starts", stop: "the end of the reply on the screen", where: `${desk.options.browser} headless, in-browser synthetic hub and stand-in shell; a sample is the gap between two animation frames` },
      notes: [`${chunks.length} chunks, one each ${CHUNK_MS} ms, ${chunks.join("").length} characters; the control is ${CONTROL_MS} ms of the same thread at work with no text`],
    });
    print(name, busy.log.deltas, counts);
  } finally {
    await context.close();
  }
}

export const s49ReplyStream = onDesk(async (desk) => {
  await streamOnce(desk, "reply_stream", LONG);
  await streamOnce(desk, "reply_stream_short", TYPICAL);
}, () => Promise.resolve());
