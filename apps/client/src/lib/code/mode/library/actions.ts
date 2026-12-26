import type { MenuEntry } from '../../kit/menu';
import type { Details } from './catalog';

export type ChatAction = 'rename' | 'pin' | 'archive' | 'delete';

/** What a person can do to one saved chat, from its row in the list and from the head of the open chat. */
export function chatActions({ pinned, archived }: Details): MenuEntry[] {
  return [
    { kind: 'choice', id: 'rename', label: 'Rename or move…', icon: 'pencil' },
    { kind: 'choice', id: 'pin', label: pinned ? 'Unpin' : 'Pin', icon: pinned ? 'pin-off' : 'pin' },
    { kind: 'choice', id: 'archive', label: archived ? 'Unarchive' : 'Archive', icon: 'archive' },
    { kind: 'line' },
    { kind: 'choice', id: 'delete', label: 'Delete…', icon: 'trash-2', danger: true },
  ];
}
