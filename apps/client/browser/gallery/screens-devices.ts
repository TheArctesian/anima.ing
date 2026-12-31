import { expect, type Page } from '@playwright/test';
import { HUB_ORIGIN } from '../synthetic/access';
import type { Screen } from './shots';
import type { DevicesQuery, DevicesQueryVariables, EventsQueryVariables } from '../../src/lib/hub/generated/graphql';
import { loadFixtures, type Fixtures } from '../synthetic/fixtures';
import { connection, eventRows, newHubState } from '../synthetic/model';
import { onOperations, openDevices, openedDialog } from './steps';

function withProblems(loaded: Fixtures): Fixtures {
  const down = loaded.devices.find((device) => device.name === 'mac-mini');
  const long = loaded.devices.find((device) => device.name === 'amd-box');
  // The real hub gives the devices by status, problems first; the synthetic hub keeps the order of its fixtures.
  const devices = [...loaded.devices.filter((device) => device === down), ...loaded.devices.filter((device) => device !== down)].map((device) => {
    if (device === down) return { ...device, status: 'DOWN', uptime: 0.9896 };
    if (device === long) return { ...device, name: "Stephen's MacBook Pro 16", host: 'fd41:4e49:4d41:1e00:8c2f:11ff:fe6a:90b3' };
    return device;
  });
  const checks = loaded.checks.map((check) => (check.deviceId === down?.id ? { ...check, status: 'DOWN', message: 'no route to host' } : check));
  return { ...loaded, devices, checks };
}

const toolbar = (page: Page) => page.getByRole('search', { name: 'Filter devices' });

// The synthetic hub paginates these lists but does not filter or sort them. Reuse its
// first, unfiltered result so the applied gallery shows the rows the UI requested.
async function openFilterDevices(page: Page): Promise<void> {
  const [response] = await Promise.all([
    page.waitForResponse(reply => reply.url().endsWith('/graphql') && /query\s+Devices\b/.test(reply.request().postData() ?? '')),
    openDevices(page),
  ]);
  const { data } = await response.json() as { data: DevicesQuery };
  const devices = data.devices.edges.map(edge => edge.node);
  await onOperations(page, ['Devices'], async route => {
    const { variables: { filter, sort } } = route.request().postDataJSON() as { variables: DevicesQueryVariables };
    const rows = devices.filter(device =>
      (!filter?.status || filter.status.includes(device.status))
      && (!filter?.siteId || filter.siteId === device.site.id)
      && (!filter?.tags || filter.tags.every(tag => device.tags.includes(tag))));
    if (sort === 'NAME') rows.sort((a, b) => a.name.localeCompare(b.name, 'en'));
    await route.fulfill({ json: { data: { devices: connection(rows) } } });
  });
}

async function filterLogEvents(page: Page): Promise<void> {
  const events = eventRows(newHubState(loadFixtures(), () => new Date()));
  await onOperations(page, ['Events'], async route => {
    const { variables: { filter } } = route.request().postDataJSON() as { variables: EventsQueryVariables };
    const rows = events.filter(event => !filter?.severity || filter.severity.some(level => event.severity === level));
    await route.fulfill({ json: { data: { events: connection(rows) } } });
  });
}

async function openCommand(page: Page): Promise<void> {
  await page.goto(`${HUB_ORIGIN}/devices`);
  await addDevice(page);
  await page.getByRole('button', { name: /^(Enroll another device|Create an invite)$/ }).click();
  await page.getByRole('radio', { name: 'Command line' }).click();
  await expect(page.getByLabel('Computer name')).toBeVisible();
}

async function showCommand(page: Page): Promise<void> {
  const answer = {
    invite: `anima-invite.1.${'c3ludGhldGlj'.repeat(6)}.anima-link.1.hub.example`,
    claim: 'c3ludGhldGljLWNsYWltLW9mLXRoZS1nYWxsZXJ5',
    expiresAt: new Date(Date.now() + 10 * 60_000).toISOString(),
  };
  await onOperations(page, ['CreateComputerInstall'], (route) => route.fulfill({ json: { data: { createComputerInstall: answer } } }));
  await openCommand(page);
  await page.getByLabel('Computer name').fill('build-01');
  await page.getByRole('button', { name: 'Make command' }).click();
  await expect(page.getByText('Waiting for build-01.')).toBeVisible();
}

