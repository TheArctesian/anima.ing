import { describe, expect, it } from 'vitest';
import { HUB_STOPS_LINE, restartLines, restartStops, THREADS_CONTINUE_LINE, type RestartFacts } from '../stops';

function facts(change: Partial<RestartFacts> = {}): RestartFacts {
  return { shell: { hidden: false, stops: [], hubHere: null }, windowSessions: 0, hubHere: null, ...change };
}

describe('what a restart stops (UPD-013)', () => {
  it('UPD-013: nothing open stops nothing, and the banner adds no line', () => {
    expect(restartStops(facts())).toEqual([]);
    expect(restartLines([], false)).toEqual([]);
  });

  it('UPD-013: without the hub here, the sessions are those open in this window', () => {
    expect(restartStops(facts({ windowSessions: 2 }))).toEqual([{ kind: 'live-sessions', count: 2, everyOperator: false }]);
  });

  it('UPD-013: with the hub here, the sessions are all of the hub, of each operator, not only those of this window', () => {
    const stops = restartStops(facts({ windowSessions: 1, hubHere: { liveSessions: 3, builds: 0 } }));
    expect(stops).toEqual([{ kind: 'live-sessions', count: 3, everyOperator: true }]);
  });

  it('UPD-013: the builds of the hub here and the stops of the shell exit are on the list, in a fixed order', () => {
    const stops = restartStops(
      facts({
        shell: { hidden: false, stops: ['remote-desktop', 'daemon-install', 'shared-exit', 'build-step', 'vpn-exit', 'device-link'], hubHere: null },
        hubHere: { liveSessions: 0, builds: 2 },
      }),
    );
    expect(stops.map((stop) => stop.kind)).toEqual([
      'hub-builds',
      'build-step',
      'device-link',
      'vpn-exit',
      'shared-exit',
      'daemon-install',
      'remote-desktop',
    ]);
  });

  it('UPD-013: the banner names each stop, then says that agent threads of the daemon continue', () => {
    const lines = restartLines(
      [
        { kind: 'live-sessions', count: 1, everyOperator: false },
        { kind: 'hub-builds', count: 3 },
        { kind: 'build-step' },
        { kind: 'device-link' },
        { kind: 'vpn-exit' },
        { kind: 'shared-exit' },
        { kind: 'daemon-install' },
        { kind: 'remote-desktop' },
      ],
      false,
    );
    expect(lines).toEqual([
      'Ends 1 live session in this window.',
      'Stops 3 builds of the hub.',
      'Cancels the build step that runs on this computer.',
      'Stops the device link of this computer.',
      'Ends the system VPN of this computer.',
      'Ends the VPN exit that other devices use through this computer.',
      'Stops the install of the daemon that runs.',
      'Closes the remote desktop that this computer hosts.',
      THREADS_CONTINUE_LINE,
    ]);
  });

});

describe('the hub on this computer on the banner (UPD-013, ROL-020)', () => {
  it('UPD-013, ROL-020: with the hub here the banner says that the hub stops, even with no session on it', () => {
    expect(restartLines([], true)).toEqual([HUB_STOPS_LINE, THREADS_CONTINUE_LINE]);
    expect(restartLines([{ kind: 'live-sessions', count: 2, everyOperator: true }], true)).toEqual([
      HUB_STOPS_LINE,
      'Ends 2 live sessions of the hub, of each operator.',
      THREADS_CONTINUE_LINE,
    ]);
  });
});
