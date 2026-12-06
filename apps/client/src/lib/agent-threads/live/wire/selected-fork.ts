import { isRecord } from './fields';

export interface ForkCheckpoint {
  readonly source_turn: string;
  readonly turn_end: number;
  readonly commit: string;
}

type ForkOperation =
  | { readonly action: 'prepare'; readonly checkpoint: ForkCheckpoint }
  | { readonly action: 'run' | 'status'; readonly ticket: string };

export interface SelectedForkAction {
  readonly call: 'selected_fork';
  readonly parent: string;
  readonly fork: ForkOperation;
}

type ForkReceipt =
  | { readonly status: 'prepared' | 'creating'; readonly ticket: string }
  | { readonly status: 'ready' | 'unconfirmed'; readonly child: string }
  | { readonly status: 'expired' };

export interface SelectedForkOutcome {
  readonly outcome: 'selected_fork';
  readonly fork: ForkReceipt;
}

function identifier(value: unknown): value is string {
  return typeof value === 'string' && /^[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}$/i.test(value);
}

export function selectedForkFrom(value: unknown): SelectedForkOutcome | null {
  if (!isRecord(value)) return null;
  const { status, ticket, child } = value;
  if ((status === 'prepared' || status === 'creating') && identifier(ticket)) return { outcome: 'selected_fork', fork: { status, ticket } };
  if ((status === 'ready' || status === 'unconfirmed') && identifier(child)) return { outcome: 'selected_fork', fork: { status, child } };
  return status === 'expired' ? { outcome: 'selected_fork', fork: { status } } : null;
}
