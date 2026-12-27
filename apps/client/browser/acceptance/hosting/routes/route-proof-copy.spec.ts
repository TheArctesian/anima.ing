import inventory from '../../../../../../crates/anima-cli/tests/it/containers/routes.json' with { type: 'json' };
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce' });

const token = 'anima-route=synthetic-proof.demo';
const proof = '_anima.vault.example.com';

for (const [width, mode] of [[320, 'hosted'], [390, 'sole'], [1280, 'missing'], [1280, 'hosted']] as const) {
  test.describe('Route proof at ' + String(width) + 'px ' + mode, () => {
    const sole = mode === 'sole';
    test.use({ viewport: { width, height: 844 }, hasTouch: width < 768 });

    test('H108 copy the supplied fields and explain values withheld by the Hub', async ({ page }) => {
      await page.addInitScript(theme => {
        localStorage.setItem('anima.theme', theme);
        const copied: string[] = [];
        let denied = true;
        Object.defineProperty(navigator, 'clipboard', { value: {
          writeText: (text: string) => {
            if (denied) {
              denied = false;
              return Promise.reject(new Error('Simulated clipboard refusal'));
            }
            copied.push(text);
            return Promise.resolve();
          },
        } });
        Reflect.set(window, 'testCopies', copied);
      }, width === 320 || mode === 'missing' ? 'dark' : 'light');
      const item = { ...inventory.routes[0], name: 'vault.example.com', deviceId: 'device-atlas',
        access: 'PRIVATE', failedReads: 0, proof: 'WAITING', waitsFor: 'PROOF', certificateNotAfter: null,
        proofRecordName: sole ? null : proof, proofRecordValue: mode === 'hosted' ? token : null };
      await onOperations(page, ['ApplicationRoutes'], request => request.fulfill({ json: { data: {
        applicationRoutes: [item], devices: { edges: [{ node: { id: item.deviceId, name: 'atlas' } }] },
      } } }));
      await page.goto('/hosting/routes');
      await page.getByRole('button', { name: /vault\.example\.com/ }).first().click();
      const panel = page.getByRole('region', { name: sole ? 'DNS record' : 'DNS records', exact: true });
      await expect(panel).toContainText(sole ? 'No TXT token is needed' : 'the address of the front door');
      if (mode === 'missing') await expect(panel).toContainText('did not provide the ownership token');
      const labels = sole ? ['A name'] : mode === 'hosted' ? ['TXT name', 'Value', 'CNAME name'] : ['TXT name', 'CNAME name'];
      await expect(panel.getByRole('button')).toHaveCount(labels.length);
      for (const label of labels) {
        const group = panel.getByRole('group', { name: label, exact: true });
        const copy = group.getByRole('button', { name: 'Copy', exact: true });
        if (label === labels[0]) {
          await copy.press('Enter');
          await expect(group.getByRole('status')).toContainText('Could not copy.');
        }
        if (width < 768) await copy.tap();
        else await copy.press('Enter');
        await expect(group.getByRole('status')).toHaveText('Copied.');
      }
      const copied: unknown = await page.evaluate(() => Reflect.get(window, 'testCopies') as unknown);
      expect(copied).toEqual(sole ? [item.name] : mode === 'hosted' ? [proof, token, item.name] : [proof, item.name]);
      await panel.evaluate(el => el.scrollIntoView({ block: 'center' }));
      await page.screenshot({ path: test.info().outputPath('dns.png'), scale: 'css', animations: 'disabled' });
      expect(await panel.evaluate(el => el.scrollWidth <= el.clientWidth && el.getBoundingClientRect().right <= innerWidth)).toBe(true);
    });
  });
}
