import { installSyntheticHub } from '../synthetic/synthetic-hub';
import { expect, test } from '../test-hub';

for (const touch of [false, true]) {
  const viewport = touch ? { width: 915, height: 320 } : { width: 800, height: 600 };
  test.describe('DS-03: identify live sessions at ' + String(viewport.width) + 'px', () => {
    test.use({ signedIn: true, viewport, hasTouch: touch, reducedMotion: 'reduce' });

    test('distinguish two VNC starts on the same device and reach the last Stop', async ({ page, watch }, info) => {
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), touch ? 'light' : 'dark');
      await page.goto('/devices');
      if (!touch) await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
      const live = page.getByRole('button', { name: 'Live sessions, 5', exact: true });
      if (touch) await live.tap();
      else await live.press('Space');
      const panel = page.getByRole('group', { name: 'Live sessions' });
      const stops = panel.getByRole('button', { name: /^Stop session on / });
      const duplicates = panel.getByRole('button', { name: 'Stop session on mac-mini', exact: true });
      await expect(stops).toHaveCount(5);
      await expect(duplicates).toHaveCount(2);
      await expect(stops.first()).toBeFocused();
      const labels = new Set<string>();
      for (const [index, stop] of (await stops.all()).entries()) {
        if (index > 0) await page.keyboard.press('Tab');
        await expect(stop).toBeFocused();
        await expect(stop).toBeInViewport({ ratio: 1 });
        if (touch) expect((await stop.boundingBox())?.height).toBeGreaterThanOrEqual(44);
        if (await stop.getAttribute('aria-label') !== 'Stop session on mac-mini') continue;
        const time = panel.locator('time').nth(index);
        await expect(time).toBeInViewport({ ratio: 1 });
        const label = await time.innerText();
        expect(label).toMatch(/\d+:\d+/);
        expect(await time.evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
        await expect(stop).toHaveAccessibleDescription(/VNC/);
        await expect(stop).toHaveAccessibleDescription(new RegExp(label.replace(/\s+/g, ' '), 'u'));
        labels.add(label);
        await page.screenshot({ path: info.outputPath('mac-' + String(index) + '.png'), scale: 'css', animations: 'disabled' });
      }
      expect(labels.size).toBe(2);
      await page.screenshot({ path: info.outputPath('last.png'), scale: 'css', animations: 'disabled' });
      expect(await panel.evaluate(el => el.scrollWidth <= el.clientWidth && el.scrollTop > 0)).toBe(true);
      await page.keyboard.press('Escape');
      await expect(live).toBeFocused();
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

test.describe('Matching session starts', () => {
  test.use({
    viewport: { width: 800, height: 600 }, locale: 'en-GB', timezoneId: 'UTC', reducedMotion: 'reduce',
    hub: async ({ context }, use) => {
      const hub = await installSyntheticHub(context, {
        fixtures: loaded => {
          const live = loaded.sessions.filter(row => row.endedAt === null);
          const duplicate = live.filter(row => row.deviceName === 'mac-mini');
          return { ...loaded, sessions: [
            { ...duplicate[0], startedAt: '2026-11-06T10:01:03Z' },
            { ...duplicate[1], startedAt: '2026-11-06T10:01:27Z' },
            { ...live.find(row => row.deviceName === 'build-box'), startedAt: '2026-11-06T10:01:03Z' },
          ] };
        },
      });
      await hub.signIn();
      await use(hub);
    },
  });

  test('DS-03: only matching sessions within a minute show seconds', async ({ page, watch }, info) => {
    await page.goto('/devices');
    await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
    await page.getByRole('button', { name: 'Live sessions, 3', exact: true }).press('Space');
    const panel = page.getByRole('group', { name: 'Live sessions' });
    const stop = panel.getByRole('button', { name: 'Stop session on mac-mini' });
    await expect(stop).toHaveCount(2);
    for (const [index, time] of ['10:01:27', '10:01:03'].entries()) {
      await expect(stop.nth(index)).toHaveAccessibleDescription(new RegExp(time));
      await expect(panel.getByText(time, { exact: true })).toBeInViewport({ ratio: 1 });
    }
    await expect(panel.getByText('10:01', { exact: true })).toHaveCount(1);
    await page.screenshot({ path: info.outputPath('seconds.png'), scale: 'css', animations: 'disabled' });
    expect(watch.pageErrors).toEqual([]);
  });
});
