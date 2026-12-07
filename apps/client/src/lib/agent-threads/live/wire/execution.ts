export interface ExecutionAction {
  readonly call: 'execution_receipts';
  readonly thread: string;
}

type CommandResult = 'effects_unconfirmed' | 'reported_success' | 'reported_failure';

export interface CommandReceipt {
  readonly turn: number;
  readonly attempt: number;
  readonly result: CommandResult;
}

export interface ExecutionOutcome {
  readonly outcome: 'execution_receipts';
  readonly thread: string;
  readonly receipts: readonly CommandReceipt[];
}

function sequence(value: unknown): value is number {
  return typeof value === 'number' && Number.isSafeInteger(value) && value > 0;
}

function receiptFrom(value: unknown): CommandReceipt | null {
  if (typeof value !== 'object' || value === null) return null;
  const { turn, attempt, result } = value as Partial<CommandReceipt>;
  if (!sequence(turn) || !sequence(attempt) || turn > attempt) return null;
  if (result !== 'effects_unconfirmed' && result !== 'reported_success' && result !== 'reported_failure') return null;
  return { turn, attempt, result };
}

export function executionFrom(frame: Readonly<Record<string, unknown>>): ExecutionOutcome | null {
  if (typeof frame.thread !== 'string' || !Array.isArray(frame.receipts) || frame.receipts.length > 32) return null;
  const receipts: CommandReceipt[] = [];
  for (const value of frame.receipts as unknown[]) {
    const receipt = receiptFrom(value);
    if (receipt === null || receipt.attempt <= (receipts.at(-1)?.attempt ?? 0)) return null;
    receipts.push(receipt);
  }
  return { outcome: 'execution_receipts', thread: frame.thread, receipts };
}
