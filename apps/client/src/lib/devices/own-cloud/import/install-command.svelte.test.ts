// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import InstallCommand from './InstallCommand.svelte';

const INSTALL = { line: `(cd / && ${'x'.repeat(200)})`, code: 'anima-install.1.secret', expiresAt: '2026-12-23T09:15:00Z' };

let app: ReturnType<typeof mount> | undefined;

afterEach(async () => {
  if (app) await unmount(app);
  app = undefined;
  document.body.innerHTML = '';
  vi.unstubAllGlobals();
});

it('LOG-007: an install code that a refused copy uncovered can be covered again', async () => {
  vi.stubGlobal('navigator', { clipboard: { writeText: () => Promise.reject(new Error('refused')) } });
  app = mount(InstallCommand, { target: document.body, props: { install: INSTALL, server: 'web-1', ondone: vi.fn() } });
  const press = async (label: string) => {
    const buttons = [...document.querySelectorAll<HTMLButtonElement>('button')];
    buttons.findLast((button) => button.textContent.trim() === label)?.click();
    await Promise.resolve();
    await Promise.resolve();
    flushSync();
  };
  expect(document.body.textContent).not.toContain(INSTALL.code);
  await press('Copy');
  expect(document.body.textContent).toContain(INSTALL.code);
  await press('Hide code');
  expect(document.body.textContent).not.toContain(INSTALL.code);
});
