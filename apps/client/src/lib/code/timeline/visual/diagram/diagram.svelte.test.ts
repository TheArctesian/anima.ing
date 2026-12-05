// @vitest-environment jsdom
import { afterEach, expect, it } from 'vitest';
import { mount, tick, unmount } from 'svelte';
import ReplyDiagram from './ReplyDiagram.svelte';
import { diagram } from './diagram';

const source = 'flowchart LR\nApp[Desktop app] --> Router[Model address]\nRouter --> Runtime[Local runtime]';
let view: ReturnType<typeof mount> | undefined;

afterEach(async () => {
  if (view !== undefined) await unmount(view);
  view = undefined;
  document.body.replaceChildren();
});

it('renders a dependency flowchart as an accessible graph with keyboard-reachable zoom controls', async () => {
  const layout = diagram(source, true);
  if (layout === null) throw new Error('The test diagram could not be read.');
  view = mount(ReplyDiagram, { target: document.body, props: { layout, source } });
  await tick();

  const width = Number(document.querySelector('svg')?.getAttribute('width'));
  expect(document.querySelector('svg desc')?.textContent).toContain('Model address leads to Local runtime');
  expect(document.querySelector('[aria-label="Scrollable dependency diagram"]')?.getAttribute('tabindex')).toBe('0');
  document.querySelector<HTMLButtonElement>('[aria-label="Zoom in"]')?.click();
  await tick();
  expect(Number(document.querySelector('svg')?.getAttribute('width'))).toBeGreaterThan(width);
  document.querySelector<HTMLButtonElement>('[aria-label="Reset zoom"]')?.click();
  await tick();
  expect(Number(document.querySelector('svg')?.getAttribute('width'))).toBe(width);
});

it('keeps incomplete, cyclic and directive-bearing diagrams as ordinary text', async () => {
  const unsafe = `${source}\nclick App "https://untrusted.invalid"`;
  expect(diagram(source, false)).toBeNull();
  expect(diagram(`${source}\nRuntime --> App`, true)).toBeNull();
  expect(diagram(unsafe, true)).toBeNull();
  view = mount(ReplyDiagram, { target: document.body, props: { layout: null, source: unsafe } });
  await tick();
  expect(document.querySelector('pre')?.textContent).toBe(unsafe);
  expect(document.querySelector('a, svg')).toBeNull();
});
