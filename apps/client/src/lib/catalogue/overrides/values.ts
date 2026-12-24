import type {
  CatalogueOverrideChangeInput, CatalogueOverrideProposalInput, CatalogueOverrideValueInput,
} from '$lib/hub/generated/graphql';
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

/** The plan is for the same entry, machine and recipe revision, and its digest has the form of a lowercase SHA-256. */
function sameTarget(next: Plan, target: Pick<Plan, 'entryId' | 'deviceId' | 'recipeRevision'>): boolean {
  return next.entryId === target.entryId && next.deviceId === target.deviceId && next.recipeRevision === target.recipeRevision
    && /^[0-9a-f]{64}$/.test(next.digest);
}

function matchesChange(effective: SlotValue, requested: CatalogueOverrideValueInput): boolean {
  switch (effective.__typename) {
    case 'CatalogueOverridePortValue': return requested.publishedPort === effective.publishedPort;
    case 'CatalogueOverrideBooleanValue': return requested.environmentBoolean === effective.enabled;
    case 'CatalogueOverrideIntegerValue': return requested.environmentInteger === effective.number;
    case 'CatalogueOverrideChoiceValue': return requested.environmentChoice === effective.choice;
  }
}

/** The plan binds the proposal: its target, and each requested value as the effective value of its slot (the CLI `plan_matches`). */
export function exactPlan(next: Plan, proposal: CatalogueOverrideProposalInput): boolean {
  return sameTarget(next, proposal) && proposal.changes.every((change) =>
    next.effective.some((slot) => slot.slot === change.slot && matchesChange(slot.effective, change.value)));
}

type PreparedAnswer = { kind: 'lost' } | { kind: 'changed' } | { kind: 'matching'; request: Review };

/** The same key gets the first request again, so only a lost answer is sent again; a changed one needs a new preview (H177 Section 5). */
export function preparedAnswer(receipt: Review | null, reviewed: { plan: Plan; proposal: CatalogueOverrideProposalInput }): PreparedAnswer {
  if (receipt === null) return { kind: 'lost' };
  const bound = exactPlan(receipt.plan, reviewed.proposal) && receipt.plan.digest === reviewed.plan.digest
    && receipt.reviewPath === `/hosting/catalogue/overrides/${receipt.id}`;
  return bound ? { kind: 'matching', request: receipt } : { kind: 'changed' };
}

export function sameReview(left: Review, right: Review): boolean {
  return left.id === right.id && left.revision === right.revision && left.applicationId === right.applicationId
    && sameTarget(right.plan, left.plan) && left.plan.digest === right.plan.digest
    && (left.jobId === null || right.jobId === left.jobId);
}

export function timestamp(value: string, timeStyle: 'short' | 'medium' = 'short'): string {
  const date = new Date(value);
  return Number.isNaN(date.valueOf()) ? 'Unavailable' : new Intl.DateTimeFormat(undefined, { dateStyle: 'medium', timeStyle }).format(date);
}
