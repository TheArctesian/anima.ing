import type { Page } from '@playwright/test';
import { expect, test } from '../test-hub';
import { HUB_ORIGIN } from '../synthetic/access';

// HOST-001, HOST-013, HOST-015, HOST-017 to HOST-021.

/** The list starts with one row for each application (HSE-002); a project opens to its containers. */
async function openProject(page: Page): Promise<void> {
  const project = page.getByRole('button', { name: 'tracks', exact: true });
  await project.click();
  await expect(project).toHaveAttribute('aria-expanded', 'true');
}

async function waitForTab(page: Page) {
  const tab = page.getByRole('tab', { name: 'Containers', selected: true });
  await expect.poll(() => tab.evaluate(node => {
    const indicator = node.closest('[role="tablist"]')?.querySelector('.indicator')?.getBoundingClientRect();
    const target = node.getBoundingClientRect();
    return indicator && Math.abs(indicator.left - target.left) < 1 && Math.abs(indicator.right - target.right) < 1;
  })).toBe(true);
}

async function showGroup(page: Page) {
  const project = page.getByRole('button', { name: 'tracks', exact: true });
  const recorder = page.getByRole('row', { name: /recorder/ });
  await recorder.evaluate(node => node.scrollIntoView({ block: 'end' }));
  await expect(recorder).toBeInViewport({ ratio: 1 });
  expect(await recorder.evaluate(node => {
    const { left, right, bottom } = node.getBoundingClientRect();
    return bottom < innerHeight && node.contains(document.elementFromPoint((left + right) / 2, bottom - 2));
  })).toBe(true);
  await expect(project).toBeInViewport({ ratio: 1 });
  // The sticky device tabs can cover the top of a row that intersects the viewport.
  expect(await project.evaluate(node => {
    const { left, right, top } = node.getBoundingClientRect();
    return node.contains(document.elementFromPoint((left + right) / 2, top + 2));
  })).toBe(true);
}

