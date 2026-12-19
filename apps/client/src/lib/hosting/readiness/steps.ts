import { WORK_CARD } from '$lib/devices/work/place';

/** H69: one Hosting setup step of a machine, as Hosting readiness and the Catalogue give it. */
export interface SetupStep {
  readonly owner: 'Hub operator' | 'Machine owner';
  /** The words of the step; with a path, the words of its link. */
  readonly action: string;
  /** The existing device settings where the owner acts; null when the owner acts at the machine. */
  readonly path: `/devices/${string}` | null;
  /** The words after the link. */
  readonly then: string;
}

/**
 * H69 and H229: the setup steps of one machine, each with its owner and the existing place to act. The Hub switch
 * **Takes work** is on the **Work** card of the Overview tab. The CLI and MCP give the same paths (`anima hosting setup`).
 * H225: that switch does not hold back `container_action` with `stop` (K10 Section 7), as the Hub test
 * `h225_a_container_stop_still_goes_while_the_hub_switch_is_off` proves; the CLI and MCP step says it in the same words.
 */
export function setupSteps(machineId: string) {
  const device = `/devices/${encodeURIComponent(machineId)}` as const;
  return {
    ssh: { owner: 'Hub operator', action: 'Open SSH settings', path: `${device}?tab=settings&section=ssh`, then: '' },
    docker: {
      owner: 'Hub operator', action: 'Open device connection check', path: `${device}?tab=settings&section=test`,
      then: ', then ask the machine owner to verify Docker access.',
    },
    hubWork: {
      owner: 'Hub operator', action: 'Review device work settings', path: `${device}#${WORK_CARD}`,
      then: ". The Hub's work setting does not hold back a stop of one container.",
    },
    compose: { owner: 'Machine owner', action: 'Check Hosting and the applications program on this machine.', path: null, then: '' },
  } as const satisfies Readonly<Record<string, SetupStep>>;
}
