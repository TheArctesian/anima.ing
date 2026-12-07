import type { RunRow } from '$lib/agent-threads/live/run';
import { parseChord, pressedIs } from '../../palette/keys/keymap';
import { keyRules, thisKeySet, type KeySet } from '../../palette/keys/web';

export const WORKSPACE_SHORTCUTS = ['filePicker.toggle', 'diff.toggle', 'terminal.toggle', 'preview.toggle'] as const;

export type WorkspaceKey = (typeof WORKSPACE_SHORTCUTS)[number];

function workspaceCommand(command: string): command is WorkspaceKey {
  return WORKSPACE_SHORTCUTS.some((shortcut) => shortcut === command);
}

/** The workspace uses the platform variants listed beside these actions in Settings. */
export function workspaceKey(event: KeyboardEvent, doc: Document, set: KeySet = thisKeySet()): WorkspaceKey | undefined {
  if (event.defaultPrevented || event.isComposing || event.repeat || doc.querySelector('dialog[open], [aria-modal="true"]') !== null) return undefined;
  if (event.target instanceof Element && event.target.closest('[data-code-terminal-keys], [role="menu"], [role="listbox"]') !== null) return undefined;
  for (const rule of keyRules(set)) {
    if (!workspaceCommand(rule.command)) continue;
    const chord = parseChord(rule.key);
    if (chord !== null && pressedIs(event, chord, set.mac)) return rule.command;
  }
  return undefined;
}

export function workspaceSupportsFiles(row: RunRow | undefined, thread: string | null): boolean {
  return row?.id === thread && row.previewFiles === true && row.lineage == null;
}
