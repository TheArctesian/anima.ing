import { LIMITS, pasteDecision, type AttachmentSource } from './attach';
import type { Can } from '../draft';
import type { CardState } from '../card-state.svelte';
import type Editor from '../editor/Editor.svelte';

/** A long paste becomes a text file when the engine takes files, otherwise it stays in the prompt while it fits. */
export function pasteLongText(card: CardState, editor: Editor | undefined, canAttach: boolean, text: string): void {
  const end = card.prompt.length;
  const room = canAttach && card.attachments.length < LIMITS.count;
  const names = card.attachments.map((attachment) => attachment.name);
  const decision = pasteDecision({ files: [], folders: 0, plainText: text, asText: false, chips: false }, { promptLength: end, selection: { start: end, end }, names, room });
  if (decision.act === 'fold') card.add([new File([text], decision.name, { type: decision.mime })], 0, 'clipboard');
  else if (decision.act === 'refuse') card.problem = `${decision.title}. ${decision.description}`;
  else editor?.insert(text);
}

/** Files that were dropped or pasted: attached when the chat takes files, else the card says why not. */
export function offerFiles(card: CardState, can: Can, offer: { files: readonly File[]; folders: number; source: AttachmentSource }): boolean {
  if (can.can) card.add(offer.files, offer.folders, offer.source);
  else card.problem = can.reason;
  return can.can;
}
