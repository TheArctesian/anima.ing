import type { Ask, RunRow } from '$lib/agent-threads/live/run';
import { programName } from '$lib/agent-threads/thread';
import type { CodeIconName } from '../icons/icons';
import type { MenuEntry } from '../kit/menu';

/** What an agent asks to do (03 section A.10). */
export type ApprovalKind = 'command' | 'file-change' | 'file-read' | 'permission' | 'app-access';

export interface ApprovalLook {
  /** The row's accessible name. */
  readonly name: string;
  readonly icon: CodeIconName;
}

export const APPROVAL_LOOKS: Readonly<Record<ApprovalKind, ApprovalLook>> = {
  command: { name: 'Command approval', icon: 'terminal' },
  'file-change': { name: 'File change approval', icon: 'square-pen' },
  'file-read': { name: 'File read approval', icon: 'eye' },
  permission: { name: 'App permission approval', icon: 'wrench' },
  'app-access': { name: 'App access approval', icon: 'hammer' },
};

/** The "More" menu when the agent sends no answers of its own. */
export const DEFAULT_MORE: readonly MenuEntry[] = [
  { kind: 'choice', id: 'cancel', label: 'Cancel' },
  { kind: 'choice', id: 'acceptForSession', label: 'Always allow this session' },
];

/** The words that take the place of the answers when the agent's process has stopped. */
export const PROCESS_GONE = 'Provider process is gone. Interrupt or restart the run to respond.';


export type ApprovalThread = Pick<RunRow, 'folder' | 'program'>;

const CODEX_TOOLS = { command: 'Command execution', file_change: 'File change', tool: 'Tool request', question: 'Question' } as const;

export function approvalContext(ask: Ask, thread: ApprovalThread | undefined): {
  readonly detail: string;
  readonly app: string | undefined;
  readonly reason: string | undefined;
  readonly folder: string | undefined;
  readonly tool: string | undefined;
  readonly patch: string | undefined;
} {
  const codex = thread?.program === 'codex';
  const fileChange = ask.kind === 'file_change';
  return {
    detail: codex && fileChange ? '' : ask.subject,
    app: thread === undefined ? undefined : programName(thread.program),
    reason: codex && fileChange && ask.subject !== '' ? ask.subject : undefined,
    folder: thread?.folder || undefined,
    // Codex sends the item ID in `tool`. Its request kind is the available label.
    tool: codex ? CODEX_TOOLS[ask.kind] : ask.tool || undefined,
    patch: fileChange ? ask.diff || undefined : undefined,
  };
}

/** Show through the twelfth line or six hundredth character, whichever comes first (R-553). */
export function approvalPreview(text: string): string {
  let end = 0;
  let lines = 1;
  let characters = 0;
  for (const character of text) {
    if (characters === 600 || (character === '\n' && lines === 12)) return text.slice(0, end);
    end += character.length;
    characters += 1;
    if (character === '\n') lines += 1;
  }
  return text;
}


const HIDDEN_APPROVAL_MARK = /[\p{Cc}\p{Default_Ignorable_Code_Point}\u2028\u2029\ufff9-\ufffb]/gu;

/** Preserve the request while making any mark that can hide or reorder the review visible (THR-125). */
export function visibleApprovalText(text: string): string {
  return text.replace(HIDDEN_APPROVAL_MARK, (mark) => {
    if (mark === '\n' || mark === '\t') return mark;
    const point = (mark.codePointAt(0) ?? 0).toString(16).toUpperCase().padStart(4, '0');
    return '⟦U+' + point + '⟧';
  });
}
