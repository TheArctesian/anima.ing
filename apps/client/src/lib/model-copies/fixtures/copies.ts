import type { HostingModelCopiesQuery } from '../../hub/generated/graphql';

type ModelCopy = HostingModelCopiesQuery['modelCopies'][number];

export const GIB = 1024 * 1024 * 1024;

export function copy(change: Partial<ModelCopy> & Pick<ModelCopy, 'id'>): ModelCopy {
  return {
    speed: null,
    pool: null,
    place: { kind: 'MACHINE', id: 'm-pop', name: 'pop-os' },
    address: 'qwen3:8b-q4_k_m',
    origin: 'PULLED',
    format: 'GGUF',
    quantisation: 'Q4_K_M',
    repository: 'unsloth/Qwen3-8B-GGUF',
    sizeBytes: 5 * GIB,
    fileCount: 1,
    state: 'DOWNLOADED',
    progress: null,
    reason: null,
    load: null,
    createdAt: '2026-11-23T10:00:00Z',
    ...change,
  };
}

export const COPIES: readonly ModelCopy[] = [
  copy({ id: 'c-pop-qwen', state: 'DOWNLOADING', progress: { bytes: 2 * GIB, totalBytes: 5 * GIB, bytesPerSecond: 10 * 1024 * 1024, secondsLeft: 300 } }),
  copy({ id: 'c-pop-gemma', address: 'gemma3:4b-q8_0', quantisation: 'Q8_0', repository: 'bartowski/gemma-3-4b-it-GGUF', sizeBytes: 4 * GIB, state: 'VALIDATED', load: { state: 'READY', idleSeconds: 900, pinned: false, readAt: '2026-12-11T18:25:00Z' } }),
  copy({ id: 'c-nas-qwen', place: { kind: 'MACHINE', id: 'm-nas', name: 'nas' }, state: 'FAILED', reason: 'checksum' }),
];
