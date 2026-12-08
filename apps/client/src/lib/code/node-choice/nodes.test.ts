import { describe, expect, it } from 'vitest';
import { HERE_ID, nodeChoices, osOfPlatform, type NodeDevice } from './nodes';

const here = { name: 'framework', os: 'LINUX' } as const;
const device = (id: string, name: string, status: NodeDevice['status'], os: NodeDevice['os'] = 'LINUX'): NodeDevice => ({ id, name, os, status });

describe('TH182 the node chooser list', () => {
  it('TH182 puts this computer first, then the nodes that are up, then the ones that are down', () => {
    const list = nodeChoices(here, [device('1', 'zed', 'DOWN'), device('2', 'pop-os', 'UP'), device('3', 'Hub', 'DEGRADED'), device('4', 'alpha', 'DOWN')]);
    expect(list.map((node) => node.name)).toEqual(['framework', 'Hub', 'pop-os', 'alpha', 'zed']);
    expect(list[0]).toMatchObject({ id: HERE_ID, here: true, choosable: true });
  });

  it('TH182 cannot choose a node that is down, and shows its dot as down', () => {
    const [, up, down] = nodeChoices(here, [device('1', 'a', 'UP'), device('2', 'b', 'DOWN')]);
    expect(up).toMatchObject({ choosable: true, state: 'up' });
    expect(down).toMatchObject({ choosable: false, state: 'down' });
  });

  it('TH182 can choose a node that is in maintenance or has no state yet', () => {
    const list = nodeChoices(here, [device('1', 'a', 'MAINTENANCE'), device('2', 'b', 'UNKNOWN')]);
    expect(list.slice(1).every((node) => node.choosable)).toBe(true);
  });

  it('TH182 lists the device that has the name of this computer once', () => {
    const list = nodeChoices(here, [device('1', 'Framework', 'UP'), device('2', 'pop-os', 'UP')]);
    expect(list.map((node) => node.name)).toEqual(['framework', 'pop-os']);
  });

  it('TH182 names this computer "This computer" when the shell gave no name', () => {
    expect(nodeChoices({ name: null, os: 'MACOS' }, [])[0]).toMatchObject({ name: 'This computer', os: 'MACOS' });
  });

  it('TH182 keeps the system of each device for its mark', () => {
    expect(nodeChoices(here, [device('1', 'mac', 'UP', 'MACOS')])[1]?.os).toBe('MACOS');
  });

  it('TH182 reads the system of this computer from its platform', () => {
    expect([osOfPlatform('MacIntel'), osOfPlatform('Win32'), osOfPlatform('Linux x86_64'), osOfPlatform('')]).toEqual(['MACOS', 'WINDOWS', 'LINUX', 'OTHER']);
  });
});
