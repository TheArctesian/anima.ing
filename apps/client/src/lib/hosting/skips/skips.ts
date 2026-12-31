import type { ImageUpdate } from '$lib/containers/api';

/**
 * HOST-056: the answers of a machine after a skip, so the list need not ask the registries again. Each container of the
 * image whose registry gives the skipped digest has the state SKIPPED.
 */
export function ignored(updates: readonly ImageUpdate[], image: string, digest: string): readonly ImageUpdate[] {
  return updates.map((update) => (update.image === image && update.registryDigest === digest && update.state === 'NEWER_IMAGE'
    ? { ...update, state: 'SKIPPED' } : update));
}

/** HOST-056: the answers after the skip of the image was taken back: its newer image is listed again. */
export function restored(updates: readonly ImageUpdate[], image: string): readonly ImageUpdate[] {
  return updates.map((update) => (update.image === image && update.state === 'SKIPPED' ? { ...update, state: 'NEWER_IMAGE' } : update));
}
