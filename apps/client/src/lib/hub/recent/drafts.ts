import { indexedRecords } from './indexed';

interface Block { iv: Uint8Array<ArrayBuffer>; data: ArrayBuffer }
interface SealedDraft { key: string; at: number; secret: CryptoKey; blocks: Block[] }
interface Part { name: string; type: string; lastModified: number }
const lifetime = 24 * 60 * 60 * 1000;
const maximum = 96 * 1024 * 1024;
const name = 'anima-phone-drafts';
let epoch = 0;
let pending = Promise.resolve();

// Keep sign-out ordered with writes already in flight. A detached webview
// cannot write back an old draft after the signed-in scope was cleared.
function serial<T>(operation: () => Promise<T>) {
  const result = pending.then(operation);
  pending = result.then(() => undefined, () => undefined);
  return result;
}

export async function forgetDrafts() {
  epoch++;
  const factory = globalThis.indexedDB;
  if (factory) await serial(() => indexedRecords<SealedDraft>(factory, name).clear());
}

function parameters(key: string, at: number, index: number, iv: Uint8Array<ArrayBuffer>) {
  const additionalData = new TextEncoder().encode(JSON.stringify([key, at, index]));
  return { name: 'AES-GCM', iv, additionalData };
}

async function seal(key: string, text: string, files: readonly File[]): Promise<SealedDraft> {
  const at = Date.now();
  if (files.reduce((total, file) => total + file.size, 0) > maximum) throw new Error('Draft storage limit');
  const secret = await crypto.subtle.generateKey({ name: 'AES-GCM', length: 256 }, false, ['encrypt', 'decrypt']);
  const parts = files.map(({ name, type, lastModified }) => ({ name, type, lastModified }));
  const header = new Blob([JSON.stringify({ text, parts })]);
  const blocks: Block[] = [];
  for (const part of [header, ...files]) {
    const iv = crypto.getRandomValues(new Uint8Array(12));
    const data = await crypto.subtle.encrypt(parameters(key, at, blocks.length, iv), secret, await part.arrayBuffer());
    blocks.push({ iv, data });
  }
  return { key, at, secret, blocks };
}

async function unseal(record: SealedDraft, key: string) {
  const { at, blocks, secret } = record;
  const read = async (index: number) => {
    const part = blocks[index];
    if (!part) throw new Error('Missing draft');
    return crypto.subtle.decrypt(parameters(key, at, index, part.iv), secret, part.data);
  };
  const { text, parts } = JSON.parse(new TextDecoder().decode(await read(0))) as { text: string; parts: Part[] };
  if (parts.length + 1 !== blocks.length) throw new Error('Incomplete draft');
  const files = [];
  for (const [index, part] of parts.entries()) files.push(new File([await read(index + 1)], part.name, part));
  return { text, files };
}

export function draftStorage(key: string, factory: IDBFactory) {
  const current = epoch;
  const store = indexedRecords<SealedDraft>(factory, name);
  let revision = 0;
  return {
    async read() {
      return serial(async () => {
        if (current !== epoch) return;
        const record = await store.read(key);
        if (!record) return;
        if (record.at > Date.now() || Date.now() - record.at > lifetime) {
          await store.remove(key);
          return;
        }
        const result = await unseal(record, key);
        return current === epoch ? result : undefined;
      });
    },
    save(text: string, files: readonly File[]) {
      const update = ++revision;
      return serial(async () => {
        if (current !== epoch || update !== revision) return;
        if (!text) return store.remove(key);
        try {
          const record = await seal(key, text, files);
          if (current === epoch && update === revision) await store.write(record, 4);
        } catch (error) {
          await store.remove(key);
          throw error;
        }
      });
    },
  };
}