const filters = ['Status', 'Tags', 'Site', 'Sort'] as const;

async function showFilter(page: Page, name: typeof filters[number], apply: boolean): Promise<void> {
  if (apply) await openFilterDevices(page);
  else await openDevices(page);
  const rows = page.getByRole('table', { name: 'Devices' }).getByRole('rowheader');
  // D18 keeps the status choices on the count line. Keep the gallery slot for its unfiltered state.
  if (name === 'Status') {
    const counts = page.getByRole('group', { name: 'Show devices by status' });
    const all = counts.getByRole('button', { name: /^8\s*devices$/ });
    const down = counts.getByRole('button', { name: /^1\s*down$/ });
    await expect(all).toHaveAttribute('aria-pressed', 'true');
    await expect(down).toHaveAttribute('aria-pressed', 'false');
    await down.focus();
    await expect(down).toBeFocused();
    if (apply) {
      await down.press('Space');
      await expect(down).toHaveAttribute('aria-pressed', 'true');
      await expect(all).toHaveAttribute('aria-pressed', 'false');
      await expect(page).toHaveURL(/\?status=DOWN$/);
      await expect(rows).toHaveCount(1);
      await expect(rows.getByRole('link', { name: 'mac-mini' })).toBeVisible();
    }
    return;
  }

  const label = name === 'Sort' ? 'Sort: Status' : name;
  await toolbar(page).getByRole('button', { name: label, exact: true }).click();
  const panel = toolbar(page).getByRole('group', { name, exact: true });
  await expect(panel).toBeVisible();
  // Names and metrics in the table must not show through the open menu.
  await expect(panel).toHaveAttribute('data-solid', 'true');
  await expect.poll(() => panel.evaluate(element => {
    const context = document.createElement('canvas').getContext('2d');
    if (!context) throw new Error('Cannot sample the menu background');
    context.fillStyle = getComputedStyle(element).backgroundColor;
    context.fillRect(0, 0, 1, 1);
    return context.getImageData(0, 0, 1, 1).data[3];
  })).toBe(255);
  const option = panel.getByRole(name === 'Tags' ? 'checkbox' : 'radio', {
    name: { Tags: 'windows', Site: 'lab', Sort: 'Name' }[name], exact: true,
  });
  await expect(option).toBeVisible();
  await expect(option).not.toBeChecked();
  if (apply) {
    await option.check();
    await expect(option).toBeChecked();
    const chosen = { Tags: 'Tags (1)', Site: 'Site: lab', Sort: 'Sort: Name' }[name];
    const trigger = toolbar(page).getByRole('button', { name: chosen, exact: true });
    await expect(trigger).toBeVisible();
    await option.press('Escape');
    await expect(panel).toBeHidden();
    await expect(trigger).toBeFocused();
    if (name === 'Sort') await expect(rows.first()).toContainText('amd-box');
    else await expect(rows).toHaveCount(name === 'Tags' ? 2 : 7);
  }
}

async function expandLogs(page: Page) {
  await openDevices(page);
  // Capture the full-width Logs panel, including the latest event when collapsed.
  const map = toolbar(page).getByRole('button', { name: 'Map', exact: true });
  await expect(map).toHaveAttribute('aria-pressed', 'true');
  await map.click();
  await expect(map).toHaveAttribute('aria-pressed', 'false');
  const logs = page.getByRole('region', { name: 'Logs', exact: true });
  await logs.getByRole('button', { name: 'Expand', exact: true }).click();
  await expect(logs.getByRole('button', { name: 'Collapse', exact: true })).toHaveAttribute('aria-expanded', 'true');
  return logs;
}

async function openAddDevice(page: Page): Promise<void> {
  await openDevices(page);
  await addDevice(page);
}

async function addDevice(page: Page): Promise<void> {
  await page.getByRole('button', { name: 'Add device', exact: true }).click();
  await openedDialog(page, 'Add device');
}

