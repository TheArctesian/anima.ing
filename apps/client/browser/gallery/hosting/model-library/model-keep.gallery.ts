import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test } from '@playwright/test';
import { COPIES } from '../../../../src/lib/model-copies/fixtures/copies';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { HEIGHT, MODES, storedSettings, type Mode } from '../../shots';
import { onOperations } from '../../steps';
import { installDesktopShell } from '../../threads/desktop-shell';
import { EVERY_STATE } from '../../threads/scenario';

const FOLDER = fileURLToPath(new URL('../../../../gallery-shots/code-shell/', import.meta.url));
const JOB = '01c001c0-0000-7000-8000-000000000100';
const COPY = 'c-pop-gemma';
const DEVICE = COPIES.find((copy) => copy.id === COPY)?.place.id;

const modes: readonly Mode[] = [
  ...MODES.filter((mode) => !mode.dyslexic && mode.width === 1280),
  { width: 430, theme: 'light', dyslexic: false, folder: 'light-430' },
];

for (const mode of modes) {
  test.describe(`model-keep-${mode.folder}`, () => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'The Hosting pictures are made only when asked.');
    test.use({ viewport: { width: mode.width, height: HEIGHT }, colorScheme: mode.theme });
    test.beforeAll(() => mkdirSync(`${FOLDER}${mode.folder}`, { recursive: true }));

    test('hosting-model-keep.png', async ({ page }) => {
      await page.context().addInitScript((settings) => {
        for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
      }, storedSettings(mode));
      await installDesktopShell(page.context(), EVERY_STATE);
      const hub = await installSyntheticHub(page.context());
      await onOperations(page, ['HostingModelCopies'], (route) => route.fulfill({ json: { data: { modelCopies: COPIES } } }));
      await onOperations(page, ['HostingFoundModels'], (route) => route.fulfill({ json: { data: { foundModels: [] } } }));
      const requests: unknown[] = [];
      await onOperations(page, ['HostingKeepModelCopy'], (route) => {
        const { variables } = route.request().postDataJSON() as { variables: unknown };
        requests.push(variables);
        return route.fulfill({ json: { data: { keepModelCopy: JOB } } });
      });
      const reads: string[] = [];
      await onOperations(page, ['HostingModelKeepJob'], (route) => {
        const { query, variables } = route.request().postDataJSON() as { query: string; variables: { id: string } };
        reads.push(variables.id);
        expect(query).not.toMatch(/\blog\b/);
        const done = reads.length > 1;
        return route.fulfill({ json: { data: { job: { job: {
          id: JOB, kind: 'model', type: 'model_keep', deviceId: done ? DEVICE : null,
          state: done ? 'FAILED' : 'QUEUED', reason: done ? 'limit_disk' : null,
          endedAt: done ? '2026-12-11T18:30:00Z' : null,
        } } } } });
      });
      await hub.signIn();
      await page.goto(`${HUB_ORIGIN}/hosting/models`);
      const detail = page.getByRole('button', { name: 'Details for gemma3:4b-q8_0 on pop-os' });
      await expect(detail).toBeVisible();
      await detail.press('Enter');
      const policy = page.getByRole('region', { name: 'Memory policy' });
      await expect(policy.getByText('Unknown', { exact: true })).toBeVisible();
      await expect(policy.getByText('900 s idle', { exact: false })).toBeVisible();
      await policy.getByRole('spinbutton', { name: 'Idle timeout (seconds)' }).fill('60');
      await policy.getByRole('button', { name: 'Request pin' }).press('Enter');
      await expect(policy.getByRole('status')).toHaveText('queued');
      await expect(policy.getByText('Pin · 60 s idle')).toBeVisible();
      expect(requests).toEqual([{ id: COPY, keep: { pinned: true, idleSeconds: 60 } }]);
      expect(reads).toEqual([JOB]);
      await policy.evaluate((node) => node.scrollIntoView({ block: 'center' }));
      await page.evaluate(() => document.fonts.ready);
      await page.screenshot({ path: `${FOLDER}${mode.folder}/hosting-model-keep.png`, animations: 'disabled' });

      await policy.getByRole('button', { name: 'Read job status' }).press('Enter');
      await expect(policy.getByRole('status')).toHaveText('failed · limit_disk');
      await expect(policy.getByText('The Hub accepted this report before the job ended.')).toBeVisible();
      await expect(policy.getByText('Unknown', { exact: true })).toBeVisible();
      expect(requests).toEqual([{ id: COPY, keep: { pinned: true, idleSeconds: 60 } }]);
      expect(reads).toEqual([JOB, JOB]);
      expect(await policy.evaluate((node) => node.scrollWidth - node.clientWidth)).toBe(0);
      await policy.evaluate((node) => node.scrollIntoView({ block: 'center' }));
      await page.screenshot({ path: `${FOLDER}${mode.folder}/hosting-model-keep-refused.png`, animations: 'disabled' });
    });
  });
}
