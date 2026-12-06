import { CAN } from '../../draft';
import type { ListState } from '../menu';
import type { Command, CommandSearch, MentionSources, Skill } from '../sources';
import type { Trigger } from '../trigger';
import { withProviderCommands } from './commands';

type CommandReading =
  | { readonly state: 'loading' | 'failed' }
  | { readonly state: 'ready'; readonly commands: readonly Command[]; readonly skills: readonly Skill[] };

const RETRY_DELAYS = [250, 500, 1_000];

function readCommands(ask: CommandSearch, show: (value: CommandReading) => void): () => void {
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
          skills: (answer.skills ?? []).map(({ name, path, description, scope }) => ({ name, path, description, scope, origin: scope })),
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

/** Read the current provider only while its slash list is open at the start of a prompt. */
export function providerMenu(trigger: () => Trigger, sources: () => MentionSources) {
  let provider = $state<{ owner: CommandSearch; reading: CommandReading }>();
  const lookup = $derived.by(() => {
    const at = trigger();
    if (at.kind === 'skill') return sources().onSkills;
    return at.kind === 'slash-command' && at.start === 0 ? sources().onCommands : undefined;
  });
  const reading = $derived(provider?.owner === lookup ? provider?.reading : undefined);
  $effect(() => {
    const owner = lookup;
    if (owner === undefined) return;
    return readCommands(owner, (reading) => (provider = { owner, reading }));
  });
  return {
    get sources(): MentionSources {
      const base = sources();
      if (reading?.state !== 'ready') return base;
      return trigger().kind === 'skill' ? { ...base, skills: reading.skills } : { ...base, commands: withProviderCommands(base.commands, reading.commands) };
    },
    get status(): ListState | undefined {
      if (lookup === undefined) return undefined;
      return reading?.state === 'ready' ? 'empty' : reading?.state ?? 'loading';
    },
  };
}