export const DEVICE_LIST_SCREENS: readonly Screen[] = [
  { name: 'devices-grid', open: openDevices, windowOnly: true },
  {
    name: 'devices-grid-scrolled-to-end',
    open: async (page) => {
      await openDevices(page);
      await page.evaluate(() => window.scrollTo(0, document.body.scrollHeight));
    },
    windowOnly: true,
  },
  {
    name: 'devices-tiles',
    open: async (page) => {
      await openDevices(page);
      await toolbar(page).getByRole('button', { name: 'Grid', exact: true }).click();
      await expect(page.getByRole('table')).toBeHidden();
    },
    windowOnly: true,
  },
  { name: 'devices-list-problems', fixtures: withProblems, open: openDevices, windowOnly: true },
  {
    name: 'devices-tiles-problems',
    fixtures: withProblems,
    open: async (page) => {
      await openDevices(page);
      await toolbar(page).getByRole('button', { name: 'Grid', exact: true }).click();
      await expect(page.getByRole('table')).toBeHidden();
    },
    windowOnly: true,
  },
  {
    name: 'devices-nav-collapsed',
    open: async (page) => {
      await openDevices(page);
      await page.getByRole('button', { name: 'Collapse sidebar' }).click();
    },
    windowOnly: true,
  },
  {
    name: 'devices-search',
    open: async (page) => {
      await openDevices(page);
      await toolbar(page).getByRole('searchbox').fill('mac');
      await page.keyboard.press('Enter');
      await page.waitForTimeout(800);
    },
    windowOnly: true,
  },
  {
    name: 'devices-search-no-match',
    open: async (page) => {
      await openDevices(page);
      await toolbar(page).getByRole('searchbox').fill('no such device');
      await page.keyboard.press('Enter');
      await page.waitForTimeout(800);
    },
    windowOnly: true,
  },
  ...filters.map((name): Screen => ({
    name: `filter-${name.toLowerCase()}-menu`,
    ...(name === 'Status' ? { fixtures: withProblems } : {}),
    open: (page) => showFilter(page, name, false),
    windowOnly: true,
  })),
  ...filters.map((name): Screen => ({
    name: `filter-${name.toLowerCase()}-applied`,
    ...(name === 'Status' ? { fixtures: withProblems } : {}),
    open: (page) => showFilter(page, name, true),
    windowOnly: true,
  })),
  {
    name: 'devices-logs-collapsed',
    open: async (page) => {
      const logs = await expandLogs(page);
      await logs.getByRole('button', { name: 'Collapse', exact: true }).click();
      await expect(logs.getByRole('button', { name: 'Expand', exact: true })).toHaveAttribute('aria-expanded', 'false');
      await expect(logs.getByText('win-desktop · Check recovered', { exact: true })).toBeVisible();
    },
    windowOnly: true,
  },
  {
    name: 'devices-logs-filter-severity',
    open: async (page) => {
      const logs = await expandLogs(page);
      const severity = logs.getByRole('group', { name: 'Log filters' }).getByRole('group', { name: 'Severity' });
      const info = severity.getByRole('button', { name: 'Info' });
      await expect(info).toHaveAttribute('aria-pressed', 'true');
      await filterLogEvents(page);
      await info.click();
      await expect(info).toHaveAttribute('aria-pressed', 'false');
      await expect(severity.getByRole('button', { pressed: true })).toHaveCount(2);
      const events = logs.getByRole('list', { name: 'Log events' });
      await expect(events.getByText('Check recovered')).toHaveCount(0);
      await expect(events.getByText('Sign-in refused')).toBeVisible();
      await expect(events.getByText('Device entered maintenance')).toBeVisible();
    },
    windowOnly: true,
  },
  {
    name: 'live-sessions-popover',
    open: async (page) => {
      await openDevices(page);
      await page.getByRole('button', { name: /^Live sessions/ }).click();
      await expect(page.getByRole('group', { name: 'Live sessions' })).toBeVisible();
    },
    windowOnly: true,
  },
  { name: 'add-device', open: openAddDevice, windowOnly: true },
  {
    name: 'enroll-another-device',
    open: async (page) => {
      await openAddDevice(page);
      await page.getByRole('button', { name: 'Enroll another device' }).click();
      await openedDialog(page, 'Enroll another device');
    },
    windowOnly: true,
  },
  { name: 'enroll-command-form', open: openCommand, windowOnly: true },
  { name: 'enroll-command', open: showCommand, windowOnly: true },
  { name: 'enroll-command-phone', open: showCommand, layout: 'phone', windowOnly: true },
];