test.describe('signed in', () => {
  test.use({ signedIn: true });

  test('HOST-013: the tab lists the containers by Compose project and shows the log of the selected one', async ({ page, hub, watch }) => {
    await page.goto(`${HUB_ORIGIN}/devices`);
    await page.getByText('nas', { exact: true }).first().click();
    await page.getByRole('tab', { name: 'Containers' }).click();

    const project = page.getByRole('row', { name: /^tracks .*Compose project/ });
    await expect(project).toContainText('3 containers');
    await expect(project).toContainText(/Partly running\s*2 of 3 running/);
    await expect(page.getByRole('row', { name: /^recorder / })).toContainText('Running');
    const inventory = page.getByRole('region', { name: 'Containers', exact: true });
    await expect(project.getByRole('button', { name: 'tracks', exact: true })).toHaveAttribute('aria-expanded', 'false');
    await expect(inventory.getByRole('link', { name: 'tracks-worker-1' })).toHaveCount(0);
    await expect(inventory.getByRole('link', { name: 'recorder', exact: true })).toHaveAttribute('href', /\/hosting\/machines\/[^/]+\/containers\/[^/]+$/);
    await waitForTab(page);
    await page.screenshot({ path: test.info().outputPath('collapsed.png'), scale: 'css', animations: 'disabled' });
    await openProject(page);
    const worker = page.getByRole('row', { name: /^tracks-worker-1 Container of tracks/ });
    await expect(worker.getByRole('cell', { name: 'Exited' })).toHaveAttribute('title', 'Exited (1) 2 hours ago');
    expect(hub.recording.where({ operation: 'ContainerLog' })).toHaveLength(0);
    await showGroup(page);
    await expect(worker).toBeInViewport({ ratio: 1 });
    await page.screenshot({ path: test.info().outputPath('expanded.png'), scale: 'css', animations: 'disabled' });

    await page.getByRole('button', { name: 'Log of tracks-app-1' }).click();
    await expect(page.getByRole('heading', { name: 'Log of tracks-app-1' })).toBeVisible();
    await expect(page.getByRole('list', { name: 'Log lines, oldest first' }).getByRole('listitem')).toHaveCount(12);
    expect(hub.recording.where({ operation: 'ContainerLog' })).toHaveLength(1);
    const log = page.getByRole('region', { name: 'Log of tracks-app-1' });
    await log.evaluate(node => node.scrollIntoView({ block: 'start' }));
    await expect(log.getByRole('heading')).toBeInViewport({ ratio: 1 });
    await page.screenshot({ path: test.info().outputPath('log.png'), scale: 'css', animations: 'disabled' });

    const shot = process.env.ANIMA_CONTAINERS_SHOT;
    if (shot !== undefined) await page.screenshot({ path: shot, fullPage: true });
    expect(watch.pageErrors).toEqual([]);
    expect(watch.consoleErrors).toEqual([]);
    expect(watch.cspViolations).toEqual([]);
  });

  test('HOST-001: a device with no docker command shows the reason of the hub', async ({ page, hub, watch }) => {
    await page.goto(`${HUB_ORIGIN}/devices`);
    await page.getByText('mac-mini', { exact: true }).first().click();
    await page.getByRole('tab', { name: 'Containers' }).click();
    const inventory = page.getByRole('region', { name: 'Containers', exact: true });
    const machine = inventory.getByRole('rowheader', { name: /mac-mini/ });
    await expect(machine).toContainText('finds no docker command');
    const reads = () => hub.recording.where({ operation: 'Containers' }).length;
    const initial = reads();
    await inventory.getByRole('button', { name: 'Refresh', exact: true }).click();
    await expect.poll(reads).toBe(initial + 1);
    await expect(machine).toContainText('finds no docker command');
    await expect(machine).toBeInViewport({ ratio: 1 });
    await waitForTab(page);
    await page.screenshot({ path: test.info().outputPath('unavailable.png'), scale: 'css', animations: 'disabled' });
    expect(watch.pageErrors).toEqual([]);
  });
});

async function inspectDetails(page: Page) {
  await page.getByRole('button', { name: 'Details of tracks-app-1' }).click();
  const details = page.getByRole('region', { name: 'Details of tracks-app-1' });
  await expect(details.getByRole('region', { name: 'Environment' })).toContainText('SECRET_KEY_BASE');
  await expect(details.getByRole('region', { name: 'Environment' })).toContainText('Anima never reads the value of an environment variable');
  await expect(details.getByRole('region', { name: 'Mounts' })).toContainText('volume tracks-data → /data (read-write)');
  await expect(page.getByRole('heading', { name: 'Log of tracks-app-1' })).toHaveCount(0);
  const mounts = details.getByRole('region', { name: 'Mounts' });
  await mounts.evaluate(node => node.scrollIntoView({ block: 'center' }));
  await expect(mounts).toBeInViewport({ ratio: 1 });
  await expect(details.getByRole('region', { name: 'Environment' })).toBeInViewport({ ratio: 1 });
}

async function checkImageLookup(page: Page) {
  await page.getByRole('button', { name: 'Look for newer images' }).click();
  await expect(page.getByRole('row', { name: /^tracks-app-1/ })).toContainText('Newer image');
  await expect(page.getByRole('row', { name: /^tracks-db-1/ })).toContainText('Up to date');
  // The row of the project says it too, so a closed project does not hide the newer image.
  await expect(page.getByRole('row', { name: /^tracks .*Compose project/ })).toContainText('Newer image');
  const containers = page.getByRole('row').filter({ has: page.getByRole('button', { name: /^Log of / }) });
  await expect(containers).toHaveCount(4);
  await expect(containers.filter({ hasText: 'Newer image' })).toHaveCount(1);
  await showGroup(page);
  await expect(containers.filter({ hasText: 'Newer image' })).toBeInViewport({ ratio: 1 });
}

