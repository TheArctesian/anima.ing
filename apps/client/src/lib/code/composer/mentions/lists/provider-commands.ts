import { CAN } from '../../draft';
import type { Command, CommandSearch } from '../sources';

export type CommandReading =
  | { readonly state: 'loading' | 'failed' }
  | { readonly state: 'ready'; readonly commands: readonly Command[] };

const RETRY_DELAYS = [250, 500, 1_000];

export function readCommands(ask: CommandSearch, show: (value: CommandReading) => void): () => void {
  let stopped = false;
  let timer: ReturnType<typeof setTimeout> | undefined;
  const failed = (): void => { if (!stopped) show({ state: 'failed' }); };
  function read(attempt: number): void {
    void ask().then((answer) => {
      if (stopped) return;
      if (answer === null) return failed();
      if (!answer.pending) {
        show({
          state: 'ready',
          commands: answer.commands.map(({ name, description }) => ({ name, description, builtIn: false, anywhere: false, effect: 'text', available: CAN })),
        });
        return;
      }
      const delay = RETRY_DELAYS[attempt];
      if (delay === undefined) return failed();
      timer = setTimeout(() => read(attempt + 1), delay);
    }, failed);
  }
  show({ state: 'loading' });
  read(0);
  return () => {
    stopped = true;
    clearTimeout(timer);
  };
}

/** Preserve built-in commands when the provider reuses one of those names. */
export function providerCommands(builtIn: readonly Command[], commands: readonly Command[]): readonly Command[] {
  const available = new Map(builtIn.map((command) => [command.name.toLowerCase(), command]));
  for (const command of commands) {
    const name = command.name.toLowerCase();
    if (!available.has(name)) available.set(name, command);
  }
  return [...available.values()];
}
