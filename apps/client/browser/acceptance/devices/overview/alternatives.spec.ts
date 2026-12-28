import { expect, test } from '../../../test-hub';
import type { Row } from '../../../synthetic/fixtures';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { DEVICE_IDS } from '../../screens';
import { checkPhoneIcon, phones, prepare } from './phone';

const actions = ['RDP', 'VNC', 'test', 'set up', 'no protocol'] as const;
type Action = typeof actions[number];
const labels: Record<Action, string> = {
  RDP: 'RDP to nas', VNC: 'VNC to nas', test: 'Test the SSH connection', 'set up': 'Set up SSH', 'no protocol': '',
};

function alternate(row: Row, action: Action): Row {
  return {
    ...row,
    kind: action === 'no protocol' ? 'hub' : row.kind,
    ssh: { ...(row.ssh as Row), enabled: action === 'test', hostKey: null },
    rdp: { ...(row.rdp as Row), enabled: action === 'RDP' },
    vnc: { ...(row.vnc as Row), enabled: action === 'VNC' },
  };
}

for (const action of actions) {
  test.describe('DEV-022: ' + action, () => {
    test.use({
      reducedMotion: 'reduce', hasTouch: true,
      hub: async ({ context }, use) => {
        const hub = await installSyntheticHub(context, {
          fixtures: loaded => ({
            ...loaded, devices: loaded.devices.map(row => row.id === DEVICE_IDS.nas ? alternate(row, action) : row),
          }),
        });
        await hub.signIn();
        await use(hub);
      },
    });

    if (action === 'RDP' || action === 'VNC') {
      test('retain the desktop protocol icon when switching to phone layout', async ({ page, hub, watch }) => {
        await checkPhoneIcon(page, DEVICE_IDS.nas, labels[action]);
        expect(hub.recording.where({ operation: 'StartSession' })).toHaveLength(0);
        expect(watch.pageErrors).toEqual([]);
      });
    }

    for (const width of phones) {
      test('phone primary action at ' + String(width) + 'px', async ({ page, hub, watch }) => {
        await prepare(page, width);
        await page.goto('/devices/' + DEVICE_IDS.nas);
        const head = page.locator('.phone-device-head');
        await expect(head.getByRole('heading', { name: 'nas' })).toBeVisible();
        await page.evaluate(async enlarged => {
          if (enlarged) document.documentElement.style.fontSize = '200%';
          await document.fonts.ready;
        }, width === 320);
        const main = head.locator('.main');
        if (action === 'no protocol') await expect(head.locator('.split')).toHaveCount(0);
        else await expect(main).toHaveAccessibleName(labels[action]);
        // Let the resized viewport and the final font metrics reach the compositor before capture.
        await page.evaluate(async () => {
          await new Promise(requestAnimationFrame);
          await new Promise(requestAnimationFrame);
        });
        await page.screenshot({ path: test.info().outputPath('action.png'), scale: 'css', animations: 'disabled' });
        if (action !== 'no protocol') {
          await expect(main).toBeInViewport({ ratio: 0.99 });
          await expect(head.locator('.chevron')).toBeInViewport({ ratio: 0.99 });
          if (action === 'RDP' || action === 'VNC') {
            await expect(main).toHaveText('');
            await expect(main.locator('svg')).toHaveCount(1);
            await main.tap();
            await expect.poll(() => hub.recording.where({ operation: 'StartSession' }).length).toBe(1);
          } else {
            await expect(main).toHaveText(action === 'test' ? 'Test SSH' : 'Set up SSH');
            await main.tap();
            await expect(page).toHaveURL(/tab=settings/);
          }
        }
        if (action !== 'RDP' && action !== 'VNC') expect(hub.recording.where({ operation: 'StartSession' })).toHaveLength(0);
        expect(watch.pageErrors).toEqual([]);
      });
    }
  });
}
