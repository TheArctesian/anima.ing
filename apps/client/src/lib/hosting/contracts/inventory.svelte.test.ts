// @vitest-environment jsdom
// H63 and H78: the Applications inventory against the same fixture used by the CLI and MCP.

import { buildSchema, getOperationAST, GraphQLError, graphqlSync, Kind, parse, visit } from 'graphql';
import { flushSync, mount, unmount } from 'svelte';
import { expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import { createRequestHub, NO_HUB_ADDRESS } from '$lib/hub/hub';
import schemaText from '../../../../../../contracts/schema.graphql?raw';
import scenario from '../../../../../../crates/anima-cli/tests/it/containers/hosting.json';
import { hostingApi } from '../api';
import HostingList from '../HostingList.svelte';
import { HostingStore } from '../store.svelte';

const operator = 'synthetic-operator-login';

function deviceNode(device: typeof scenario.readable) {
  return { node: { ...device, kind: 'server', tags: [], host: 'linux.example', os: 'LINUX', status: 'UP', metricsSource: 'DAEMON', metricsStale: false, readings: null, ssh: { enabled: true, credentialStored: true, hostKey: null } } };
}

const detail = {
  ...scenario.container, imageId: 'sha256:' + scenario.container.id, command: [scenario.canary],
  workingDir: '/', user: '', restartPolicy: 'no', exitCode: 0, restartCount: 0,
  failingStreak: 0, mounts: [], networks: [], labels: [], environmentNames: [], processes: [],
};

function assertInventorySelection(query: string) {
  const document = parse(query);
  const fields = getOperationAST(document)?.selectionSet.selections;
  expect(fields?.map((field) => field.kind === Kind.FIELD ? field.name.value : field.kind)).toEqual(['containers']);
  const names = new Set<string>();
  visit(document, { Field({ name }) { names.add(name.value); } });
  for (const visible of ['id', 'managedApplicationId', 'state', 'actionsAvailable']) expect(names.has(visible)).toBe(true);
  for (const sensitive of ['containerDetail', 'containerLog', 'command', 'credential', 'environmentValues', 'labels']) expect(names.has(sensitive)).toBe(false);
}

function assertApplySelection(query: string) {
  const document = parse(query);
  const names = new Set<string>();
  visit(document, { Field({ name }) { names.add(name.value); } });
  expect([...names].toSorted()).toEqual([
    'applicationApplies', 'applicationId', 'deviceId', 'health', 'id', 'reason', 'state',
  ]);
}

function fixtureHub(extra: unknown[] = []) {
  const schema = buildSchema(schemaText);
  const startup = [['devices'], ['containers'], ['containers']];
  if (schema.getQueryType()?.getFields()['applicationApplies'] !== undefined) {
    // H58 reads recent apply metadata only for machines whose inventory answered.
    startup.push(['applicationApplies']);
  }
  const operations: string[][] = [];
  const inventories: string[] = [];
  const details: { deviceId: string; containerId: string }[] = [];
  const fetch: typeof globalThis.fetch = (_request, init) => {
    const body = init?.body;
    if (typeof body !== 'string') throw new Error('expected a GraphQL request');
    const wire = JSON.parse(body) as { query: string; variables: Record<string, unknown> };
    const token = new Headers(init?.headers).get('Authorization');
    const fields = getOperationAST(parse(wire.query))?.selectionSet.selections ?? [];
    operations.push(fields.map((field) => field.kind === Kind.FIELD ? field.name.value : field.kind));
    const rootValue = {
      devices: () => ({
        pageInfo: { hasNextPage: false, endCursor: null },
        edges: [...extra, deviceNode(scenario.readable), deviceNode(scenario.denied), {
          node: { ...deviceNode(scenario.readable).node, id: 'phone', kind: 'phone', host: 'fd41:4e49:4d41::2', os: 'ANDROID',
            ssh: { enabled: false, credentialStored: false, hostKey: null } },
        }],
      }),
      containers: ({ deviceId }: { deviceId: string }) => {
        assertInventorySelection(wire.query);
        inventories.push(deviceId);
        if (deviceId === scenario.denied.id) {
          throw new GraphQLError(scenario.refusal.message, { extensions: { code: scenario.refusal.code } });
        }
        expect(deviceId).toBe(scenario.readable.id);
        return [scenario.container];
      },
      applicationApplies: ({ deviceId }: { deviceId: string }) => {
        expect(deviceId).toBe(scenario.readable.id);
        assertApplySelection(wire.query);
        return [];
      },
      containerDetail: ({ deviceId, containerId }: { deviceId: string; containerId: string }) => {
        expect(token).toBe(`Bearer ${operator}`);
        details.push({ deviceId, containerId });
        return detail;
      },
    };
    return Promise.resolve(Response.json(graphqlSync({ schema, source: wire.query, variableValues: wire.variables, rootValue })));
  };
  const hub = createRequestHub({ address: NO_HUB_ADDRESS, token: () => Promise.resolve(operator), fetch });
  return { hub, startup, operations, inventories, details };
}

it('H63 inventory preserves the machine refusal and reads protected detail only for the selected target', async () => {
  installAnimations();
  const { hub, startup, operations, inventories, details } = fixtureHub();
  const store = new HostingStore(hostingApi(hub));
  store.view = 'containers';
  const list = mount(HostingList, { target: document.body, props: { store } });
  try {
    await store.load();
    flushSync();
    expect(store.status, store.problem).toBe('ready');
    expect(operations).toEqual(startup);
    expect(inventories.toSorted()).toEqual([scenario.readable.id, scenario.denied.id].toSorted());
    expect(document.body.textContent).toContain(scenario.refusal.message);
    expect(document.body.textContent).toContain(scenario.container.name);
    expect(store.places.find((place) => place.id === scenario.readable.id)?.containers[0]).toMatchObject({
      id: scenario.container.id,
      managedApplicationId: scenario.container.managedApplicationId,
      state: scenario.container.state,
    });
    expect(document.body.textContent).not.toContain(scenario.canary);
    expect(details).toEqual([]);
    expect(document.querySelector(`button[aria-label="Actions for ${scenario.container.name}"]`)).not.toBeNull();

    const inspect = document.querySelector<HTMLButtonElement>(`button[aria-label="Details of ${scenario.container.name}"]`);
    if (inspect === null) throw new Error('the inventory row must offer Details');
    inspect.click();
    await vi.waitFor(() => {
      flushSync();
      expect(operations).toEqual([...startup, ['containerDetail']]);
      expect(details).toEqual([{ deviceId: scenario.readable.id, containerId: scenario.container.id }]);
      expect(document.body.textContent).toContain(scenario.canary);
    });
  } finally {
    await unmount(list);
    document.body.replaceChildren();
  }
});

it('M6-4: Android appears in Machines without entering Docker inventory', async () => {
  const calls = hostingApi(fixtureHub().hub);
  const fleet = await calls.machines(true);
  if (!fleet.ok) throw new Error(fleet.error.message);
  expect(fleet.value.filter((machine) => machine.androidNode).map((machine) => machine.id)).toEqual(['phone']);
  const inventory = await calls.machines(false, true);
  if (!inventory.ok) throw new Error(inventory.error.message);
  expect(inventory.value.find((machine) => machine.androidNode)?.linkAddress).toBe('fd41:4e49:4d41::2');
  const docker = await calls.machines();
  if (!docker.ok) throw new Error(docker.error.message);
  expect(docker.value.some((machine) => machine.id === 'phone')).toBe(false);
});

it('M6-7: only local server enrollments expose iOS jobs and never Docker', async () => {
  const node = { ...deviceNode(scenario.readable).node, os: 'IPADOS', kind: 'local-server', ssh: { enabled: false, credentialStored: false, hostKey: null } };
  const calls = hostingApi(fixtureHub([
    { node: { ...node, id: 'tablet', host: 'fd00::5' } },
    { node: { ...node, id: 'iphone', os: 'OTHER', tags: ['ios'], host: 'fd00::6' } },
    { node: { ...node, id: 'ordinary', kind: 'workstation' } },
    { node: { ...node, id: 'ordinary2', os: 'ANDROID', kind: 'workstation' } },
  ]).hub);
  for (const diagnose of [true, false]) {
    const fleet = await calls.machines(diagnose, true);
    if (!fleet.ok) throw new Error(fleet.error.message);
    expect(fleet.value.filter((row) => row.iosNode).map((row) => row.id)).toEqual(['tablet', 'iphone']);
    expect(fleet.value.some((row) => row.id.startsWith('ordinary'))).toBe(false);
  }
  const docker = await calls.machines();
  if (!docker.ok) throw new Error(docker.error.message);
  expect(docker.value.some((row) => row.iosNode)).toBe(false);
});
