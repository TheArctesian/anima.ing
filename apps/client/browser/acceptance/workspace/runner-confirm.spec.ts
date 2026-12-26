import { expect, test, type Page } from '@playwright/test';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { OLDER_HOLDER } from '../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';

const running = OLDER_HOLDER.running.slice(0, 2);

async function watchStops(page: Page): Promise<void> {
  await page.evaluate(() => {
    interface Action { call: string; thread: string }
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as {
      invoke: (command: string, args?: { action?: Action }) => Promise<unknown>;
    };
    const invoke = shell.invoke;
    const calls: string[] = [];
    Reflect.set(window, '__stops', calls);
    shell.invoke = (command, args) => {
      const action = args?.action;
      if (command !== 'agent_runner_call' || action?.call !== 'stop') return invoke(command, args);
      calls.push(action.thread);
      return new Promise((resolve) => {
        window.addEventListener('refuse-stop', () => resolve({
          outcome: 'refused', why: { refusal: 'program_does_not_answer', said: 'The program could not stop.' },
        }), { once: true });
      });
    };
  });
}

for (const width of [320, 1280]) {
  test.describe(`Chat runner confirmation at ${width}px`, () => {
    const touch = width === 320;
    test.use({ viewport: { width, height: 800 }, hasTouch: touch, colorScheme: touch ? 'dark' : 'light' });
    test('Cancellation, pending stop, refusal and a changed runner preserve confirmation scope', async ({ context, page }) => {
      await installDesktopShell(context, { ...OLDER_HOLDER, running });
      await (await installSyntheticHub(context)).signIn();
      await page.goto(`${HUB_ORIGIN}/code`);
      const start = page.getByRole('button', { name: 'Stop the 2 running threads and replace' });
      await expect(start).toBeEnabled();
      await watchStops(page);
      const calls = () => page.evaluate(() => Reflect.get(window, '__stops') as string[]);
      if (touch) await start.tap();
      else await start.press('Enter');
      const cancel = page.getByRole('button', { name: 'Cancel', exact: true });
      const warning = page.getByText('End the 2 running threads? Their programs stop.', { exact: true });
      await expect(cancel).toBeFocused();
      await expect(warning).toBeInViewport({ ratio: 0.99 });
      expect(await warning.evaluate(el => el.scrollWidth <= el.clientWidth && el.scrollHeight <= el.clientHeight)).toBe(true);
      const stop = page.getByRole('button', { name: 'Stop and replace' });
      await expect(stop).toBeInViewport({ ratio: 0.99 });
      if (touch) {
        const action = await stop.boundingBox();
        const back = await cancel.boundingBox();
        expect(action?.height).toBeGreaterThanOrEqual(44);
        expect(action?.width).toBeGreaterThanOrEqual(140);
        expect(action?.y).toBe(back?.y);
        expect(action?.y).toBeGreaterThan(await warning.evaluate(el => el.getBoundingClientRect().bottom));
      }
      await page.screenshot({ path: test.info().outputPath('confirm.png'), animations: 'disabled' });
      await cancel.press('Enter');
      await expect(start).toBeFocused();
      expect(await calls()).toEqual([]);
      await start.press('Enter');
      await stop.press('Enter');
      await expect(page.getByRole('button', { name: 'Stopping…' })).toBeDisabled();
      await expect(cancel).toBeDisabled();
      await expect.poll(calls).toHaveLength(2);
      expect((await calls()).sort()).toEqual(running.map(row => row['id']).sort());
      await page.evaluate(() => window.dispatchEvent(new Event('refuse-stop')));
      await expect(start).toBeFocused();
      await expect(page.getByText('The program could not stop.', { exact: true })).toBeInViewport();
      await page.screenshot({ path: test.info().outputPath('refused.png'), animations: 'disabled' });

      // A new thread was not part of the confirmation. Nobody should receive a second stop.
      await start.press('Enter');
      const added = OLDER_HOLDER.running[2];
      await page.evaluate(row => {
        window.dispatchEvent(new CustomEvent('gallery-runner-update', {
          detail: { thread: row['id'], seq: 1, change: 'state', state: row['state'], row },
        }));
      }, { ...added, started: new Date().toISOString() } as Record<string, unknown>);
      await stop.press('Enter');
      await expect(page.getByText('The running threads changed. Check them before trying again.')).toBeVisible();
      expect(await calls()).toHaveLength(2);
    });
  });
}
