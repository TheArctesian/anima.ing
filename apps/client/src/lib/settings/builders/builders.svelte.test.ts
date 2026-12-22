// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import BuilderSettings from './BuilderSettings.svelte';

const request = vi.hoisted(() => vi.fn());
vi.mock('$lib/hub/context', () => ({ useHub: () => ({ request }) }));
let app: ReturnType<typeof mount> | undefined;

afterEach(async () => {
  if (app) await unmount(app);
  request.mockReset();
  document.body.replaceChildren();
});

function button(selector: string): HTMLButtonElement {
  const el = document.querySelector<HTMLButtonElement>(selector);
  if (!el) throw new Error(selector);
  return el;
}

async function click(selector: string) {
  button(selector).click();
  await new Promise((resolve) => setTimeout(resolve, 0));
  flushSync();
}

function show() {
  app = mount(BuilderSettings, { target: document.body });
  flushSync();
}

it('only reads on demand and can opt in then exclude a Mac', async () => {
  const data = (enabled: boolean, excluded: string[]) => ({ ok: true, value: {
    macTestBuilders: { enabled, excluded },
    capabilities: [{ os: 'macos', architecture: 'aarch64', device: { id: 'one', name: 'Desk', status: 'UP' } }],
  } });
  const saved = { ok: true, value: { setMacTestBuilders: true } };
  request.mockResolvedValueOnce(data(false, [])).mockResolvedValueOnce(saved).mockResolvedValueOnce(data(true, []))
    .mockResolvedValueOnce(saved).mockResolvedValueOnce(data(true, ['one']));
  show();
  expect(request).not.toHaveBeenCalled();
  await click('button');
  await click('[aria-label="Mac test builders"]');
  expect(request.mock.calls[1]?.[1]).toEqual({ enabled: true, deviceId: null });
  await click('[aria-label="Include Desk in tests"]');
  expect(request.mock.calls[3]?.[1]).toEqual({ enabled: false, deviceId: 'one' });
  expect(document.body.textContent).toContain('Excluded from tests');
});

it('keeps older hubs usable without inventing consent', async () => {
  request.mockResolvedValue({ ok: false });
  show();
  await click('button');
  expect(document.querySelector('[role="switch"]')).toBeNull();
  expect(document.body.textContent).toContain('unavailable');
});
