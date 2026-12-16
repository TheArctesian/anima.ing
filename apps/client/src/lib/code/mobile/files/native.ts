import type { AgentThreadPartInput } from '$lib/hub/generated/graphql';
import type { HubResult } from '$lib/hub/hub';
import { base64 } from '../../composer/run/upload';

const chunk = 384 * 1024;
export interface Transfer {
  files: readonly File[];
  active: () => boolean;
  progress: (message: string) => void;
}

function refused(message: string) {
  return { ok: false as const, error: { code: 'VALIDATION' as const, message, fields: [] } };
}

/** Only the final command can run a prompt. Parts alone cannot start work. */
export async function withNativeFiles<T>(upload: (input: AgentThreadPartInput) => Promise<HubResult<boolean>>, transfer: Transfer | undefined, submit: (extra: { files?: string }) => Promise<HubResult<T>>): Promise<HubResult<T>> {
  if (!transfer?.files.length) return submit({});
  const { files, progress } = transfer;
  const total = files.reduce((count, file) => count + Math.ceil(file.size / chunk), 0);
  if (total > 32 || files.some((file) => !file.size)) return refused('Choose smaller or fewer files, up to 12 MB per message. Remove empty files.');
  const batch = crypto.randomUUID();
  let part = 0;
  try {
    for (const file of files) {
      for (let offset = 0; offset < file.size; offset += chunk) {
        progress(`Uploading attachments · ${part + 1} of ${total}`);
        const bytes = base64(new Uint8Array(await file.slice(offset, offset + chunk).arrayBuffer()));
        if (!transfer.active()) return refused('Upload cancelled. Your message was not sent.');
        const response = await upload({ batch, part, total, name: file.name, mime: file.type, size: file.size, offset, bytes });
        if (!response.ok || !response.value) return refused('Could not upload the attachment. Check your connection and hub version, then retry.');
        part++;
      }
    }
  } catch {
    return refused('Could not read the attachment. Choose the file again.');
  } finally { progress(''); }
  if (!transfer.active()) return refused('Upload cancelled. Your message was not sent.');
  return submit({ files: batch });
}
