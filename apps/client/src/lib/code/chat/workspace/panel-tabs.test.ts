import { expect, it } from 'vitest';
import { offeredTabs, shownTab, tabAfterKey } from './panel-tabs';

const ALL = { changes: true, files: true, terminal: true, browser: true } as const;

it('TH184 lists the tabs in the order of the mockup and leaves out a tab with nothing to show', () => {
  expect(offeredTabs(ALL)).toEqual(['changes', 'files', 'terminal', 'browser']);
  expect(offeredTabs({ ...ALL, files: false, browser: false })).toEqual(['changes', 'terminal']);
  expect(offeredTabs({ changes: false, files: false, terminal: false, browser: false })).toEqual([]);
});

it('TH184 shows the asked tab only when the thread offers it', () => {
  expect(shownTab('files', ['changes', 'files'])).toBe('files');
  expect(shownTab('terminal', ['changes', 'files'])).toBeNull();
  expect(shownTab(null, ['changes'])).toBeNull();
});

it('TH184 moves between the tabs with the arrows, wrapping, and Home and End', () => {
  const tabs = offeredTabs(ALL);
  expect(tabAfterKey('ArrowRight', tabs, 'changes')).toBe('files');
  expect(tabAfterKey('ArrowRight', tabs, 'browser')).toBe('changes');
  expect(tabAfterKey('ArrowLeft', tabs, 'changes')).toBe('browser');
  expect(tabAfterKey('End', tabs, 'files')).toBe('browser');
  expect(tabAfterKey('Home', tabs, 'files')).toBe('changes');
  expect(tabAfterKey('Enter', tabs, 'files')).toBeUndefined();
});
