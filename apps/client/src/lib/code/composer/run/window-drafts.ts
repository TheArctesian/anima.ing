import { releasePreviews, type Attachment } from '../attachments/attach';
import type { Message } from '../engine';

type Draft = Required<Message> & { readonly deliveryProblem: string | null };

/** Each chat's unsent message outlives its composer while this window stays open. */
const kept = new Map<string, Draft>();
const HELD_FOR_MS = 60 * 60 * 1000;

/** Reading stops when a draft is set aside. Its unfinished files cannot resume on restore. */
export function restoredFiles(attachments: readonly Attachment[]): readonly Attachment[] {
  releasePreviews(attachments.filter((file) => file.state.state === 'reading'));
  return attachments.filter((file) => file.state.state !== 'reading');
}

export function draftFor(key: string | undefined): Draft | undefined {
  return key === undefined ? undefined : kept.get(key);
}

export function keepDraft(key: string, draft: Draft): void {
  if (draft.prompt === '' && draft.attachments.length === 0 && draft.context.length === 0) kept.delete(key);
  else kept.set(key, draft);
}

/** The active composer replaces its cached draft. Only its files can still be uploading. */
export function waitingFiles(key: string | undefined, attachments: readonly Attachment[], aside: Message | null, now: () => number): readonly Attachment[] {
  const others = [...kept].flatMap(([id, draft]) => (id === key ? [] : draft.attachments));
  const mine = [...attachments, ...(aside?.attachments ?? [])];
  // The runner drops a file that is not sent in one hour: such a file takes no room there.
  const held = (attachment: Attachment): boolean => attachment.held !== undefined && now() - attachment.held < HELD_FOR_MS;
  return [...others.filter(held), ...mine.filter((attachment) => held(attachment) || attachment.state.state === 'reading')];
}
