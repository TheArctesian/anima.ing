import type { ApplyCalls } from '../api';

interface Selection {
  onlyId: string | null;
  preferredId: string;
  target: string;
  applicationId: string;
}

/** A preferred or sole device is a default for a new draft only. */
export function composeTargets(answer: Awaited<ReturnType<ApplyCalls['targets']>>, selection: Selection) {
  const { onlyId, preferredId, target, applicationId } = selection;
  if (!answer.ok) return { targets: [], target, problem: answer.error.message };
  const targets = answer.value.filter(option => onlyId === null || onlyId === option.id);
  if (targets.some(option => option.id === target)) return { targets, target, problem: '' };
  if (target && applicationId.trim()) {
    return { targets: [], target, problem: 'The original device is unavailable. Refresh devices when it is ready.' };
  }
  const fallback = targets.find(option => option.id === preferredId)?.id ?? (targets.length === 1 ? targets[0]?.id ?? '' : '');
  return { targets, target: fallback, problem: '' };
}