test.describe('signed in, more to read of Docker', () => {
  test.use({ signedIn: true });

  test('HOST-015 HOST-017 HOST-021: the log tools, the details of a container and the mark of a newer image', async ({ page, hub, watch }) => {
    await page.goto(`${HUB_ORIGIN}/devices`);
    await page.getByText('nas', { exact: true }).first().click();
    await page.getByRole('tab', { name: 'Containers' }).click();

    await openProject(page);
    await page.getByRole('button', { name: 'Log of tracks-app-1' }).click();
    const lines = page.getByRole('list', { name: 'Log lines, oldest first' }).getByRole('listitem');
    await expect(lines).toHaveCount(12);
    await page.getByRole('radio', { name: 'Warning' }).click();
    await expect(lines).toHaveCount(3);
    await page.getByRole('searchbox', { name: 'Search the log' }).fill('request 8 ');
    await expect(lines).toHaveCount(1);
    await expect(page.getByText('1 of 12 lines')).toBeVisible();
    const download = page.waitForEvent('download');
    await page.getByRole('button', { name: 'Download' }).click();
    expect((await download).suggestedFilename()).toBe('tracks-app-1.log');

    expect(hub.recording.where({ operation: 'ContainerDetail' })).toHaveLength(0);
    await inspectDetails(page);
    await page.screenshot({ path: test.info().outputPath('details.png'), scale: 'css', animations: 'disabled' });

    expect(hub.recording.where({ operation: 'ContainerImageUpdates' })).toHaveLength(0);
    await checkImageLookup(page);
    expect(hub.recording.where({ operation: 'ContainerImageUpdates' })).toHaveLength(1);
    await page.screenshot({ path: test.info().outputPath('image-lookup.png'), scale: 'css', animations: 'disabled' });

    const shot = process.env.ANIMA_CONTAINERS_DETAIL_SHOT;
    if (shot !== undefined) await page.screenshot({ path: shot, fullPage: true });
    expect(watch.pageErrors).toEqual([]);
    expect(watch.consoleErrors).toEqual([]);
    expect(watch.cspViolations).toEqual([]);
  });

  test('HOST-020, HSE-008: the images and the networks of a device, each read when it is first opened, and its volumes in Hosting', async ({ page, hub, watch }) => {
    await page.goto(`${HUB_ORIGIN}/devices`);
    await page.getByText('nas', { exact: true }).first().click();
    await page.getByRole('tab', { name: 'Containers' }).click();
    await expect(page.getByRole('row', { name: /recorder/ })).toBeVisible();
    expect(hub.recording.where({ operation: 'ContainerStorage' })).toHaveLength(0);

    await page.getByRole('radio', { name: 'Images' }).click();
    await expect(page.getByRole('row', { name: /example\/tracks:0\.36/ })).toContainText('tracks-app-1, tracks-worker-1');
    await expect(page.getByText('3 images. 921.6MB in use, 13.6MB (1%) can be freed by a clean-up')).toBeVisible();
    expect(hub.recording.where({ operation: 'ContainerStorage' })).toHaveLength(1);
    await page.getByRole('radio', { name: 'Networks' }).click();
    await expect(page.getByRole('row', { name: /tracks_default/ })).toContainText('tracks-app-1, tracks-db-1, tracks-worker-1');

    const shot = process.env.ANIMA_CONTAINERS_NETWORKS_SHOT;
    if (shot !== undefined) await page.screenshot({ path: shot, fullPage: true });
    await page.getByRole('link', { name: 'Volumes in Hosting' }).click();
    await expect(page).toHaveURL(`${HUB_ORIGIN}/hosting/storage`);
    await expect(page.getByRole('row', { name: /^old-data Volume/ })).toContainText('Not used');
    expect(watch.pageErrors).toEqual([]);
    expect(watch.consoleErrors).toEqual([]);
    expect(watch.cspViolations).toEqual([]);
  });
});
