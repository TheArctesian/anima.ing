// @vitest-environment jsdom
import { mount, unmount, tick } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import ProviderTools from './ProviderTools.svelte';

const tools = vi.hoisted(() => vi.fn());
vi.mock('$lib/desktop/daemon/shell', () => ({ providerTools: tools }));
const digest = 'e'.repeat(64);
const row = { name: 'codex', source: 'https://registry.npmjs.org/example', version: '1.2.3', sha256: digest, available: false, approved: false };
let app: ReturnType<typeof mount>;
function press(label: string): void {
  const button = [...document.querySelectorAll('button')].find((each) => each.textContent.trim() === label);
  if (!button) throw new Error(`no button ${label}`);
  button.click();
}
async function review(owns: () => Promise<boolean>): Promise<void> {
  app = mount(ProviderTools, { target: document.body, props: { owns } });
  await tick();
  press('Review');
  await vi.waitFor(() => expect(document.body.textContent).toContain(digest));
}
afterEach(async () => {
  await unmount(app);
  tools.mockReset();
});
it('shows the exact package and checks local ownership again before approval', async () => {
  const owns = vi.fn().mockResolvedValueOnce(true).mockResolvedValue(false);
  tools.mockResolvedValue([row]);
  await review(owns);
  expect(tools).toHaveBeenCalledWith('review');
  press('Install and repair');
  await vi.waitFor(() => expect(document.body.textContent).toContain('computer has changed'));
  expect(tools).not.toHaveBeenCalledWith(digest);
});
it('selects by digest and refreshes availability after installation', async () => {
  tools.mockResolvedValueOnce([row]).mockResolvedValueOnce(null)
    .mockResolvedValue([{ ...row, available: true, approved: true }]);
  await review(() => Promise.resolve(true));
  press('Install and repair');
  await vi.waitFor(() => expect(document.body.textContent).toContain('Automatic repair on'));
  expect(tools).toHaveBeenCalledWith(digest);
  press('Turn off repair');
  await vi.waitFor(() => expect(tools).toHaveBeenCalledWith('disable-' + digest));
});
