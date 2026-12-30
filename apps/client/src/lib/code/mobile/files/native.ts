import type { AgentThreadPartInput } from '$lib/hub/generated/graphql';
import type { HubResult } from '$lib/hub/hub';
import { base64 } from '../../composer/run/upload';

const chunk = 384 * 1024;
type Upload = (input: AgentThreadPartInput) => Promise<HubResult<boolean>>;
export interface Transfer {
  files: readonly File[];
  active: () => boolean;
  progress: (message: string) => void;
}

// A receipt retry closes over the original transfer. The hub includes the batch ID
// in the command identity, even if the first response never reached this phone.
const staged = new WeakMap<Transfer, { batch: string; files: readonly File[] }>();

function unchanged(transfer: Transfer, files: readonly File[]): boolean {
  return transfer.active() && transfer.files.length === files.length && files.every((file, i) => file === transfer.files[i]);
}

function refused(message: string) {
  return { ok: false as const, error: { code: 'VALIDATION' as const, message, fields: [] } };
}

/** Only the final command can run a prompt. Parts alone cannot start work. */
export async function withNativeFiles<T>(upload: Upload, transfer: Transfer | undefined, submit: (extra: { files?: string }) => Promise<HubResult<T>>): Promise<HubResult<T>> {
  if (!transfer) return submit({});
  const prior = staged.get(transfer);
  if (prior) {
    if (!unchanged(transfer, prior.files)) return refused('Cannot retry this upload. Check the original receipt.');
    return submit({ files: prior.batch });
  }
  if (!transfer.active()) return refused(cancelled);
  const files = [...transfer.files];
  if (!files.length) return submit({});
  const result = await stage(upload, transfer, files);
  if (!result.ok) return result;
  if (!unchanged(transfer, files)) return refused(cancelled);
  staged.set(transfer, { batch: result.value, files });
  return submit({ files: result.value });
}

const cancelled = 'Upload cancelled. Your message was not sent.';

async function stage(upload: Upload, transfer: Transfer, files: readonly File[]): Promise<HubResult<string>> {
  const { progress } = transfer;
  const total = files.reduce((count, file) => count + Math.ceil(file.size / chunk), 0);
  if (total > 32 || files.some((file) => !file.size)) return refused('Choose smaller or fewer files, up to 12 MB per message. Remove empty files.');
  const batch = crypto.randomUUID();
  let part = 0;
  try {
    for (const file of files) {
      for (let offset = 0; offset < file.size; offset += chunk) {
        progress(`Uploading attachments · ${part + 1} of ${total}`);
        const bytes = base64(new Uint8Array(await file.slice(offset, offset + chunk).arrayBuffer()));
        if (!unchanged(transfer, files)) return refused(cancelled);
        const response = await upload({ batch, part, total, name: file.name, mime: file.type, size: file.size, offset, bytes });
        if (!response.ok || !response.value) return refused('Could not upload the attachment. Check your connection and hub version, then retry.');
        part++;
      }
    }
  } catch {
    return refused('Could not read the attachment. Choose the file again.');
  } finally { progress(''); }
  return { ok: true, value: batch };
}
