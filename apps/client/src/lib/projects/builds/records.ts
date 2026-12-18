import type { BuildInput, BuildReceipt } from './api';

export const limit = 12;
export const strategyWords = { AUTO: 'Auto detect', DOCKERFILE: 'Dockerfile', RAILPACK: 'Railpack' } as const;
export const targetWords = { LINUX_X86_64: 'Linux x86-64', LINUX_AARCH64: 'Linux ARM64' } as const;

export interface BuildIntent { input: BuildInput; job: string | null }

function object(value: unknown): Record<string, unknown> | null {
  return typeof value === 'object' && value !== null && !Array.isArray(value) ? value as Record<string, unknown> : null;
}

export function identity(value: unknown): value is string {
  return typeof value === 'string' && /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/iu.test(value)
    && value !== '00000000-0000-0000-0000-000000000000';
}

export function options(value: unknown): Omit<BuildInput, 'request'> | null {
  const selection = parseSelection(value);
  return selection?.commit === '0'.repeat(40) ? null : selection;
}

// Preserve old receipts for lookup even when new submissions would be refused.
function parseSelection(value: unknown): Omit<BuildInput, 'request'> | null {
  const input = object(value);
  if (!input || !identity(input.repository) || typeof input.commit !== 'string' || !/^[0-9a-f]{40}$/iu.test(input.commit)) return null;
  const { target, strategy, memoryMib } = input;
  if (target !== 'LINUX_X86_64' && target !== 'LINUX_AARCH64') return null;
  if (strategy !== 'AUTO' && strategy !== 'DOCKERFILE' && strategy !== 'RAILPACK') return null;
  if (typeof memoryMib !== 'number' || !Number.isInteger(memoryMib) || memoryMib < 512 || memoryMib > 2048) return null;
  return { repository: input.repository, commit: input.commit.toLowerCase(), target, strategy, memoryMib };
}

function readIntent(value: unknown): BuildIntent | null {
  const row = object(value);
  const input = object(row?.input);
  const request = input?.request;
  const selection = parseSelection(input);
  if (!row || !identity(request) || !selection || !(row.job === null || identity(row.job))) return null;
  return { input: { request, ...selection }, job: row.job };
}

export function load(storage: Storage | null, key: string): BuildIntent[] | null {
  try {
    const raw = storage?.getItem(key);
    if (raw === null) return [];
    if (!raw || raw.length > 8192) return null;
    const values: unknown = JSON.parse(raw);
    if (!Array.isArray(values) || values.length > limit) return null;
    const unique = new Map<string, BuildIntent>();
    for (const value of values as unknown[]) {
      const intent = readIntent(value);
      if (!intent || unique.has(intent.input.request)) return null;
      unique.set(intent.input.request, intent);
    }
    return [...unique.values()];
  } catch { return null; }
}

export function save(storage: Storage | null, key: string, values: BuildIntent[]): boolean {
  if (!storage) return false;
  try { storage.setItem(key, JSON.stringify(values)); return true; }
  catch { return false; }
}

const labels: Record<string, string> = {
  queued: 'Queued', claimed: 'Assigned', preparing: 'Preparing source',
  running: 'Building image', finishing: 'Verifying and retaining image',
  done: 'Build completed', failed: 'Build failed', stopped: 'Stopped',
};

export function stateWords(build: BuildReceipt | undefined): string {
  return build ? labels[build.state] ?? 'Status unavailable' : 'Checking build status…';
}
export function finished(build: BuildReceipt | undefined): boolean {
  return build !== undefined && ['done', 'stopped', 'failed'].includes(build.state);
}

export const recipeWords = { DESKTOP_RELEASE: 'Desktop build', SOURCE_IMAGE: 'Source image' } as const;
export const desktopTargetWords = { LINUX_X86_64: 'Linux x86-64', DARWIN_UNIVERSAL: 'macOS universal' } as const;
const builtRecipes: Record<string, string> = { desktop_release: 'Desktop build', source_image_v1: 'Source image' };
const builtTargets: Record<string, string> = {
  'linux-x86_64': 'Linux x86-64', 'linux-aarch64': 'Linux ARM64', 'darwin-universal': 'macOS universal',
};

export function recipeOf(recipe: string | undefined): string {
  return recipe === undefined ? 'Build' : builtRecipes[recipe] ?? recipe;
}
export function targetOf(target: string | undefined): string {
  return target === undefined ? '' : builtTargets[target] ?? target;
}
export function versionForm(value: string): boolean {
  return /^(0|[1-9][0-9]{0,8})\.(0|[1-9][0-9]{0,8})\.(0|[1-9][0-9]{0,8})$/u.test(value);
}

const jobLabels: Record<string, string> = {
  QUEUED: 'Queued', CLAIMED: 'Assigned', PREPARING: 'Preparing', RUNNING: 'Running',
  FINISHING: 'Finishing', DONE: 'Done', FAILED: 'Failed', STOPPED: 'Stopped',
};
export function jobStateWords(state: string): string {
  return jobLabels[state] ?? 'Status unavailable';
}
export function jobTone(state: string): 'up' | 'down' | 'warning' | 'unknown' {
  if (state === 'DONE' || state === 'RUNNING') return 'up';
  if (state === 'FAILED') return 'down';
  return state === 'STOPPED' ? 'warning' : 'unknown';
}
