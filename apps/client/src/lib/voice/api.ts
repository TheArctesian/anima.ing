import { currentComputerHost, currentComputerId } from '$lib/devices/atlas/current-computer';
import { devicesApi } from '$lib/devices/client';
import { graphql } from '$lib/hub/generated';
import type { Hub, HubResult } from '$lib/hub/hub';
import { copiesApi, type CopyCalls, type ModelCopy } from '$lib/model-copies/api';
import { hubApi } from '$lib/model-hub/api';
import { SPEECH_SOURCE } from './voice';

const SPEECH_VARIANTS = graphql(`
  query VoiceSpeechVariants {
    libraryModels {
      variants {
        address
        sourceRepository
      }
    }
  }
`);

/** This Mac on the hub: its device, null when the hub does not know it, and its copy of the speech model. */
export interface SpeechHere {
  readonly device: string | null;
  readonly copy: ModelCopy | null;
}

export interface SpeechModel {
  find(): Promise<HubResult<SpeechHere>>;
  /** Adds the model to the library when it is not there, then asks this Mac to download it. */
  download(device: string): Promise<HubResult<ModelCopy>>;
  remove(copy: string): Promise<HubResult<unknown>>;
}

export interface SpeechParts {
  /** The device of this Mac, or null when the hub does not know it. */
  readonly here: () => Promise<HubResult<string | null>>;
  readonly copies: Pick<CopyCalls, 'list' | 'pull' | 'remove'>;
  /** The address name:tag of the speech model in the library, or null. */
  readonly variant: () => Promise<HubResult<string | null>>;
  readonly add: () => Promise<HubResult<unknown>>;
}

const MISSING = { ok: false, error: { code: 'NOT_FOUND', message: 'The hub did not find the speech model in its library.' } } as const;

export function speechModelOf({ here, copies, variant, add }: SpeechParts): SpeechModel {
  return {
    find: async () => {
      const found = await here();
      if (!found.ok) return found;
      const device = found.value;
      if (device === null) return { ok: true, value: { device, copy: null } };
      const list = await copies.list();
      if (!list.ok) return list;
      const copy = list.value.find(({ place, repository }) => place.id === device && repository === SPEECH_SOURCE) ?? null;
      return { ok: true, value: { device, copy } };
    },
    download: async (device) => {
      let found = await variant();
      if (found.ok && found.value === null) {
        const added = await add();
        if (!added.ok) return added;
        found = await variant();
      }
      if (!found.ok) return found;
      return found.value === null ? MISSING : copies.pull(device, found.value);
    },
    remove: (copy) => copies.remove(copy),
  };
}

/** Kept after the first answer: the read of the VPN address starts a program (DEF-005), and the page asks every two seconds. */
function deviceOfThisMac(hub: Hub): SpeechParts['here'] {
  let known: string | null = null;
  return async () => {
    if (known !== null) return { ok: true, value: known };
    const host = await currentComputerHost(hub);
    if (host === null) return { ok: true, value: null };
    const devices = await devicesApi(hub).deviceHosts();
    if (!devices.ok) return devices;
    known = currentComputerId(devices.value, host);
    return { ok: true, value: known };
  };
}

export function speechModel(hub: Hub): SpeechModel {
  return speechModelOf({
    here: deviceOfThisMac(hub),
    copies: copiesApi(hub),
    variant: async () => {
      const result = await hub.request(SPEECH_VARIANTS, {});
      if (!result.ok) return result;
      const variants = result.value.libraryModels.flatMap((model) => model.variants);
      return { ok: true, value: variants.find(({ sourceRepository }) => sourceRepository === SPEECH_SOURCE)?.address ?? null };
    },
    // The person read the source, the size and the licence beside the button that they chose (LIBM-003, VOC-022).
    add: () => hubApi(hub).add(SPEECH_SOURCE, true),
  });
}
