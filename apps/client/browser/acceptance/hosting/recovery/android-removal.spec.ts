import { expect, test } from '../../../test-hub';
import { activityFixture } from '../../../gallery/hosting/applications/fixtures/activity';

test.use({ signedIn: true, hasTouch: true, userAgent: 'Mozilla/5.0 (Linux; Android 14) Mobile', reducedMotion: 'reduce' });

function simulateAndroid(narrow: boolean) {
  localStorage.setItem('anima.theme', narrow ? 'dark' : 'light');
  const changes: string[] = [];
  Reflect.set(window, 'workloadChanges', changes);
  Reflect.set(window, '__TAURI_INTERNALS__', {
    invoke: async (command: string, input: { action: string }) => {
      if (command !== 'android_workload') throw new Error('Unexpected command');
      if (input.action !== 'apps') {
        changes.push(input.action);
        if (changes.length === 1) throw new Error('Synthetic removal refusal');
      }
      return {
        state: 'stopped', name: '', completed: 0, linuxAvailable: false,
        bundled: ['valkey', 'caddy'], installed: changes.length < 2 ? ['valkey'] : [],
      };
    },
  });
}

for (const width of [320, 1280]) {
  test('M6-5: cancel and recover a failed Android app removal at ' + String(width) + 'px', async ({ page, watch }) => {
    const phone = width === 320;
    await page.setViewportSize({ width, height: 844 });
    await page.addInitScript(simulateAndroid, phone);
    await activityFixture(page);
    await page.goto('/hosting');
    const changes = () => page.evaluate(() => Reflect.get(window, 'workloadChanges') as string[]);
    const apps = page.getByRole('region', { name: 'Android applications' });
    const button = (name: string) => apps.getByRole('button', { name, exact: true });
    const activate = async (name: string) => {
      if (phone) await button(name).tap();
      else await button(name).press('Enter');
    };
    const capture = async (name: string) => {
      await page.evaluate(() => document.fonts.ready);
      await page.screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
      expect(await apps.evaluate(el => el.scrollWidth <= el.clientWidth)).toBe(true);
    };

    await activate('Remove');
    const warning = apps.getByText('Removal deletes all saved data for this app on this device.');
    await expect(warning).toBeVisible();
    await capture('review');
    await expect(button('Cancel')).toBeFocused();
    await expect(button('Cancel')).toHaveAccessibleDescription(await warning.innerText());
    await activate('Cancel');
    await expect(button('Remove')).toBeFocused();
    expect(await changes()).toEqual([]);

    await activate('Remove');
    await activate('Delete app and data');
    await expect(apps.getByRole('alert')).toContainText('Could not complete the change');
    await expect(apps.getByText('Valkey 9.0.8')).toBeVisible();
    await expect(button('Remove')).toBeFocused();
    await capture('failed');
    expect(await changes()).toEqual(['remove-valkey']);

    await activate('Remove');
    await expect(warning).toBeVisible();
    await expect(apps.getByRole('alert')).toHaveCount(0);
    await activate('Delete app and data');
    await expect(apps.getByRole('link', { name: 'Browse Android applications' })).toBeFocused();
    await expect(apps.getByRole('alert')).toHaveCount(0);
    await expect(button('Remove')).toHaveCount(0);
    await capture('empty');
    expect(await changes()).toEqual(['remove-valkey', 'remove-valkey']);
    expect(watch.pageErrors).toEqual([]);
  });
}
