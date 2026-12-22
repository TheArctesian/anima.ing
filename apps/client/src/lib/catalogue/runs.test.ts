import { describe, expect, it } from 'vitest';
import { fits, installTarget, repository, runsOn, type CatalogueMachine, type MachineHardware, type MachinePlatform, type Needs } from './runs';
import { requirements } from './plan/requirements';

describe('repository', () => {
  it('leaves out the registry, the tag, the digest and the library of Docker Hub', () => {
    expect(repository('lscr.io/linuxserver/jellyfin:latest')).toBe('linuxserver/jellyfin');
    expect(repository('docker.io/library/postgres:16')).toBe('postgres');
    expect(repository('gitea/gitea@sha256:aa90')).toBe('gitea/gitea');
    expect(repository('localhost:5000/team/app:1')).toBe('team/app');
  });
});

describe('runsOn (HSE-022)', () => {
  const running = (...images: string[]) => images.map((image) => ({ name: image, image, ports: [] }));
  const machines = [
    { name: 'pop-os', containers: running('postgres:16', 'jellyfin/jellyfin:10.10') },
    { name: 'nas', containers: running('gitea/gitea:1.22') },
    { name: 'mini', containers: [] },
  ];

  it('names each machine that runs the image of the first service, at any tag', () => {
    expect(runsOn({ composeFile: 'services:\n  gitea:\n    image: gitea/gitea@sha256:aa\n' }, machines)).toEqual(['nas']);
    expect(runsOn({ composeFile: 'services:\n  db:\n    image: postgres@sha256:bb\n' }, machines)).toEqual(['pop-os']);
  });

  it('takes an image of LinuxServer.io for the program that it packs', () => {
    expect(runsOn({ composeFile: 'services:\n  jellyfin:\n    image: lscr.io/linuxserver/jellyfin@sha256:cc\n' }, machines)).toEqual(['pop-os']);
  });

  it('names no machine for an entry with no image, or one that runs nowhere', () => {
    expect(runsOn({ composeFile: '' }, machines)).toEqual([]);
    expect(runsOn({ composeFile: 'services:\n  app:\n    image: owntracks/recorder@sha256:dd\n' }, machines)).toEqual([]);
  });
});

const COMPOSE = `services:
  app:
    image: example/app@sha256:aa
    ports:
      - target: 8083
        published: 8084
        host_ip: 127.0.0.1
        protocol: tcp
      - target: 53
        published: "5353"
        protocol: udp
    volumes:
      - type: volume
        source: config
        target: /config
`;

const machine = (change: Partial<CatalogueMachine>): CatalogueMachine => ({ id: 'm-pop', name: 'pop-os', state: 'UP', status: 'ready', problem: '', containers: [], ...change });

describe('publishedPorts', () => {
  it('reads the published port and its protocol of each long-form port, and no volume target', () => {
    expect(requirements(COMPOSE)?.publishedPorts).toEqual([{ port: 5353, protocol: 'udp' }, { port: 8084, protocol: 'tcp' }]);
    expect(requirements('services:\n  db:\n    image: postgres@sha256:bb\n')?.publishedPorts).toEqual([]);
  });
});

