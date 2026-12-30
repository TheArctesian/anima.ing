// @vitest-environment jsdom

import { buildSchema, getOperationAST, GraphQLError, graphqlSync, Kind, parse, visit, type OperationDefinitionNode } from 'graphql';
import { flushSync, mount, unmount } from 'svelte';
import { expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import { createRequestHub, NO_HUB_ADDRESS, UNREACHABLE } from '$lib/hub/hub';
import schemaText from '../../../../../../contracts/schema.graphql?raw';
import fixture from '../../../../../../crates/anima-cli/tests/it/catalogue/plan.json';
import { RecipeReview } from './review.svelte';
import { catalogueApi } from '../api';
import CatalogueView from '../CatalogueView.svelte';
import CataloguePlan from './CataloguePlan.svelte';
import { ENTRIES } from '../fixtures/entries';
import type { CatalogueMachine } from '../runs';
import { CatalogueStore } from '../store.svelte';

const entry = { ...ENTRIES[3], ...fixture.recipe };
const machines: readonly CatalogueMachine[] = [fixture.machine, fixture.refused].map((machine) => ({
  id: machine.id, name: machine.name, state: machine.status, status: 'ready', problem: '', containers: [],
}));

function assertBinding(name: string, operation: OperationDefinitionNode | null | undefined): void {
  const expectedArgs: Readonly<Record<string, string>> = {
    CatalogueOverrideDiscovery: 'id',
    CataloguePlanRecipe: 'id',
    CataloguePlanForm: 'id',
    CataloguePlanMachine: 'id',
    CataloguePlanInventory: 'deviceId',
  };
  const expected = expectedArgs[name];
  if (expected !== undefined) {
    const [root] = operation?.selectionSet.selections ?? [];
    const [argument] = root?.kind === Kind.FIELD ? (root.arguments ?? []) : [];
    expect(argument?.name.value).toBe(expected);
    expect(argument?.value.kind === Kind.VARIABLE ? argument.value.name.value : null).toBe(expected);
  }
}

/** H281: the plan of Atlas names the GPU form; the hub refuses the form of Birch. */
function installForm({ deviceId }: { deviceId: string }): typeof fixture.form {
  if (deviceId === fixture.refused.id) {
    throw new GraphQLError('Synthetic refusal.', { extensions: { code: 'FORBIDDEN' } });
  }
  expect(deviceId).toBe(fixture.machine.id);
  return fixture.form;
}

function syntheticHub(change: Readonly<Record<string, unknown>> = {}) {
  const schema = buildSchema(schemaText);
  const seen: [string, Record<string, unknown>][] = [];
  const fetch: typeof globalThis.fetch = (_request, init) => {
    if (typeof init?.body !== 'string') throw new Error('Expected a GraphQL request body.');
    const wire = JSON.parse(init.body) as { query: string; variables: Record<string, unknown> };
    const document = parse(wire.query);
    const operation = getOperationAST(document);
    expect(operation?.operation).toBe('query');
    const name = operation?.name?.value ?? '';
    seen.push([name, wire.variables]);
    assertBinding(name, operation);
    const rootValue = {
      catalogueEntries: () => [entry],
      catalogueEntry: ({ id }: { id: string }) => id === entry.id ? { ...entry, overrideSlots: [], installForm } : null,
      device: ({ id }: { id: string }) => [fixture.machine, fixture.refused].find((machine) => machine.id === id) ?? null,
      containers: ({ deviceId }: { deviceId: string }) => {
        const fields: string[] = [];
        visit(document, { Field({ name: field }) { fields.push(field.value); } });
        expect(fields).toEqual(['containers', 'name', 'ports']);
        if (deviceId === fixture.refused.id) {
          throw new GraphQLError('Synthetic refusal.', { extensions: { code: 'FORBIDDEN' } });
        }
        expect(deviceId).toBe(fixture.machine.id);
        return fixture.containers;
      },
      applicationApplyTargets: () => [fixture.machine],
      capabilities: () => [],
      ...change,
    };
    return Promise.resolve(Response.json(graphqlSync({ schema, source: wire.query, variableValues: wire.variables, rootValue })));
  };
  return { hub: createRequestHub({ address: NO_HUB_ADDRESS, token: () => Promise.resolve('synthetic-browser'), fetch }), seen };
}

function choose(select: HTMLSelectElement, id: string): void {
  select.value = id;
  select.dispatchEvent(new Event('change', { bubbles: true }));
  flushSync();
}

function button(parent: ParentNode, name: string): HTMLButtonElement {
  const found = [...parent.querySelectorAll('button')].find((each) => each.textContent.trim().startsWith(name));
  if (found === undefined) throw new Error(`Expected ${name} button.`);
  return found;
}

function requests(device: string): [string, Record<string, unknown>][] {
  return [
    ['CataloguePlanRecipe', { id: entry.id }],
    ['CataloguePlanMachine', { id: device }],
    ['CataloguePlanInventory', { deviceId: device }],
    ['CataloguePlanTargets', {}],
    ['CataloguePlanForm', { id: entry.id, deviceId: device }],
    ['CataloguePlanWork', { id: device }],
    ['HostingMachineTools', {}],
  ];
}

it('H73: the selected recipe and machine read observed ports separately from Install', async () => {
  installAnimations();
  const { hub, seen } = syntheticHub();
  const store = new CatalogueStore(catalogueApi(hub));
  const view = mount(CatalogueView, { target: document.body, props: { store, machines } });
  try {
    await store.open();
    store.select(entry.id);
    flushSync();
    const plan = document.querySelector('section[aria-label="Target plan"]');
    const select = plan?.querySelector('select');
    if (plan === null || select == null) throw new Error('Target plan and machine choice must be visible.');
    const read = button(plan, 'Read plan');
    expect(read.getAttribute('aria-disabled')).toBe('true');
    expect(seen).toEqual([['CatalogueEntries', {}], ['CatalogueHardware', {}]]);

    choose(select, fixture.machine.id);
    expect(button(document, 'Install on Atlas').getAttribute('aria-disabled')).toBe('true');
    read.click();
    await vi.waitFor(() => {
      flushSync();
      expect(plan.textContent).toContain('8081/tcp is reported by reader');
    });
    expect(plan.textContent).not.toContain('5353/udp is reported');
    expect(plan.textContent).toContain(entry.hostingRevision);
    expect(plan.textContent).toContain('Recently advertised');
    expect(plan.textContent).toContain('Requires an exact listed image digest');
    expect(plan.textContent).toContain('Required · machine setting unchecked');
    expect(plan.textContent).toContain(`compose.cuda.yaml · ${fixture.form.reason}`);
    expect(plan.textContent).not.toContain('synthetic-bind-canary');
    expect(plan.querySelectorAll('time')).toHaveLength(4);
    expect(seen.slice(2)).toEqual([['CatalogueOverrideDiscovery', { id: entry.id }], ...requests(fixture.machine.id)]);
    expect(document.querySelector('a[href*="catalogue/settings"]')).toBeNull();

    choose(select, fixture.refused.id);
    expect(plan.textContent).not.toContain('8081/tcp is reported by reader');
    expect(button(document, 'Install on Birch').getAttribute('aria-disabled')).toBe('true');
    button(plan, 'Read plan').click();
    await vi.waitFor(() => {
      flushSync();
      expect(plan.textContent).toContain('Read refused');
    });
    expect(plan.textContent).toContain('FORBIDDEN');
    expect(plan.textContent).not.toContain('No matching Docker-published port');
    expect(seen.slice(3 + requests('').length)).toEqual(requests(fixture.refused.id));
    expect(plan.textContent).not.toContain(fixture.form.reason);
  } finally {
    await unmount(view);
  }
});

it('H164 ignores a late plan after changing machines and returning to the first', async () => {
  const review = new RecipeReview(entry.id, undefined);
  const load = vi.fn(async () => ({ ok: false as const, error: UNREACHABLE }));
  review.choice = fixture.machine.id;
  const first = review.refresh(fixture.machine.id, load);
  const wrong = review.refresh(fixture.refused.id, load);
  expect(load).toHaveBeenCalledTimes(1);
  review.choice = fixture.refused.id;
  review.choice = fixture.machine.id;
  await Promise.all([first, wrong]);
  expect(review.read).toBeNull();
  await review.refresh(fixture.machine.id, load);
  expect(review.read?.result).toEqual({ ok: false, error: UNREACHABLE });
});

interface Device { readonly id: string; readonly name: string }

/** The next-step lines of the Target plan of one machine, each with the place of its link, after one read. */
async function planSteps(hub: ReturnType<typeof syntheticHub>['hub'], machine: Device): Promise<(string | null)[][]> {
  const review = new RecipeReview(entry.id, machine.id);
  const view = mount(CataloguePlan, { target: document.body, props: { review, machines, fixed: machine, load: catalogueApi(hub).plan } });
  try {
    button(document, 'Read plan').click();
    await vi.waitFor(() => {
      flushSync();
      expect(document.body.textContent).toContain('Compose advertisement');
    });
    return [...document.querySelectorAll('.next')].map((line) => [line.textContent.trim(), line.querySelector('a')?.getAttribute('href') ?? null]);
  } finally {
    await unmount(view);
  }
}

const OWNER_STEP = ['Machine owner · Check Hosting and the applications program on this machine.', null];
const HOSTING_LIMIT = ['Hosting takes container work only from Linux machines and Macs now.', null];

it('H224: each plan refusal that a setup step corrects links to that step of the same machine, and no other', async () => {
  const ssh = { enabled: true, credentialStored: true, hostKey: { algorithm: 'ssh-ed25519' } };
  const cedar = { ...fixture.refused, id: 'cafecafe-0000-4000-8000-000000000011', name: 'Cedar', ssh: { ...ssh, credentialStored: false } };
  const dock = { ...fixture.refused, id: 'cafecafe-0000-4000-8000-000000000012', name: 'Dock', ssh, work: { onAtMachine: true, onInHub: false, heldOffUntil: null } };
  const devices = [cedar, dock, fixture.refused];
  const { hub } = syntheticHub({
    device: ({ id }: { id: string }) => devices.find((machine) => machine.id === id) ?? null,
    containers: ({ deviceId }: { deviceId: string }) => {
      const code = deviceId === dock.id ? 'CONFLICT' : 'FORBIDDEN';
      throw new GraphQLError('Synthetic refusal.', { extensions: { code } });
    },
    applicationApplyTargets: () => [cedar],
  });
  expect(await planSteps(hub, cedar)).toEqual([['Hub operator · Open SSH settings', `/devices/${cedar.id}?tab=settings&section=ssh`]]);
  expect(await planSteps(hub, dock)).toEqual([
    ['Hub operator · Open device connection check, then ask the machine owner to verify Docker access.', `/devices/${dock.id}?tab=settings&section=test`],
    ['The Hub lists no advertisement while its work setting for this device is off.', null],
    ["Hub operator · Review device work settings. The Hub's work setting does not hold back a stop of one container.", `/devices/${dock.id}#overview-work`],
  ]);
  expect(await planSteps(hub, fixture.refused)).toEqual([OWNER_STEP]);
});

it('H224, H227: the Compose step of the Target plan follows the operating system that readiness knows for the machine', async () => {
  const id = (end: number) => `cafecafe-0000-4000-8000-0000000000${String(end)}`;
  const windows = { ...fixture.refused, id: id(21), name: 'Elm', os: 'WINDOWS' };
  const other = { ...fixture.refused, id: id(22), name: 'Oak', os: 'OTHER' };
  const reported = { ...fixture.refused, id: id(23), name: 'Pine', os: 'OTHER' };
  const devices = [windows, other, reported];
  const { hub } = syntheticHub({
    device: ({ id: wanted }: { id: string }) => devices.find((machine) => machine.id === wanted) ?? null,
    capabilities: () => [{ device: reported, foundAt: '2026-12-19T08:00:00Z', os: 'windows', tools: [] }],
  });
  expect(await planSteps(hub, windows)).toEqual([HOSTING_LIMIT]);
  expect(await planSteps(hub, other)).toEqual([OWNER_STEP, HOSTING_LIMIT]);
  expect(await planSteps(hub, reported)).toEqual([HOSTING_LIMIT]);
});

it('H224: a Hub that refuses the read of the work switch still gives the Target plan, with no Compose guidance', async () => {
  const older = { ...fixture.refused, work: () => { throw new GraphQLError('Cannot query field "work" on type "Device".'); } };
  const { hub } = syntheticHub({ device: ({ id }: { id: string }) => (id === older.id ? older : null) });
  expect(await planSteps(hub, older)).toEqual([]);
});

it('H324: a hub without sign-in guidance still supplies the full recipe and its install restrictions', async () => {
  const seen: string[] = [];
  const schema = buildSchema(schemaText.replace('signIn: CatalogueSignIn', 'unused: CatalogueSignIn'));
  const fetch: typeof globalThis.fetch = (_request, init) => {
    if (typeof init?.body !== 'string') throw new Error('Expected a GraphQL request body.');
    const { query } = JSON.parse(init.body) as { query: string };
    const operation = getOperationAST(parse(query));
    seen.push(operation?.operation ?? '');
    const answer = graphqlSync({ schema, source: query, rootValue: { catalogueEntries: ENTRIES } });
    // The Rust hub reports this GraphQL validation error in async-graphql's wording.
    if (answer.errors?.[0]?.message.includes('Cannot query field "signIn"') === true) {
      return Promise.resolve(Response.json({ errors: [{ message: 'Unknown field "signIn" on type "CatalogueEntry".' }] }));
    }
    return Promise.resolve(Response.json(answer));
  };
  const hub = createRequestHub({ address: NO_HUB_ADDRESS, token: () => Promise.resolve(null), fetch });
  expect(await catalogueApi(hub).entries()).toEqual({ ok: true, value: ENTRIES.map((recipe) => ({ ...recipe, signIn: null })) });
  expect(seen).toEqual(['query', 'query']);
});

it('H324: refusal to read the catalogue reaches the caller without a second request', async () => {
  const { hub, seen } = syntheticHub({
    catalogueEntries: () => { throw new GraphQLError('Access denied.', { extensions: { code: 'FORBIDDEN' } }); },
  });
  expect(await catalogueApi(hub).entries()).toMatchObject({ ok: false, error: { code: 'FORBIDDEN' } });
  expect(seen).toEqual([['CatalogueEntries', {}]]);
});
