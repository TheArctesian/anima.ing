import { composes } from '../../composer/picker/keys';
import { parseChord, pressedIs } from '../../palette/keys/keymap';
import { keyRules, thisKeySet, type KeySet } from '../../palette/keys/web';

export type WorkspaceKey = 'filePicker.toggle' | 'diff.toggle' | 'terminal.toggle' | 'preview.toggle';

function workspaceCommand(command: string): command is WorkspaceKey {
  return command === 'filePicker.toggle' || command === 'diff.toggle' || command === 'terminal.toggle' || command === 'preview.toggle';
}

/** The workspace uses the platform variants listed beside these actions in Settings. */
export function workspaceKey(event: KeyboardEvent, doc: Document, set: KeySet = thisKeySet()): WorkspaceKey | undefined {
  if (event.defaultPrevented || composes(event) || event.repeat || doc.querySelector('dialog[open], [aria-modal="true"]') !== null) return undefined;
  if (event.target instanceof Element && event.target.closest('[data-code-terminal-keys], [role="menu"], [role="listbox"]') !== null) return undefined;
  for (const rule of keyRules(set)) {
    if (!workspaceCommand(rule.command)) continue;
    const chord = parseChord(rule.key);
    if (chord !== null && pressedIs(event, chord, set.mac)) return rule.command;
  }
  return undefined;
}
