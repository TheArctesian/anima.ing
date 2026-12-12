import type { CatalogueOverrideChangeInput } from '$lib/hub/generated/graphql';
import type { Plan, Review, Slot, SlotValue } from './api';

export function initialValue(value: SlotValue): string {
  switch (value.__typename) {
    case 'CatalogueOverridePortValue': return String(value.publishedPort);
    case 'CatalogueOverrideBooleanValue': return String(value.enabled);
    case 'CatalogueOverrideIntegerValue': return String(value.number);
    case 'CatalogueOverrideChoiceValue': return value.choice;
  }
}

export function label(value: SlotValue): string {
  if (value.__typename === 'CatalogueOverridePortValue') return `127.0.0.1:${String(value.publishedPort)} → ${value.service}:${String(value.containerPort)}`;
  if (value.__typename === 'CatalogueOverrideBooleanValue') return value.enabled ? 'On' : 'Off';
  return initialValue(value);
}

export function setting(slot: Slot, value: string): CatalogueOverrideChangeInput | null {
  switch (slot.kind) {
    case 'ENVIRONMENT_CHOICE':
      return slot.choices.some((option) => option.id === value) ? { slot: slot.id, value: { environmentChoice: value } } : null;
    case 'ENVIRONMENT_BOOLEAN':
      return value === 'true' || value === 'false' ? { slot: slot.id, value: { environmentBoolean: value === 'true' } } : null;
    case 'PUBLISHED_PORT':
    case 'ENVIRONMENT_INTEGER': {
      const integer = Number(value);
      if (!/^-?[0-9]+$/.test(value) || !Number.isSafeInteger(integer)
        || integer < (slot.minimum ?? 0) || integer > (slot.maximum ?? 0)) return null;
      return { slot: slot.id, value: slot.kind === 'PUBLISHED_PORT' ? { publishedPort: integer } : { environmentInteger: integer } };
    }
  }
}

export function exactPlan(next: Plan, target: { entryId: string; deviceId: string; recipeRevision: string }): boolean {
  return next.entryId === target.entryId && next.deviceId === target.deviceId && next.recipeRevision === target.recipeRevision
    && /^[0-9a-f]{64}$/.test(next.digest);
}

export function sameReview(left: Review, right: Review): boolean {
  return left.id === right.id && left.revision === right.revision && left.applicationId === right.applicationId
    && exactPlan(right.plan, left.plan) && left.plan.digest === right.plan.digest
    && (left.jobId === null || right.jobId === left.jobId);
}

export function timestamp(value: string, timeStyle: 'short' | 'medium' = 'short'): string {
  const date = new Date(value);
  return Number.isNaN(date.valueOf()) ? 'Unavailable' : new Intl.DateTimeFormat(undefined, { dateStyle: 'medium', timeStyle }).format(date);
}
