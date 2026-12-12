import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test } from '@playwright/test';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { HEIGHT, MODES, storedSettings } from '../../shots';
import { onOperations } from '../../steps';
import { installDesktopShell } from '../../threads/desktop-shell';
import { EVERY_STATE } from '../../threads/scenario';

const FOLDER = fileURLToPath(new URL('../../../../gallery-shots/hosting-log/', import.meta.url));
const FOLLOW_ID = '36d7a8ef-1664-4f46-bd24-53ef37e5ba9a';

for (const mode of MODES.filter((choice) => !choice.dyslexic)) {
  test.describe(`h80-log-${mode.folder}`, () => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Hosting gallery is opt-in.');
    test.use({ viewport: { width: mode.width, height: HEIGHT }, colorScheme: mode.theme });
    test.beforeAll(() => mkdirSync(`${FOLDER}${mode.folder}`, { recursive: true }));

    test('operator snapshot', async ({ page }) => {
      await page.context().addInitScript((stored) => {
        for (const [key, value] of Object.entries(stored)) localStorage.setItem(key, value);
      }, storedSettings(mode));
      await installDesktopShell(page.context(), EVERY_STATE);
      const hub = await installSyntheticHub(page.context(), {});
      await hub.signIn();
      await page.goto(`${HUB_ORIGIN}/hosting`);
      const openLog = page.getByRole('button', { name: 'Log of ollama' });
      await expect(openLog).toBeVisible();
      await openLog.click();
      const snapshot = page.getByRole('region', { name: 'Log of ollama' });
      await expect(snapshot.getByText('Snapshot · up to 200 lines · received')).toBeVisible();
      const lines = snapshot.getByRole('listitem');
      await expect(lines).toHaveCount(12);
      await snapshot.getByRole('radio', { name: 'Warning' }).click();
      await expect(lines).toHaveCount(3);
      expect(hub.recording.where({ operation: 'ContainerLog' })).toHaveLength(1);
      await snapshot.getByRole('button', { name: 'Refresh' }).click();
      await expect(lines).toHaveCount(3);
      await expect.poll(() => hub.recording.where({ operation: 'ContainerLog' }).length).toBe(2);
      await snapshot.getByRole('radio', { name: 'All' }).click();
      await expect(lines).toHaveCount(12);
      await page.evaluate(() => document.fonts.ready);
      await snapshot.scrollIntoViewIfNeeded();
      await page.mouse.move(4, 4);
      await page.screenshot({ path: `${FOLDER}${mode.folder}/operator-snapshot.png` });
    });

    test('disposable live operator follow', async ({ page }) => {
      test.skip(process.env['VITE_ANIMA_DISPOSABLE_FOLLOW'] !== '1', 'The disposable follow build is opt-in.');
      await page.context().addInitScript((stored) => {
        for (const [key, value] of Object.entries(stored)) localStorage.setItem(key, value);
      }, storedSettings(mode));
      await installDesktopShell(page.context(), EVERY_STATE);
      const hub = await installSyntheticHub(page.context());
      let scope = { deviceId: '', containerId: '' };
      const receipt = (state: string) => ({
        ...scope, followId: FOLLOW_ID, state, reason: state === 'ENDED' ? 'STOPPED' : null,
        expiresAt: '2026-12-12T07:00:00Z',
      });
      await onOperations(page, ['StartContainerFollow'], (route) => {
        const { variables } = route.request().postDataJSON() as {
          variables: { deviceId: string; containerId: string; tail: number; requestId: string };
        };
        scope = { deviceId: variables.deviceId, containerId: variables.containerId };
        expect(scope.containerId).toMatch(/^[a-f0-9]{64}$/u);
        expect(variables.tail).toBe(200);
        expect(variables.requestId).toMatch(/^[a-f0-9-]{36}$/u);
        return route.fulfill({ json: { data: { startContainerFollow: receipt('PENDING') } } });
      });
      await onOperations(page, ['ContainerFollowPage'], (route) => route.fulfill({ json: { data: {
        pageContainerFollow: {
          receipt: receipt('FOLLOWING'),
          entries: [
            { sequence: '1', text: 'GET /api/tags 200', cut: false },
            { sequence: '2', text: 'Local model ready', cut: false },
            { sequence: '3', text: 'GET /api/version 200', cut: false },
          ],
          gap: { reason: 'RETENTION', earliestSequence: '1' },
          nextCursor: 'synthetic-page-cursor',
        },
      } } }));
      let stopped = 0;
      await onOperations(page, ['StopContainerFollow'], (route) => {
        stopped += 1;
        const { variables } = route.request().postDataJSON() as { variables: { followId: string } };
        expect(variables.followId).toBe(FOLLOW_ID);
        return route.fulfill({ json: { data: { stopContainerFollow: receipt('ENDED') } } });
      });
      await hub.signIn();
      await page.goto(`${HUB_ORIGIN}/hosting`);
      await expect(page.getByRole('navigation', { name: 'Hosting sections' })).toBeVisible();
      await page.getByRole('button', { name: 'Log of ollama' }).click();
      const follow = page.getByRole('region', { name: 'Live container follow' });
      await follow.getByRole('button', { name: 'Follow live' }).click();
      await expect(follow.getByText('Some earlier lines have expired.')).toBeVisible();
      await expect(follow.getByRole('listitem')).toHaveCount(3);
      await expect(follow.getByRole('button', { name: 'Download' })).toHaveCount(0);
      await page.evaluate(() => document.fonts.ready);
      const pane = page.getByRole('region', { name: 'Log of ollama' });
      await pane.evaluate((node) => node.scrollIntoView({ block: 'center', inline: 'nearest' }));
      const stop = follow.getByRole('button', { name: 'Stop follow' });
      await expect(stop).toBeInViewport();
      await expect(follow.getByText('GET /api/version 200')).toBeInViewport();
      expect(await pane.evaluate((node) => node.scrollWidth <= node.clientWidth)).toBe(true);
      expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
      if (mode.width === 390) {
        await expect.poll(() => pane.evaluate((node) => {
          const { top, bottom } = node.getBoundingClientRect();
          return top >= 0 && bottom <= window.innerHeight - 60;
        })).toBe(true);
      }
      await page.screenshot({ path: `${FOLDER}${mode.folder}/operator-follow.png` });
      await stop.click();
      await expect.poll(() => stopped).toBe(1);
      await expect(follow.getByRole('listitem')).toHaveCount(0);
    });
  });
}