describe('fits (HSE-023)', () => {
  it('says Port in use with the container that holds a port of the entry, on the same protocol only', () => {
    const nas = machine({ id: 'm-nas', name: 'nas', containers: [{ name: 'other', image: 'x', ports: ['0.0.0.0:8080-8090->80/tcp', '[::]:5353->53/tcp'] }] });
    expect(fits({ composeFile: COMPOSE }, [nas])).toEqual([{ id: 'm-nas', machine: 'nas', word: 'Port in use', reason: 'Port 8084/tcp is in use by the container other.', step: null }]);
  });

  it('H135: refuses to suggest a target with an incomplete binding or unsupported recipe', () => {
    const partial = machine({ containers: [{ name: 'other', image: 'x', ports: ['127.0.0.1:bad->80/tcp'] }] });
    for (const result of [fits({ composeFile: COMPOSE }, [partial]), fits({ composeFile: 'services:\n  app:\n    ports: ["8084:80"]' }, [machine({})])]) {
      expect(result[0]?.word).toBe('Not read');
      expect(installTarget(result, null)).toBeNull();
    }
  });

  it('H135: detects a conflict even when the published field comes first and another binding is unreadable', () => {
    const composeFile = 'services:\n  app:\n    ports:\n      - published: "8084"\n        target: 80';
    const busy = machine({ containers: [{ name: 'other', image: 'x', ports: ['127.0.0.1:bad->80/tcp', '[::]:8084->80/tcp'] }] });
    const result = fits({ composeFile }, [busy]);
    expect(result[0]?.word).toBe('Port in use');
    expect(installTarget(result, null)).toBeNull();
  });

  it('puts the machines where the entry can run first, then gives the reason of the hub or of the device', () => {
    const machines = [
      machine({ id: 'm-mini', name: 'mini', state: 'DOWN', status: 'failed', problem: 'Timed out.' }),
      machine({ id: 'm-atlas', name: 'atlas', status: 'failed', problem: 'Docker was not read.' }),
      machine({ containers: [{ name: 'web', image: 'x', ports: ['0.0.0.0:80->80/tcp', '8084/tcp'] }] }),
    ];
    expect(fits({ composeFile: COMPOSE }, machines).map((fit) => [fit.machine, fit.word, fit.reason])).toEqual([
      ['pop-os', 'Can run', 'Docker answered, and no container of the machine uses a port of the entry.'],
      ['atlas', 'Not read', 'Docker was not read.'],
      ['mini', 'Offline', 'The machine is offline, so the hub cannot read it.'],
    ]);
  });

  it('H224: links a Docker read that setup can correct to the step of the same machine, and no other reason', () => {
    const failed = (problemCode: string, state = 'UP') => machine({ id: 'm/atlas', name: 'atlas', state, status: 'failed', problem: 'Docker was not read.', problemCode });
    const step = (problemCode: string) => fits({ composeFile: COMPOSE }, [failed(problemCode)])[0]?.step;
    expect(step('CONFLICT')).toEqual({
      owner: 'Hub operator', action: 'Open device connection check', path: '/devices/m%2Fatlas?tab=settings&section=test',
      then: ', then ask the machine owner to verify Docker access.',
    });
    expect(step('UNAVAILABLE')?.path).toBe('/devices/m%2Fatlas?tab=settings&section=test');
    for (const code of ['FORBIDDEN', 'UNAUTHENTICATED', 'INTERNAL', 'NOT_FOUND']) expect(step(code), code).toBeNull();
    const others = [
      failed('CONFLICT', 'DOWN'),
      machine({ id: 'm-nas', name: 'nas', containers: [{ name: 'web', image: 'x', ports: ['0.0.0.0:8084->80/tcp'] }] }),
      machine({ id: 'm-mini', name: 'mini', containers: [{ name: 'web', image: 'x', ports: ['bad->80/tcp'] }] }),
      machine({}),
    ];
    expect(fits({ composeFile: COMPOSE }, others).map((fit) => [fit.word, fit.step])).toEqual([
      ['Can run', null], ['Port in use', null], ['Not read', null], ['Offline', null],
    ]);
  });

  it('names the chosen machine for Install, else the first where the entry can run', () => {
    const machineFits = fits({ composeFile: 'services:\n  db:\n    image: postgres\n' }, [machine({ status: 'loading' }), machine({ id: 'm-nas', name: 'nas' })]);
    expect(machineFits.map((fit) => fit.word)).toEqual(['Can run', 'Reading']);
    expect(installTarget(machineFits, null)).toEqual({ id: 'm-nas', name: 'nas' });
    expect(installTarget(machineFits, { id: 'm-mini', name: 'mini' })).toEqual({ id: 'm-mini', name: 'mini' });
    expect(installTarget([], null)).toBeNull();
  });
});

