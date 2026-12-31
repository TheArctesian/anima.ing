import { comparable } from '$lib/hosted/this-computer';
import type { HubError } from '$lib/hub/hub';
import type { LinkDevice } from '../api';
import type { ComputerInstall } from './api';

const HIDDEN = '••••••••';
/** Nothing that ends the quotes of the shell. */
const CODE = /^[A-Za-z0-9._~+/=:-]+$/;

/** The text that `anima` opens on the computer: the claim, then the invite when the hub made one (HM-T33). */
function codeOf(install: Pick<ComputerInstall, 'invite' | 'claim'>): string {
  const invite = install.invite == null ? '' : `.${install.invite}`;
  return `anima-install.1.${install.claim}${invite}`;
}

const lineOf = (code: string, options: readonly string[]) =>
  `curl -fsSL https://anima.ing/install.sh | ANIMA_INSTALL_CODE='${code}' sh${options.length === 0 ? '' : ` -s -- ${options.join(' ')}`}`;

export interface CommandLine {
  /** A secret: it enrolls one computer, once. */
  readonly text: string;
  /** The same line with the code covered. */
  readonly covered: string;
}

/** The line that a person pastes on the computer; null for a code that is not safe in a shell. */
export function commandLine(install: Pick<ComputerInstall, 'invite' | 'claim'>, remoteCode: boolean): CommandLine | null {
  const code = codeOf(install);
  // With no invite the computer is on the link already: the script adds that one only when it is told to.
  const options = [...(install.invite == null ? ['--again'] : []), ...(remoteCode ? [] : ['--no-remote-code'])];
  return CODE.test(code) ? { text: lineOf(code, options), covered: lineOf(HIDDEN, options) } : null;
}

export type Progress = 'waiting' | 'joined' | 'added';

/** How far the computer is: on the link by its name, then in Devices by its address on the link. */
export function progressOf(name: string, linked: readonly Pick<LinkDevice, 'name' | 'address'>[], hosts: readonly string[]): Progress {
  const joined = linked.find((device) => device.name === name);
  if (joined === undefined) return 'waiting';
  const address = comparable(joined.address);
  return hosts.some((host) => comparable(host) === address) ? 'added' : 'joined';
}

/** Fixed texts: the hub's own text is not shown for a call that holds a secret (LOG-007). */
export function commandFailure(error: Pick<HubError, 'code'>): string {
  switch (error.code) {
    case 'VALIDATION':
      return 'Use 1 to 64 visible characters for the name.';
    case 'CONFLICT':
      return 'Two devices on the link have this name. Use a different one.';
    case 'UNAVAILABLE':
      return 'This hub has no private link, so a computer can’t join it with a command.';
    case 'FORBIDDEN':
    case 'UNAUTHENTICATED':
      return 'Sign in again to enroll a computer.';
    case 'unreachable':
      return 'The hub did not answer. Retry.';
    default:
      return 'Can’t make a command. Retry.';
  }
}
