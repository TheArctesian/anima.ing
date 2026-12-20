import { reportedOs, type AdvertisementEvidence } from '$lib/hosting/readiness/advertisement';
import { machineToolProbe } from '$lib/hosting/readiness/api';
import { refusalCode, setupBlockCode } from '$lib/hosting/readiness/observations';
import { graphql } from '$lib/hub/generated';
import type { CataloguePlanFormQuery, CataloguePlanRecipeQuery } from '$lib/hub/generated/graphql';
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
    device(id: $id) { id name os status ssh { enabled credentialStored hostKey { algorithm } } }
  }
`);

// H224: apart from the lookup, so that a Hub before `DeviceWork` (2026-12-05) still gives the plan, with no Compose guidance.
const WORK = graphql(`
  query CataloguePlanWork($id: ID!) {
    device(id: $id) { id work { onInHub } }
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

/** Apart from the recipe, so that a hub from before task H281 refuses only this read. */
const FORM = graphql(`
  query CataloguePlanForm($id: String!, $deviceId: ID!) {
    catalogueEntry(id: $id) { installForm(deviceId: $deviceId) { file backend code reason } }
  }
`);

type Recipe = NonNullable<CataloguePlanRecipeQuery['catalogueEntry']>;
export type InstallForm = NonNullable<CataloguePlanFormQuery['catalogueEntry']>['installForm'];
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
  /** What the Compose guidance of H227 reads besides the Compose list; null when the Hub refused the read of the work switch. */
  readonly guidance: Omit<AdvertisementEvidence, 'listed'> | null;
  readonly composeAdvertisement: Observation<boolean>;
  /** The Compose file that an install on the machine takes now, and why (task H281). */
  readonly installForm: Observation<InstallForm>;
  readonly publishedPortOverlap: Observation<ReturnType<typeof dockerPorts>>;
}

/** The reason of compose.yaml starts with its name; a GPU form gets its file in front. */
export function formSummary(form: InstallForm): string {
  return form.backend == null ? form.reason : `${form.file} · ${form.reason}`;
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
  return setupBlockCode({ enabled: ssh.enabled, credentialStored: ssh.credentialStored, acceptedHostKey: ssh.hostKey != null });
}

async function inventory(hub: Pick<Hub, 'request'>, id: string, ssh: Ssh, recipe: Requirements | null): Promise<Plan['publishedPortOverlap']> {
  if (recipe === null) return { state: 'unknown', readAt: null, code: 'RECIPE_SHAPE' };
  const code = blockCode(ssh);
  if (code !== null) return { state: 'unknown', readAt: null, code };
  const result = await hub.request(INVENTORY, { deviceId: id });
  return result.ok ? observed(dockerPorts(result.value.containers, recipe.publishedPorts)) : refused(result.error);
}

async function installForm(hub: Pick<Hub, 'request'>, entryId: string, deviceId: string): Promise<Plan['installForm']> {
  const result = await hub.request(FORM, { id: entryId, deviceId });
  if (!result.ok) return refused(result.error);
  const entry = result.value.catalogueEntry;
  return entry == null ? { state: 'unknown', readAt: new Date().toISOString(), code: 'NOT_FOUND' } : observed(entry.installForm);
}

async function advertisement(hub: Pick<Hub, 'request'>, id: string): Promise<Plan['composeAdvertisement']> {
  const result = await hub.request(TARGETS, {});
  return result.ok ? observed(result.value.applicationApplyTargets.some((target) => target.id === id)) : refused(result.error);
}

async function guidance(hub: Pick<Hub, 'request'>, id: string, recordOs: AdvertisementEvidence['recordOs']): Promise<Plan['guidance']> {
  const [work, tools] = await Promise.all([hub.request(WORK, { id }), machineToolProbe(hub)(id)]);
  if (!work.ok || work.value.device?.id !== id) return null;
  return { recordOs, capabilityOs: reportedOs(tools), hubWorkOff: work.value.device.work?.onInHub === false };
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
  const [publishedPortOverlap, composeAdvertisement, form, setup] = await Promise.all([
    inventory(hub, device.id, device.ssh, wanted),
    advertisement(hub, device.id),
    installForm(hub, entry.id, device.id),
    guidance(hub, device.id, device.os),
  ]);
  return { ok: true, value: {
    entryId: entry.id, entryName: entry.name, recipeRevision: entry.hostingRevision, recipeReadAt,
    imageDigests: entry.digests, bindingNames: entry.environmentVariables, requirements: wanted, defaultInstall: entry.install,
    machineId: device.id, machineName: device.name, monitoredStatus: device.status, machineRecordReadAt, guidance: setup,
    composeAdvertisement, installForm: form, publishedPortOverlap,
  } };
}
