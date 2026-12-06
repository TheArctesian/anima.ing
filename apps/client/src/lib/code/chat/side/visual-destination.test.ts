import { expect, it, vi } from 'vitest';
import { bindScreenshotDraft } from './visual-destination';

it('holds the screenshot recipient across capture and refuses a changed destination', () => {
  const parentDraft = { addDeviceScreenshot: vi.fn(() => null) };
  const childDraft = { addDeviceScreenshot: vi.fn(() => null) };
  const current = { parent: 'parent', child: null as string | null, parentDraft, childDraft };
  const png = new File(['fixture'], 'screen.png', { type: 'image/png' });

  const main = bindScreenshotDraft(() => current);
  expect(main?.attach(png)).toBeNull();
  expect(parentDraft.addDeviceScreenshot).toHaveBeenCalledExactlyOnceWith('parent', png);

  current.child = 'child';
  const side = bindScreenshotDraft(() => current);
  expect(side?.attach(png)).toBeNull();
  expect(childDraft.addDeviceScreenshot).toHaveBeenCalledExactlyOnceWith('child', png);

  current.child = null;
  expect(side?.attach(png)).toMatch(/draft changed/);
  expect(childDraft.addDeviceScreenshot).toHaveBeenCalledTimes(1);
  expect(parentDraft.addDeviceScreenshot).toHaveBeenCalledTimes(1);
});

it('waits for the selected Side Chat draft instead of attaching to the main draft', () => {
  const parentDraft = { addDeviceScreenshot: vi.fn(() => null) };
  const current = { parent: 'parent', child: 'child', parentDraft, childDraft: undefined };
  expect(bindScreenshotDraft(() => current)).toBeUndefined();
  expect(parentDraft.addDeviceScreenshot).not.toHaveBeenCalled();
});
