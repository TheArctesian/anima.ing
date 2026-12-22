import type { CatalogueEntriesQuery } from '../../hub/generated/graphql';

type CatalogueEntry = CatalogueEntriesQuery['catalogueEntries'][number];

const GENERATED = {
  tier: 'GENERATED',
  origin: { publisher: 'LinuxServer.io', read: '2026-11-17' },
  reviewedBy: 'Ada Lovelace',
  reviewedOn: '2026-11-21',
  install: { refusal: 'GENERATED_NEEDS_DIGEST', reason: 'Anima did not test this entry: it is generated from the data of its publisher. To install it, a person confirms the digest of its image.', needsOpenToNetwork: false },
} as const;

export const ENTRIES: readonly CatalogueEntry[] = [
  entry('owntracks-recorder', 'OwnTracks Recorder', {
    lastMachineTest: '2026-11-20',
    tags: ['location'],
    install: { refusal: null, reason: null, needsOpenToNetwork: false },
  }),
  entry('postgresql', 'PostgreSQL', { kind: 'DATABASE', tags: ['database'] }),
  entry('code-server', 'code-server', {
    ...GENERATED,
    class: 'SHELL',
    reviewedBy: null,
    reviewedOn: null,
    tags: ['linuxserver', 'programming'],
    signIn: { kind: 'SHOWN_ONCE', variable: 'PASSWORD', service: null, note: 'Sign in with this password.' },
  }),
  entry('jellyfin', 'jellyfin', {
    ...GENERATED,
    tags: ['linuxserver', 'media servers'],
    streams: [{ port: 7359, protocols: ['tcp', 'udp'] }],
    optionalParts: [{ kind: 'DEVICE', path: '/dev/dri', on: false, needsMachineSetting: true }],
    signIn: { kind: 'FIRST_VISIT', variable: null, service: null, note: 'The first visit makes the administrator account.' },
  }),
];

function entry(id: string, name: string, changes: Partial<CatalogueEntry>): CatalogueEntry {
  return {
    id,
    name,
    description: `${name} for the tests.`,
    kind: 'APPLICATION',
    version: '1.0.0',
    revision: 1,
    deprecated: null,
    author: 'Example',
    tags: ['test'],
    documentationUrl: 'https://example.org/docs',
    marks: [],
    networkPorts: [],
    class: 'APPLICATION',
    tier: 'TESTED',
    origin: null,
    reviewedBy: null,
    reviewedOn: null,
    streams: [],
    optionalParts: [],
    lastMachineTest: null,
    pinned: '2026-11-20',
    install: { refusal: 'INSTALL_NOT_BUILT', reason: 'This entry needs a database on the machine. The hub cannot install it until task H6 of the hosted applications plan is built. No machine was reached.', needsOpenToNetwork: false },
    environmentVariables: ['SECRET_KEY', 'PORT'],
    composeFile: 'services:\n  app:\n    image: example/app@sha256:0\n',
    digests: ['sha256:0'],
    needs: null,
    paidHosting: null,
    signIn: null,
    ...changes,
  };
}
