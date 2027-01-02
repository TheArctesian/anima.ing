import { describe, expect, it } from 'vitest';
import { fakeHub } from '$lib/devices/hub.fixture';
import { canHost, firstMachine, notHostWords, readMachines, type Machine } from './machines';
import { fittingMemory, memoryShortage, memoryWords, phoneStart } from './memory';

const MIB = 2 ** 20;
const free = (memoryBytes: number) => ({ storageBytes: 2 ** 34, memoryBytes, cpuMillis: 4000, tasks: 512 });

describe('the memory of a workspace', () => {
  it('starts with the usual limit, and with less on a node that has less', () => {
    expect(fittingMemory(free(923_464_126))).toBe(512 * MIB);
    expect(fittingMemory(free(300 * MIB))).toBe(256 * MIB);
    expect(fittingMemory(free(12 * 1024 * MIB))).toBe(1024 * MIB);
    expect(fittingMemory(null)).toBe(1024 * MIB);
  });

  it('says how much is free against what is needed', () => {
    expect(memoryShortage(free(923_464_126), 1024 * MIB)).toBe('This computer has 880 MiB of memory free for workspaces; this limit needs 1 GiB. Choose a lower limit.');
    expect(memoryShortage(free(45_491_410), 256 * MIB)).toMatch(/^This computer has 43 MiB of memory free for workspaces; the smallest workspace needs 256 MiB\./);
    expect(memoryShortage(free(1024 * MIB), 1024 * MIB)).toBeNull();
    expect(memoryWords(1536 * MIB)).toBe('1.5 GiB');
  });

  it('the phone asks for the usual limit, and for less on a smaller node', () => {
    expect(phoneStart(free(8192 * MIB), 1).memory_bytes).toBe(1024 * MIB);
    expect(phoneStart(free(923_464_126), 1).memory_bytes).toBe(512 * MIB);
  });
});

describe('the computers that can hold managed workspaces', () => {
  const laptop: Machine = { id: 'l', name: 'Laptop', hosts: false };
  const node: Machine = { id: 'n', name: 'anima-node-9f11', hosts: true };

  it('only Anima OS can, and a computer that did not report its system is not ruled out', () => {
    expect(canHost({ os: 'LINUX', distribution: 'anima' })).toBe(true);
    expect(canHost({ os: 'LINUX', distribution: 'omarchy' })).toBe(false);
    expect(canHost({ os: 'MACOS', distribution: null })).toBe(false);
    expect(canHost({ os: 'LINUX', distribution: null })).toBeNull();
    expect(canHost(undefined)).toBeNull();
  });

  it('shows a computer that can hold one first, and says what to do on one that cannot', () => {
    expect(firstMachine([laptop, node])).toBe(node);
    expect(notHostWords(node, [laptop, node])).toBeNull();
    expect(notHostWords(laptop, [laptop, node])).toBe('Managed workspaces need Anima OS, and Laptop runs another system. Choose an Anima OS computer above, or start the session on Laptop itself: it then shows in the Code inbox.');
    expect(notHostWords(laptop, [laptop])).toContain('No computer on this hub runs Anima OS yet');
  });

  it('distinguishes unreported systems from a hub with no compatible computers', () => {
    const unknown: Machine = { id: 'u', name: 'build-box', hosts: null };
    expect(notHostWords(laptop, [laptop, unknown])).toContain('Check another computer above');
    expect(notHostWords(laptop, [unknown, laptop, node])).toContain('Choose an Anima OS computer above');
  });

  it('keeps every computer when the systems cannot be read', async () => {
    const { hub } = fakeHub({ DeviceHosts: { devices: { edges: [{ node: { id: 'l', name: 'Laptop' } }], pageInfo: { hasNextPage: false } } } });
    expect(await readMachines(hub)).toEqual({ ok: true, value: [{ id: 'l', name: 'Laptop', hosts: null }] });
  });
});
