import { graphql } from '$lib/hub/generated';
import type { ProjectBrowse } from '$lib/hub/generated/graphql';
export type { ProjectBrowse } from '$lib/hub/generated/graphql';
import type { Hub, HubResult } from '$lib/hub/hub';

// The fragments are only read by codegen, which inlines them into the documents that spread them.
void graphql(`
  fragment ResourceFields on ProjectResource {
    id
    kind
    state
    foundAt
    confirmedAt
    evidence {
      sign
      path
    }
  }
`);

void graphql(`
  fragment ProjectFields on Project {
    id
    slug
    name
    subjectKey
    syncedAt
    repositories {
      id
      fullName
      url
      defaultBranch
      private
      archived
      fork
      description
      leftOut
      gone
      primaryLanguage
      stars
      sizeKib
      lastCommitAt
      commitCount
      createdAt
    }
    resources {
      ...ResourceFields
    }
  }
`);

// Apart from ProjectFields, so that a hub older than PRO-074 still lists the projects without their images.
void graphql(`
  fragment PreviewSizes on Project {
    repositories {
      id
      preview {
        mediaType
        byteSize
      }
    }
  }
`);

const PROJECTS = graphql(`
  query Projects($leftOut: Boolean!, $first: Int!, $after: String, $browse: ProjectBrowse) {
    projects(leftOut: $leftOut, first: $first, after: $after, browse: $browse) {
      languages
      edges {
        node {
          ...ProjectFields
          ...PreviewSizes
        }
      }
      pageInfo {
        hasNextPage
        endCursor
      }
    }
  }
`);

const PROJECTS_PLAIN = graphql(`
  query ProjectsPlain($leftOut: Boolean!, $first: Int!, $after: String, $browse: ProjectBrowse) {
    projects(leftOut: $leftOut, first: $first, after: $after, browse: $browse) {
      languages
      edges {
        node {
          ...ProjectFields
        }
      }
      pageInfo {
        hasNextPage
        endCursor
      }
    }
  }
`);

const PROJECT = graphql(`
  query Project($slug: String!) {
    project(slug: $slug) {
      ...ProjectFields
      ...PreviewSizes
    }
  }
`);

const PROJECT_PLAIN = graphql(`
  query ProjectPlain($slug: String!) {
    project(slug: $slug) {
      ...ProjectFields
    }
  }
`);

// The image only for one project at a time: the list asks only whether a repository has one (PRO-074).
const PREVIEW = graphql(`
  query ProjectPreview($slug: String!) {
    project(slug: $slug) {
      id
      repositories {
        id
        preview {
          mediaType
          data
        }
      }
    }
  }
`);

const LEAVE_OUT = graphql(`
  mutation LeaveOutRepository($id: ID!) {
    leaveOutRepository(id: $id) {
      ...ProjectFields
      ...PreviewSizes
    }
  }
`);

const LEAVE_OUT_PLAIN = graphql(`
  mutation LeaveOutRepositoryPlain($id: ID!) {
    leaveOutRepository(id: $id) {
      ...ProjectFields
    }
  }
`);

const RESTORE = graphql(`
  mutation RestoreRepository($id: ID!) {
    restoreRepository(id: $id) {
      ...ProjectFields
      ...PreviewSizes
    }
  }
`);

const RESTORE_PLAIN = graphql(`
  mutation RestoreRepositoryPlain($id: ID!) {
    restoreRepository(id: $id) {
      ...ProjectFields
    }
  }
`);

const CONFIRM = graphql(`
  mutation ConfirmProjectResource($id: ID!) {
    confirmProjectResource(id: $id) {
      ...ResourceFields
    }
  }
`);

export type ResourceKind = 'CLOUDFLARE' | 'VERCEL' | 'SERVER' | 'DESKTOP_APPLICATION';
export type ResourceState = 'FOUND_IN_REPOSITORY' | 'CONFIRMED';
export type RepositorySign = 'WRANGLER_CONFIG' | 'VERCEL_JSON' | 'VERCEL_DEPLOYMENT' | 'DOCKERFILE' | 'COMPOSE_FILE' | 'TAURI_CONF';

export interface ProjectRepository {
  readonly id: string;
  /** owner/name (PRJ-016). */
  readonly fullName: string;
  readonly url: string;
  readonly defaultBranch?: string | null;
  readonly description?: string | null;
  readonly private: boolean;
  readonly archived: boolean;
  readonly fork: boolean;
  readonly leftOut: boolean;
  /** The connection no longer lists it; the record is kept. */
  readonly gone: boolean;
  /** The facts that the hub stores from GitHub (PRO-071); null when it does not know them. */
  readonly primaryLanguage?: string | null;
  readonly stars?: number | null;
  readonly sizeKib?: number | null;
  readonly lastCommitAt?: string | null;
  readonly commitCount?: number | null;
  readonly createdAt?: string | null;
  /** The hub's copy of a custom social preview (PRO-074); null when the repository has none. */
  readonly preview?: { readonly mediaType: string; readonly byteSize: number } | null;
}