describe('fits with the needs of the entry (HOST-060)', () => {
  const MIB = 1024 * 1024;
  const GIB = 1024 * MIB;
  const sent = (change: Partial<MachineHardware> = {}): MachineHardware => ({ memoryBytes: 16 * GIB, freeDiskBytes: 100 * GIB, videoMemoryBytes: null, gpu: false, ...change });
  const entry = (needs: Needs) => ({ composeFile: 'services:\n  app:\n    image: example/app@sha256:aa\n', needs });
  const words = (needs: Needs, hardware: MachineHardware) => fits(entry(needs), [machine({})], new Map([['m-pop', hardware]])).map((fit) => [fit.word, fit.reason]);

  it('says Too little memory, Too little disk or No GPU with the values', () => {
    expect(words({ memoryMib: 32768, diskGib: null, gpu: 'NONE', gpuMemoryMib: null }, sent())).toEqual([
      ['Too little memory', 'The entry needs 32768 MiB of memory. The machine has 16384 MiB.'],
    ]);
    expect(words({ memoryMib: 2048, diskGib: 200, gpu: 'NONE', gpuMemoryMib: null }, sent())[0]?.[0]).toBe('Too little disk');
    expect(words({ memoryMib: 2048, diskGib: null, gpu: 'REQUIRED', gpuMemoryMib: null }, sent())).toEqual([
      ['No GPU', 'The entry needs an NVIDIA or AMD GPU that the machine can use.'],
    ]);
    expect(words({ memoryMib: 2048, diskGib: null, gpu: 'REQUIRED', gpuMemoryMib: 24576 }, sent({ gpu: true, videoMemoryBytes: 8 * GIB }))[0]?.[0]).toBe('No GPU');
  });

  it('runs an entry whose needs the machine meets, and an optional GPU asks nothing', () => {
    expect(words({ memoryMib: 2048, diskGib: 20, gpu: 'OPTIONAL', gpuMemoryMib: 4096 }, sent())[0]?.[0]).toBe('Can run');
    expect(words({ memoryMib: 8192, diskGib: null, gpu: 'REQUIRED', gpuMemoryMib: 8192 }, sent({ gpu: true, videoMemoryBytes: 12 * GIB }))[0]?.[0]).toBe('Can run');
  });

  it('refuses no machine that sent no hardware, and says so', () => {
    const [fit] = fits(entry({ memoryMib: 999999, diskGib: null, gpu: 'REQUIRED', gpuMemoryMib: null }), [machine({})]);
    expect(fit?.word).toBe('Can run');
    expect(fit?.reason).toContain('The hardware of the machine is not read.');
    expect(fits(entry(null), [machine({})], new Map([['m-pop', sent({ memoryBytes: 1 })]]))[0]?.word).toBe('Can run');
  });

  it('keeps the checks of the ports and of the machine first', () => {
    const busy = machine({ containers: [{ name: 'web', image: 'x', ports: ['0.0.0.0:8084->80/tcp'] }] });
    const result = fits({ composeFile: COMPOSE, needs: { memoryMib: 999999, diskGib: null, gpu: 'NONE', gpuMemoryMib: null } }, [busy], new Map([['m-pop', sent()]]));
    expect(result[0]?.word).toBe('Port in use');
  });
});

describe('fits with the processor of the machine (HOST-064)', () => {
  const entry = { composeFile: COMPOSE };
  const on = (platform: MachinePlatform) => fits(entry, [machine({})], new Map(), new Map([['m-pop', platform]]))[0];

  it('says Not for this processor with the platform and the services that have no build, and Install skips it', () => {
    const fit = on({ code: 'NOT_FOR_THIS_PROCESSOR', platform: 'linux/arm64', services: ['app', 'db'] });
    expect([fit?.word, fit?.reason]).toEqual(['Not for this processor', 'No linux/arm64 build of app, db.']);
    const both = fits(entry, [machine({}), machine({ id: 'm-nas', name: 'nas' })], new Map(), new Map([['m-pop', { code: 'NOT_FOR_THIS_PROCESSOR', platform: 'linux/arm64', services: ['app'] }]]));
    expect(both.map((row) => row.word)).toEqual(['Can run', 'Not for this processor']);
    expect(installTarget(both, null)).toEqual({ id: 'm-nas', name: 'nas' });
  });

  it('runs where each image has a build, and an unknown processor is never a refusal', () => {
    expect(on({ code: 'FITS', platform: 'linux/amd64', services: [] })?.word).toBe('Can run');
    const unknown = on({ code: 'UNKNOWN', platform: null, services: [] });
    expect(unknown?.word).toBe('Can run');
    expect(unknown?.reason).toContain('The processor of the machine is not read.');
    expect(fits(entry, [machine({})])[0]?.reason).not.toContain('processor');
  });

  it('keeps the state of the machine first', () => {
    const fit = fits(entry, [machine({ state: 'DOWN' })], new Map(), new Map([['m-pop', { code: 'NOT_FOR_THIS_PROCESSOR', platform: 'linux/arm64', services: ['app'] }]]))[0];
    expect(fit?.word).toBe('Offline');
  });
});
