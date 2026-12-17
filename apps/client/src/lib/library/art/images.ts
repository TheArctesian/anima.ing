import type { Hub } from '$lib/hub/hub';
import { coverFiles } from '../api';

const owner = (edition: string) => 'book_edition:' + edition;
const name = 'cover.jpg';
export async function loadCover(hub: Hub, edition: string) {
  if (!hub.attachment) return;
  const result = await hub.request(coverFiles, { owner: owner(edition) });
  if (!result.ok) return;
  const file = result.value.attachments.find(
    (f) => f.key === 'library' && f.name === name && f.mediaType === 'image/jpeg' && f.size <= 800000,
  );
  if (file) return hub.attachment({ id: file.id });
}
export async function storeCover(hub: Hub, edition: string, file: Blob) {
  if (!hub.attachment) throw new Error('No attachment store.');
  await hub.attachment({ file, key: 'library', name, owner: owner(edition) });
}
export function fromLookup(encoded: string) {
  return new Blob([Uint8Array.from(atob(encoded), (c) => c.charCodeAt(0))], { type: 'image/jpeg' });
}
export async function resize(file: Blob) {
  const bitmap = await createImageBitmap(file);
  try {
    const canvas = document.createElement('canvas');
    const ratio = Math.min(1, 900 / Math.max(bitmap.width, bitmap.height));
    canvas.width = bitmap.width * ratio;
    canvas.height = bitmap.height * ratio;
    const ctx = canvas.getContext('2d');
    if (!ctx) throw new Error('Cannot resize photo.');
    ctx.drawImage(bitmap, 0, 0, canvas.width, canvas.height);
    const jpeg = await new Promise<Blob | null>((resolve) => canvas.toBlob(resolve, 'image/jpeg', 0.87));
    if (!jpeg || jpeg.size > 800000) throw new Error('Choose a smaller image.');
    return jpeg;
  } finally {
    bitmap.close();
  }
}
