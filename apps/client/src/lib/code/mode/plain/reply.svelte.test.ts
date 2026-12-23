// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import Reply from './Reply.svelte';

let app: ReturnType<typeof mount>;
afterEach(async () => {
  vi.unstubAllGlobals();
  delete document.documentElement.dataset['motion'];
  await unmount(app);
});

function render(text: string): void {
  app = mount(Reply, { target: document.body, props: { text, streaming: false } });
}

it('renders OpenUI facts as inert text locally', () => {
  const fetch = vi.fn();
  vi.stubGlobal('fetch', fetch);
  render('root = Card("Machine", [["Status","<img src=x>"],["Memory","16 GB"]])');
  expect(document.querySelector('h3')?.textContent).toBe('Machine');
  expect(document.querySelector('dd')?.textContent).toBe('<img src=x>');
  expect(document.querySelector('img')).toBeNull();
  expect(fetch).not.toHaveBeenCalled();
});

it('renders a fenced comparison with labelled columns', () => {
  render('```openui\nroot = Table("Models", [["Model","Size"],["Small","2 GB"]])\n```');
  expect(document.querySelector('caption')?.textContent).toBe('Models');
  expect(document.querySelector('th')?.textContent).toBe('Model');
  expect(document.querySelector('td')?.textContent).toBe('Small');
});

it.each(['root = Card("Broken",', 'root = Table("Short", [["A","B"],["C"]])', 'root = Button("Run", Action("go"))'])('keeps unsupported input readable: %s', (text) => {
  render(text);
  expect(document.querySelector('table, dl, button')).toBeNull();
  expect(document.body.textContent).toContain('root =');
});

const FIRST = 'The first words';
const FULL = `${FIRST} and the rest of the reply.`;

/** No animation frame runs, so text that waits for the reveal stays hidden. */
function stream(text: string): { text: string; streaming: boolean } {
  vi.stubGlobal('requestAnimationFrame', () => 1);
  vi.stubGlobal('cancelAnimationFrame', () => undefined);
  const props = $state({ text, streaming: true });
  app = mount(Reply, { target: document.body, props });
  flushSync();
  return props;
}

const prose = (): Element | null => document.querySelector('.prose');

it('shows the full text when a reply finishes during its reveal, in the same element', () => {
  const props = stream(FIRST);
  const element = prose();
  props.text = FULL;
  flushSync();
  expect(prose()?.textContent).toBe(FIRST);
  props.streaming = false;
  flushSync();
  expect(prose()?.textContent).toBe(FULL);
  expect(prose()).toBe(element);
});

it('shows text as it arrives with reduced motion', () => {
  document.documentElement.dataset['motion'] = 'reduce';
  const props = stream(FIRST);
  props.text = FULL;
  flushSync();
  expect(prose()?.textContent).toBe(FULL);
});

it('draws a card only when the reply is finished', () => {
  const props = stream('root = Card("Machine", [["Memory","16 GB"]])');
  expect(document.querySelector('dl')).toBeNull();
  props.streaming = false;
  flushSync();
  expect(document.querySelector('dd')?.textContent).toBe('16 GB');
});
