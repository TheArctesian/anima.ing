import { describe, expect, it } from 'vitest';
import type { CatalogueOverrideProposalInput } from '$lib/hub/generated/graphql';
import type { Plan, Review, SlotValue } from './api';
import { exactPlan, preparedAnswer } from './values';

const port = (publishedPort: number): SlotValue => ({
  __typename: 'CatalogueOverridePortValue', service: 'relay', publishedPort, containerPort: 8080, protocol: 'TCP', bindScope: 'LOOPBACK_IPV4',
});
const flag = (enabled: boolean): SlotValue => ({ __typename: 'CatalogueOverrideBooleanValue', enabled });
const count = (number: number): SlotValue => ({ __typename: 'CatalogueOverrideIntegerValue', number });
const pick = (choice: string): SlotValue => ({ __typename: 'CatalogueOverrideChoiceValue', choice });

const PROPOSAL: CatalogueOverrideProposalInput = {
  entryId: 'relay', deviceId: '0190a000-0000-7000-8002-000000000012', recipeRevision: 'b'.repeat(64),
  changes: [
    { slot: 'local-port', value: { publishedPort: 41001 } },
    { slot: 'display-enabled', value: { environmentBoolean: true } },
    { slot: 'workers', value: { environmentInteger: 4 } },
    { slot: 'log-level', value: { environmentChoice: 'debug' } },
  ],
};
const setting = (slot: string, initial: SlotValue, effective: SlotValue) => ({ slot, label: slot, default: initial, effective });
const PLAN: Plan = {
  digest: 'a'.repeat(64), entryId: 'relay', entryName: 'Relay', entryVersion: '1.2', recipeRevision: 'b'.repeat(64),
  deviceId: '0190a000-0000-7000-8002-000000000012', deviceName: 'Atlas Lab', imageDigests: [`sha256:${'c'.repeat(64)}`],
  effective: [
    setting('local-port', port(8080), port(41001)),
    setting('display-enabled', flag(false), flag(true)),
    setting('workers', count(2), count(4)),
    setting('log-level', pick('info'), pick('debug')),
    setting('theme', pick('dark'), pick('dark')),
  ],
};
const effective = (slot: string, value: SlotValue): Plan['effective'] =>
  PLAN.effective.map((each) => (each.slot === slot ? { ...each, effective: value } : each));

describe('exactPlan', () => {
  it('accepts the plan whose target and effective values are the ones the proposal requested', () => {
    expect(exactPlan(PLAN, PROPOSAL)).toBe(true);
  });

  it.each<[string, Partial<Plan>]>([
    ['another entry', { entryId: 'other' }],
    ['another machine', { deviceId: '0190a000-0000-7000-8002-000000000099' }],
    ['another recipe revision', { recipeRevision: 'd'.repeat(64) }],
    ['a digest that is not a lowercase SHA-256', { digest: 'A'.repeat(64) }],
    ['another published port', { effective: effective('local-port', port(41002)) }],
    ['another switch', { effective: effective('display-enabled', flag(false)) }],
    ['another number', { effective: effective('workers', count(5)) }],
    ['another choice', { effective: effective('log-level', pick('info')) }],
    ['the same number in a different kind', { effective: effective('workers', port(4)) }],
    ['no setting for a requested slot', { effective: PLAN.effective.filter((each) => each.slot !== 'log-level') }],
  ])('refuses a plan with %s', (_, change) => {
    expect(exactPlan({ ...PLAN, ...change }, PROPOSAL)).toBe(false);
  });

  it('refuses a requested value that only a different slot has', () => {
    const requested = { ...PROPOSAL, changes: [{ slot: 'theme', value: { environmentChoice: 'debug' } }] };
    expect(exactPlan(PLAN, requested)).toBe(false);
  });
});

describe('preparedAnswer', () => {
  const REQUEST = '0190a000-0000-7000-8002-000000000011';
  const RECEIPT: Review = {
    id: REQUEST, revision: 1, expiresAt: '2026-12-19T12:10:00.000Z', state: 'PENDING_REVIEW', blocker: 'OPERATOR_APPROVAL_REQUIRED',
    reviewPath: `/hosting/catalogue/overrides/${REQUEST}`, applicationId: '0190a000-0000-7000-8002-000000000014', plan: PLAN,
    admission: { state: 'NOT_CHECKED', reason: null, readAt: null, expiresAt: null }, jobId: null, jobState: null, outcome: null, health: null,
  };
  const REVIEWED = { plan: PLAN, proposal: PROPOSAL };

  it('gives a receipt for the reviewed plan as the prepared request', () => {
    expect(preparedAnswer(RECEIPT, REVIEWED)).toEqual({ kind: 'matching', request: RECEIPT });
  });

  it('treats a missing answer as lost, so that the same key can be sent again', () => {
    expect(preparedAnswer(null, REVIEWED)).toEqual({ kind: 'lost' });
  });

  it.each<[string, Partial<Review>]>([
    ['another effective value', { plan: { ...PLAN, effective: effective('local-port', port(41002)) } }],
    ['another machine', { plan: { ...PLAN, deviceId: '0190a000-0000-7000-8002-000000000099' } }],
    ['another plan digest', { plan: { ...PLAN, digest: 'e'.repeat(64) } }],
    ['the review path of another request', { reviewPath: '/hosting/catalogue/overrides/0190a000-0000-7000-8002-000000000099' }],
  ])('treats a receipt with %s as changed, so that the operator previews again for a new key', (_, change) => {
    expect(preparedAnswer({ ...RECEIPT, ...change }, REVIEWED)).toEqual({ kind: 'changed' });
  });
});
