/**
 * What the runner of the hub can do now, in words (K12 Section 12, R-772): each state of `hubRunner`, and whether a
 * bot on the hub can run with its program. Pure.
 */
import type { AgentThreadLaunchProgram, HubRunner, HubSignIn } from '../api';

export interface RunnerWords {
  readonly title: string;
  readonly detail: string | null;
  /** The runner takes runs now. */
  readonly ready: boolean;
}

/** The words of each state of the runner; the firewall step shows as pending while the runner cannot test its route out. */
export function runnerWords(runner: HubRunner): RunnerWords {
  const pending = runner.egress === 'UNKNOWN' ? 'The firewall step of the install is pending.' : null;
  switch (runner.state) {
    case 'READY':
      return { title: 'The runner of the hub is ready', detail: pending, ready: true };
    case 'NOT_INSTALLED':
      return { title: 'This hub has no runner', detail: 'A bot on the hub cannot run until the runner is set up with the hub.', ready: false };
    case 'DOWN':
      return { title: 'The runner is not connected', detail: 'A run on the hub waits until it connects again.', ready: false };
    case 'VERSION_MISMATCH':
      return { title: 'The runner and the hub have different versions', detail: 'Update both to the same version.', ready: false };
    case 'EGRESS_OPEN':
      return { title: 'The runner takes no run: its route out is open', detail: 'Apply the firewall rule of the install, then the runner tests its route again.', ready: false };
    case 'TOO_SMALL':
      return { title: 'The runner takes no run: this hub is too small', detail: 'A run needs more processor and memory than this hub has. Choose a node as the place of the bot.', ready: false };
  }
}

/** The program as the runner has it: installed, or installed on demand at the first run (THR-290). */
export function programWords(runner: HubRunner, program: AgentThreadLaunchProgram): string {
  const found = runner.programs.find((each) => each.program === program);
  if (found === undefined) return 'The runner has no recipe for this program yet.';
  return found.installed ? `Installed, version ${found.version}` : 'Installed at the first run';
}

/** The size of the runner, when it sent one: "4 processors, 8192 MiB". */
export function sizeWords(runner: HubRunner): string | null {
  if (runner.processors === null || runner.memoryMib === null) return null;
  return `${String(runner.processors)} ${runner.processors === 1 ? 'processor' : 'processors'}, ${String(runner.memoryMib)} MiB`;
}

/** Where the sign-in of the hub came from, on one line. */
export function placeOf(signIn: Pick<HubSignIn, 'deviceId'>, nodes: ReadonlyMap<string, string>): string {
  return signIn.deviceId === null ? 'Signed in on the hub' : `Copied from ${nodes.get(signIn.deviceId) ?? 'a node'}`;
}
