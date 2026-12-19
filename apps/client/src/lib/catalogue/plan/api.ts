import type { Machine } from '$lib/hosting/api';
import { refusalCode } from '$lib/hosting/readiness/observations';
import { graphql } from '$lib/hub/generated';
import type { CataloguePlanRecipeQuery } from '$lib/hub/generated/graphql';
import type { Hub, HubError, HubResult } from '$lib/hub/hub';
import { dockerPorts, requirements, type Requirements } from './requirements';

const RECIPE = graphql(`
  query CataloguePlanRecipe($id: String!) {
    catalogueEntry(id: $id) {
      id name hostingRevision digests environmentVariables composeFile
      install { refusal reason needsOpenToNetwork }
    }
  }
`);

const DEVICE = graphql(`
  query CataloguePlanMachine($id: ID!) {
    device(id: $id) { id name os status ssh { enabled credentialStored hostKey { algorithm } } work { onAtMachine onInHub heldOffUntil } }
  }
`);

const INVENTORY = graphql(`
  query CataloguePlanInventory($deviceId: ID!) {
    containers(deviceId: $deviceId) { name ports }
  }
`);

const TARGETS = graphql(`
  query CataloguePlanTargets { applicationApplyTargets { id } }
`);

type Recipe = NonNullable<CataloguePlanRecipeQuery['catalogueEntry']>;
type Observation<T> =
  | { readonly state: 'observed'; readonly readAt: string; readonly value: T }
  | { readonly state: 'unknown'; readonly readAt: string | null; readonly code: string }
  | { readonly state: 'refused'; readonly readAt: string; readonly code: string };

export interface Plan {
  readonly entryId: string;
  readonly entryName: string;
  readonly recipeRevision: string;
  readonly recipeReadAt: string;
  readonly imageDigests: readonly string[];
  readonly bindingNames: readonly string[];
  readonly requirements: Requirements | null;
  readonly defaultInstall: Recipe['install'];
  readonly machineId: string;
  readonly machineName: string;
  readonly monitoredStatus: string;
  readonly machineRecordReadAt: string;
  /** The operating system of the Hub's device record (H227). */
  readonly os: Machine['os'];
  /** The work switches of this machine; null when the machine never claimed and the Hub switch was never set. */
  readonly work: Machine['work'];
  readonly composeAdvertisement: Observation<boolean>;
  readonly publishedPortOverlap: Observation<ReturnType<typeof dockerPorts>>;
}

function refused(error: HubError): Observation<never> {
  const code = refusalCode(error);
  const readAt = new Date().toISOString();
  return { state: code === 'FORBIDDEN' || code === 'UNAUTHENTICATED' ? 'refused' : 'unknown', readAt, code };
}

function observed<T>(value: T): Observation<T> {
  return { state: 'observed', readAt: new Date().toISOString(), value };
}

function absent(message: string): HubResult<never> {
  return { ok: false, error: { code: 'NOT_FOUND', message } };
}

interface Ssh {
  readonly enabled: boolean;
  readonly credentialStored: boolean;
  readonly hostKey?: unknown;
}

function blockCode(ssh: Ssh): string | null {
  if (!ssh.enabled) return 'SSH_DISABLED';
  if (!ssh.credentialStored) return 'SSH_CREDENTIAL_MISSING';
  if (ssh.hostKey == null) return 'SSH_HOST_KEY_NOT_ACCEPTED';
  return null;
}

async function inventory(hub: Pick<Hub, 'request'>, id: string, ssh: Ssh, recipe: Requirements | null): Promise<Plan['publishedPortOverlap']> {
  if (recipe === null) return { state: 'unknown', readAt: null, code: 'RECIPE_SHAPE' };
  const code = blockCode(ssh);
  if (code !== null) return { state: 'unknown', readAt: null, code };
  const result = await hub.request(INVENTORY, { deviceId: id });
  return result.ok ? observed(dockerPorts(result.value.containers, recipe.publishedPorts)) : refused(result.error);
}

async function advertisement(hub: Pick<Hub, 'request'>, id: string): Promise<Plan['composeAdvertisement']> {
  const result = await hub.request(TARGETS, {});
  return result.ok ? observed(result.value.applicationApplyTargets.some((target) => target.id === id)) : refused(result.error);
}

/** Refresh independent observations for this exact recipe and machine. Never queues work. */
export async function readPlan(hub: Pick<Hub, 'request'>, entryId: string, deviceId: string): Promise<HubResult<Plan>> {
  const recipe = await hub.request(RECIPE, { id: entryId });
  if (!recipe.ok) return recipe;
  const entry = recipe.value.catalogueEntry;
  if (entry?.id !== entryId) return absent('That Catalogue entry is unavailable.');
  const recipeReadAt = new Date().toISOString();
  const wanted = requirements(entry.composeFile);
  const machine = await hub.request(DEVICE, { id: deviceId });
  if (!machine.ok) return machine;
  const machineRecordReadAt = new Date().toISOString();
  const device = machine.value.device;
  if (device?.id !== deviceId) return absent('No machine matches this target.');
  const [publishedPortOverlap, composeAdvertisement] = await Promise.all([
    inventory(hub, device.id, device.ssh, wanted),
    advertisement(hub, device.id),
  ]);
  return { ok: true, value: {
    entryId: entry.id, entryName: entry.name, recipeRevision: entry.hostingRevision, recipeReadAt,
    imageDigests: entry.digests, bindingNames: entry.environmentVariables, requirements: wanted, defaultInstall: entry.install,
    machineId: device.id, machineName: device.name, monitoredStatus: device.status, machineRecordReadAt, os: device.os, work: device.work ?? null,
    composeAdvertisement, publishedPortOverlap,
  } };
}
