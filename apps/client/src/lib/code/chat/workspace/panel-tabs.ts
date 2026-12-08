/**
 * The tabs of the right panel of the Code page (TH184; mockup code-bots version 6): plain words, in this order. A tab
 * that has nothing to show for the open thread is left out of the strip, not drawn switched off.
 */
export type PanelTab = 'changes' | 'files' | 'terminal' | 'browser';

export const PANEL_TABS: readonly { readonly tab: PanelTab; readonly label: string }[] = [
  { tab: 'changes', label: 'Changes' },
  { tab: 'files', label: 'Files' },
  { tab: 'terminal', label: 'Terminal' },
  { tab: 'browser', label: 'Browser' },
];

export type PanelOffer = Readonly<Record<PanelTab, boolean>>;

export function offeredTabs(offer: PanelOffer): readonly PanelTab[] {
  return PANEL_TABS.filter(({ tab }) => offer[tab]).map(({ tab }) => tab);
}

/** The tab that shows: the one that is asked for, when the thread offers it; none otherwise. */
export function shownTab(asked: PanelTab | null, offered: readonly PanelTab[]): PanelTab | null {
  return asked !== null && offered.includes(asked) ? asked : null;
}

/** The tab that an arrow key or Home or End moves to, in a tab list that wraps; undefined for any other key. */
export function tabAfterKey(key: string, offered: readonly PanelTab[], from: PanelTab): PanelTab | undefined {
  const at = offered.indexOf(from);
  if (key === 'Home') return offered[0];
  if (key === 'End') return offered.at(-1);
  if (at === -1 || (key !== 'ArrowLeft' && key !== 'ArrowRight')) return undefined;
  return offered[(at + (key === 'ArrowRight' ? 1 : -1) + offered.length) % offered.length];
}
