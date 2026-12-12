import { graphql } from '$lib/hub/generated';
import type { HostingModelHubSearchQuery, ModelHubScope, ModelHubSort } from '$lib/hub/generated/graphql';
import type { Hub, HubResult } from '$lib/hub/hub';

// The search of Hugging Face that the hub makes (task L1-NEW-browse of compute-plan.md, Section 4.1.1; LIBM-004).
const SEARCH = graphql(`
  query HostingModelHubSearch($text: String!, $scope: ModelHubScope!, $sort: ModelHubSort!, $first: Int!) {
    modelHubSearch(text: $text, scope: $scope, sort: $sort, first: $first) {
      repositories {
        repository
        organisation
        approved
        featured
        formats
        downloads
        likes
        task
        baseModel
        licence
        createdAt
      }
      readAt
      organisationsLeftOut
    }
  }
`);

const SETTINGS = graphql(`
  query HostingModelHubSettings {
    featuredModelRepositories
    modelHubCommunitySearch
    libraryModels {
      name
      sourceRepositories
    }
  }
`);

const SET_COMMUNITY = graphql(`
  mutation HostingSetModelHubCommunity($on: Boolean!) {
    setModelHubCommunitySearch(on: $on)
  }
`);

const ADD = graphql(`
  mutation HostingAddLibraryModel($repository: String!, $confirmUntrusted: Boolean!) {
    addLibraryModel(repository: $repository, confirmUntrusted: $confirmUntrusted) {
      name
    }
  }
`);

export type HubSearch = HostingModelHubSearchQuery['modelHubSearch'];
export type HubRepository = HubSearch['repositories'][number];
export type { ModelHubScope, ModelHubSort };

/** What the page reads once: the featured list, the setting, and which repository each library model came from. */
export interface HubSettings {
  readonly featured: readonly string[];
  readonly community: boolean;
  /** The name of the library model of each source repository, in lower case. */
  readonly inLibrary: Readonly<Record<string, string>>;
}

/** What the Hugging Face page asks of the hub; its store and tests take this. */
export interface HubCalls {
  search(text: string, scope: ModelHubScope, sort: ModelHubSort, first: number): Promise<HubResult<HubSearch>>;
  settings(): Promise<HubResult<HubSettings>>;
  setCommunity(on: boolean): Promise<HubResult<boolean>>;
  /** Reads a repository into the library (LIBM-004); the name of the model. `untrusted`: a person confirmed an organisation off the trusted list. */
  add(repository: string, untrusted: boolean): Promise<HubResult<string>>;
}

export function hubApi(hub: Pick<Hub, 'request'>): HubCalls {
  return {
    search: async (text, scope, sort, first) => {
      const result = await hub.request(SEARCH, { text, scope, sort, first });
      return result.ok ? { ok: true, value: result.value.modelHubSearch } : result;
    },
    settings: async () => {
      const result = await hub.request(SETTINGS, {});
      if (!result.ok) return result;
      const inLibrary: Record<string, string> = {};
      for (const model of result.value.libraryModels) {
        for (const repository of model.sourceRepositories) inLibrary[repository.toLowerCase()] = model.name;
      }
      return {
        ok: true,
        value: { featured: result.value.featuredModelRepositories, community: result.value.modelHubCommunitySearch, inLibrary },
      };
    },
    setCommunity: async (on) => {
      const result = await hub.request(SET_COMMUNITY, { on });
      return result.ok ? { ok: true, value: result.value.setModelHubCommunitySearch } : result;
    },
    add: async (repository, untrusted) => {
      const result = await hub.request(ADD, { repository, confirmUntrusted: untrusted });
      return result.ok ? { ok: true, value: result.value.addLibraryModel.name } : result;
    },
  };
}
