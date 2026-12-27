import { NAVIGATION_SCREENS } from './navigation/screens-navigation';
import { DEVICE_LIST_SCREENS } from './screens-devices';
import { DEVICE_PAGE_SCREENS } from './screens-device-page';
import { SESSION_SCREENS } from './screens-sessions';
import { SETTINGS_SCREENS } from './screens-settings';
import { ERROR_SCREENS } from './screens-errors';
import { SIGN_IN_SCREENS, STATE_SCREENS } from './screens-states';
import { VPN_SCREENS } from './screens-vpn';
import type { Screen } from './shots';
import { HUB_ORIGIN } from '../synthetic/access';
import { expect } from '@playwright/test';

/** The order numbers the pictures; a screen added in the middle renumbers those after it. */
export const SCREENS: readonly Screen[] = [
  ...SIGN_IN_SCREENS,
  ...DEVICE_LIST_SCREENS,
  ...DEVICE_PAGE_SCREENS,
  ...SETTINGS_SCREENS,
  ...VPN_SCREENS,
  ...SESSION_SCREENS,
  ...STATE_SCREENS,
  {
    name: 'agent-usage',
    open: async (page) => {
      await page.goto(`${HUB_ORIGIN}/agents/usage`);
      const usage = page.getByRole('dialog', { name: 'Agent usage' });
      await usage.getByRole('tab', { name: /^Device/ }).click();
      const devices = usage.getByRole('table', { name: 'By device' });
      await expect(devices).toBeVisible();
      await expect(devices).toContainText('mac-mini');
      await expect(devices.getByRole('rowheader').first()).toBeInViewport({ ratio: 1 });
    },
  },
  ...ERROR_SCREENS,
  {
    name: 'welcome',
    signedOut: true,
    open: async (page) => {
      await page.goto(`${HUB_ORIGIN}/welcome`);
      await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
    },
  },
  ...NAVIGATION_SCREENS,
];