export interface ResourceEvidence {
  readonly sign: RepositorySign;
  /** Null for a deployment record. */
  readonly path?: string | null;
}

export interface ProjectResource {
  readonly id: string;
  readonly kind: ResourceKind;
  readonly state: ResourceState;
  readonly evidence: readonly ResourceEvidence[];
}

export interface Project {
  readonly id: string;
  readonly slug: string;
  readonly name: string;
  readonly repositories: readonly ProjectRepository[];
  readonly resources: readonly ProjectResource[];
}

/** `next` is null when no page follows. */
export interface ProjectsPage {
  readonly projects: readonly Project[];
  readonly next: string | null;
  readonly languages?: readonly string[];
}

/** PRO-001, PRO-002, PRO-004. */
export interface ProjectsApi {
  /** `leftOut` true lists the projects whose repositories are all left out. */
  list(leftOut: boolean, after: string | null, browse?: ProjectBrowse): Promise<HubResult<ProjectsPage>>;
  /** Null when no project has the slug. */
  find(slug: string): Promise<HubResult<Project | null>>;
  /** The custom social preview of the project's first repository, as a `data:` address; null when it has none. */
  preview(slug: string): Promise<HubResult<string | null>>;
  leaveOut(repositoryId: string): Promise<HubResult<Project>>;
  restore(repositoryId: string): Promise<HubResult<Project>>;
  confirm(resourceId: string): Promise<HubResult<ProjectResource>>;
}

const PAGE_SIZE = 50;
/** The types that the hub keeps (R-794); a different type is not shown. */
const IMAGE_TYPES: ReadonlySet<string> = new Set(['image/png', 'image/jpeg', 'image/gif', 'image/webp']);
const BASE64 = /^[A-Za-z0-9+/]*={0,2}$/;

function previewAddress(preview: { mediaType: string; data: string } | null | undefined): string | null {
  if (preview == null || !IMAGE_TYPES.has(preview.mediaType) || !BASE64.test(preview.data)) return null;
  return `data:${preview.mediaType};base64,${preview.data}`;
}

function mapValue<T, U>(result: HubResult<T>, pick: (value: T) => U): HubResult<U> {
  return result.ok ? { ok: true, value: pick(result.value) } : result;
}

/**
 * Asks with the image sizes first; when the hub is older than PRO-074 (`unserved`), asks again without them and does
 * so from then on. A refused document runs nothing, so a mutation is asked again safely.
 */
function servedFallback() {
  let plain = false;
  return async <T>(full: () => Promise<HubResult<T>>, withoutSizes: () => Promise<HubResult<T>>): Promise<HubResult<T>> => {
    if (!plain) {
      const result = await full();
      if (result.ok || result.error.code !== 'unserved') return result;
      plain = true;
    }
    return withoutSizes();
  };
}

function toPage(projects: { languages: string[]; edges: { node: Project }[]; pageInfo: { hasNextPage: boolean; endCursor?: string | null } }): ProjectsPage {
  return {
    languages: projects.languages,
    projects: projects.edges.map((edge) => edge.node),
    next: projects.pageInfo.hasNextPage ? (projects.pageInfo.endCursor ?? null) : null,
  };
}

export function projectsApi(hub: Pick<Hub, 'request'>): ProjectsApi {
  const served = servedFallback();
  return {
    list: (leftOut, after, browse) => {
      const variables = { leftOut, first: PAGE_SIZE, after, browse };
      return served(
        async () => mapValue(await hub.request(PROJECTS, variables), ({ projects }) => toPage(projects)),
        async () => mapValue(await hub.request(PROJECTS_PLAIN, variables), ({ projects }) => toPage(projects)),
      );
    },
    find: (slug) => served<Project | null>(
      async () => mapValue(await hub.request(PROJECT, { slug }), (value) => value.project ?? null),
      async () => mapValue(await hub.request(PROJECT_PLAIN, { slug }), (value) => value.project ?? null),
    ),
    preview: async (slug) => mapValue(await hub.request(PREVIEW, { slug }), (value) => previewAddress(value.project?.repositories[0]?.preview)),
    leaveOut: (id) => served<Project>(
      async () => mapValue(await hub.request(LEAVE_OUT, { id }), (value) => value.leaveOutRepository),
      async () => mapValue(await hub.request(LEAVE_OUT_PLAIN, { id }), (value) => value.leaveOutRepository),
    ),
    restore: (id) => served<Project>(
      async () => mapValue(await hub.request(RESTORE, { id }), (value) => value.restoreRepository),
      async () => mapValue(await hub.request(RESTORE_PLAIN, { id }), (value) => value.restoreRepository),
    ),
    confirm: async (id) => mapValue(await hub.request(CONFIRM, { id }), (value) => value.confirmProjectResource),
  };
}
