import { localPreviewAddress } from '../../browser/address';

export const TERMINAL_PORT_CONTEXT = Symbol('terminal-reported local ports');

export interface ReportedTerminalPort {
  readonly thread: string;
  readonly worktree: string;
  readonly terminal: string;
  readonly port: number;
}

export type ReportTerminalPort = (reported: ReportedTerminalPort) => void;

interface TranscriptOwner {
  readonly thread: string;
  readonly worktree?: string | undefined;
  readonly session?: string | undefined;
}

// Capture only the port. Paths, query strings and fragments in terminal output stay in the terminal.
const LOOPBACK = /(?:^|[\s([<])http:\/\/(?:localhost|127\.0\.0\.1):([1-9][0-9]{0,4})(?:[/?#][^\s<>"'\x60\\)\]]*)?(?=$|[\s)\]>]|[.,](?:$|\s))/giu;

/** Projects addresses printed by a worktree terminal into port candidates. */
export function reportedPorts(owner: TranscriptOwner, report: ReportTerminalPort, mounted: () => boolean): ((line: string) => void) | undefined {
  const { thread, worktree, session = thread } = owner;
  if (worktree === undefined) return undefined;
  return (line) => {
    if (!mounted()) return;
    for (const match of line.matchAll(LOOPBACK)) {
      const port = match[1] ?? '';
      if (localPreviewAddress(port) !== null) report({ thread, worktree, terminal: session, port: Number(port) });
    }
  };
}
