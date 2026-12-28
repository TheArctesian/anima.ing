import type { ApplicationApplyInput } from '$lib/hub/generated/graphql';
import type { HubResult } from '$lib/hub/hub';
import type { ApplyStatus } from '../api';

/** The operator reviews and submits these same in-memory bytes. */
export type ComposeDraft = Readonly<ApplicationApplyInput & { applicationId: string; pull: boolean; keepPrevious: boolean }>;

export function canonicalUuid(value: string): string | null {
  const body = value.startsWith('urn:uuid:') ? value.slice(9) : value;
  const plain = body.startsWith('{') && body.endsWith('}') ? body.slice(1, -1) : body;
  if (/^[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}$/iu.test(plain)) return plain.toLowerCase();
  if (/^[0-9a-f]{32}$/iu.test(plain)) {
    return [plain.slice(0, 8), plain.slice(8, 12), plain.slice(12, 16), plain.slice(16, 20), plain.slice(20)].join('-').toLowerCase();
  }
  return null;
}

type Binding = Pick<ApplyStatus, 'applicationId' | 'deviceId'>;
type ReadReceipt = { value: ApplyStatus } | { problem: string };

export function applyBinding({ applicationId, deviceId }: Binding): string {
  return `${deviceId}/${applicationId}`;
}

function sameBinding(receipt: ApplyStatus, expected: Binding): boolean {
  return receipt.deviceId === expected.deviceId && receipt.applicationId === expected.applicationId;
}

export function matchesApply(receipt: ApplyStatus, id: string, expected: Binding | null): boolean {
  return receipt.id === id && (expected === null || sameBinding(receipt, expected));
}

export function queueReceipt(answer: HubResult<ApplyStatus>, expected: Binding): ReadReceipt | null {
  if (!answer.ok) {
    return ['FORBIDDEN', 'UNAUTHENTICATED', 'VALIDATION', 'CONFLICT', 'NOT_FOUND', 'unserved'].includes(answer.error.code)
      ? { problem: answer.error.message }
      : null;
  }
  const value = answer.value;
  return typeof value?.id === 'string' && value.id.trim() !== '' && sameBinding(value, expected) ? { value } : null;
}

export function readReceipt(answer: HubResult<ApplyStatus | null>, id: string, expected: Binding | null, onlyId: string | null): ReadReceipt {
  if (!answer.ok) return { problem: answer.error.message };
  if (answer.value === null) return { problem: 'No apply has that ID.' };
  if (!matchesApply(answer.value, id, expected)) {
    return { problem: 'The Hub returned a different apply receipt. Check the same apply ID again.' };
  }
  if (onlyId !== null && answer.value.deviceId !== onlyId) return { problem: 'This apply belongs to a different device.' };
  return { value: answer.value };
}
