import type { TypedDocumentNode } from '@graphql-typed-document-node/core';
import type { Project, ProjectRepository, ProjectResource } from './api';
import type { Hub, HubError, HubResult } from '$lib/hub/hub';

export function repository(id: string, fullName: string, more: Partial<ProjectRepository> = {}): ProjectRepository {
  return { id, fullName, url: `https://github.com/${fullName}`, private: false, archived: false, fork: false, leftOut: false, gone: false, ...more };
}

export function resource(id: string, more: Partial<ProjectResource> = {}): ProjectResource {
  return { id, kind: 'CLOUDFLARE', state: 'FOUND_IN_REPOSITORY', evidence: [{ sign: 'WRANGLER_CONFIG', path: 'wrangler.toml' }], ...more };
}

export const FIXTURE_PROJECTS: readonly Project[] = [
  { id: 'p1', slug: 'acme-site', name: 'acme-site', repositories: [repository('r1', 'acme/acme-site')], resources: [resource('x1')] },
  { id: 'p2', slug: 'old-tool', name: 'old-tool', repositories: [repository('r2', 'acme/old-tool', { gone: true })], resources: [] },
  { id: 'p3', slug: 'notes', name: 'notes', repositories: [repository('r3', 'acme/notes', { archived: true })], resources: [] },
  { id: 'p4', slug: 'scratch', name: 'scratch', repositories: [repository('r4', 'acme/scratch', { leftOut: true })], resources: [] },
];

export interface FakeHub extends Pick<Hub, 'request'> {
  readonly sent: string[];
  refuse: HubError | null;
  /** A hub older than PRO-074: it refuses each document that asks for `preview`, and these are their names. */
  older: boolean;
  readonly refused: string[];
}

/** The image data that the fake hub gives for each custom preview: the first bytes of a PNG file. */
export const PREVIEW_DATA = 'iVBORw0KGgo=';

const PREVIEW_ASKERS: ReadonlySet<string> = new Set(['Projects', 'Project', 'ProjectPreview', 'LeaveOutRepository', 'RestoreRepository']);

const withoutPreviews = (project: Project): Project => ({ ...project, repositories: project.repositories.map((each) => ({ ...each, preview: undefined })) });

/** The image data of each repository, as the hub reads it for one project (PRO-074). */
function previewAnswer(found: Project | undefined) {
  if (found === undefined) return null;
  const repositories = found.repositories.map((each) => ({ id: each.id, preview: each.preview == null ? null : { mediaType: each.preview.mediaType, data: PREVIEW_DATA } }));
  return { id: found.id, repositories };
}

function refusedAsOlder<T>(hub: FakeHub, asked: string): Promise<HubResult<T>> {
  hub.refused.push(asked);
  return Promise.resolve({ ok: false, error: { code: 'unserved', message: 'This hub is older than this application.' } });
}

const ok = <T>(value: unknown): Promise<HubResult<T>> => Promise.resolve({ ok: true, value } as HubResult<T>);

/** Applies the changes as the hub does (PRO-002, PRO-004). */
export function fakeHub(start: readonly Project[] = FIXTURE_PROJECTS): FakeHub {
  let all = start;
  const everyLeftOut = (project: Project) => project.repositories.every((each) => each.leftOut);
  const setLeftOut = (id: string, leftOut: boolean): Project => {
    const changed = all.find((project) => project.repositories.some((each) => each.id === id)) as Project;
    const next = { ...changed, repositories: changed.repositories.map((each) => (each.id === id ? { ...each, leftOut } : each)) };
    all = all.map((project) => (project.id === next.id ? next : project));
    return next;
  };
  const hub: FakeHub = {
    sent: [],
    refuse: null,
    older: false,
    refused: [],
    request: <TResult, TVariables extends Record<string, unknown>>(document: TypedDocumentNode<TResult, TVariables>, variables: TVariables) => {
      const asked = (document.definitions[0] as { name?: { value: string } }).name?.value ?? '';
      const plain = asked.endsWith('Plain');
      const name = asked.replace(/Plain$/u, '');
      const id = String(variables['id'] ?? variables['slug'] ?? '');
      const shown = (project: Project): Project => (plain ? withoutPreviews(project) : project);
      if (hub.older && !plain && PREVIEW_ASKERS.has(name)) return refusedAsOlder(hub, asked);
      if (name === 'Projects') {
        const wanted = variables['leftOut'] === true;
        const edges = all.filter((project) => everyLeftOut(project) === wanted).map((node) => ({ node: shown(node) }));
        return ok({ projects: { edges, pageInfo: { hasNextPage: false, endCursor: null } } });
      }
      if (name === 'Project') return ok({ project: all.filter((project) => project.slug === id).map(shown)[0] ?? null });
      if (name === 'ProjectPreview') {
        hub.sent.push(`${name}:${id}`);
        return ok({ project: previewAnswer(all.find((project) => project.slug === id)) });
      }
      hub.sent.push(`${asked}:${id}`);
      if (hub.refuse !== null) return Promise.resolve({ ok: false, error: hub.refuse } as HubResult<TResult>);
      if (name === 'LeaveOutRepository') return ok({ leaveOutRepository: shown(setLeftOut(id, true)) });
      if (name === 'RestoreRepository') return ok({ restoreRepository: shown(setLeftOut(id, false)) });
      const confirmed = all.flatMap((project) => project.resources).find((each) => each.id === id) as ProjectResource;
      return ok({ confirmProjectResource: { ...confirmed, state: 'CONFIRMED' } });
    },
  };
  return hub;
}
