<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Field from '$lib/forms/field/Field.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import { secondsLeft } from '../devices';
  import type { CommandCalls } from './api';
  import { commandFailure, commandLine, progressOf, type CommandLine, type Progress } from './command';
  import CommandCode from './CommandCode.svelte';

  interface Props {
    calls: CommandCalls;
    /** The time for the countdown (CQ-021). */
    now: Date;
    onadded?: () => void;
  }

  const LOOK_EVERY_MS = 3000;
  /** A computer that used the code in its last seconds shows on the hub within this time. */
  const LOOK_AFTER_MS = 60_000;

  const { calls, now, onadded }: Props = $props();
  let name = $state('');
  let remoteCode = $state(true);
  let problem = $state<string | null>(null);
  let busy = $state(false);
  /** The command on screen, dropped by "Make another" (LOG-007). */
  let made = $state.raw<{ line: CommandLine; name: string; expiresAt: string } | null>(null);
  let progress = $state<Progress | null>(null);

  const left = $derived(made === null ? 0 : secondsLeft(made.expiresAt, now));
  const ended = $derived(made !== null && now.getTime() >= Date.parse(made.expiresAt) + LOOK_AFTER_MS);
  const followed = $derived(progress !== null && progress !== 'added' && !ended);
  const needsNew = $derived(progress === 'joined' ? ended : progress !== 'added' && left === 0);

  async function make(event?: SubmitEvent): Promise<void> {
    event?.preventDefault();
    if (busy) return;
    const chosen = name.trim();
    if (chosen === '' || [...chosen].length > 64) {
      problem = 'Use 1 to 64 visible characters for the name.';
      return;
    }
    busy = true;
    problem = null;
    const result = await calls.install(chosen);
    busy = false;
    const line = result.ok ? commandLine(result.value, remoteCode) : null;
    if (!result.ok || line === null) {
      problem = commandFailure(result.ok ? { code: 'INTERNAL' } : result.error);
      made = null;
      return;
    }
    progress = result.value.invite == null ? null : 'waiting';
    made = { line, name: chosen, expiresAt: result.value.expiresAt };
  }

  async function look(of: typeof made): Promise<void> {
    const [linked, hosts] = await Promise.all([calls.linked(), calls.hosts()]);
    if (!linked.ok || !hosts.ok || of === null || made !== of || progress === 'added') return;
    progress = progressOf(of.name, linked.value, hosts.value);
    if (progress === 'added') onadded?.();
  }

  $effect(() => {
    if (!followed) return;
    const of = made;
    const timer = setInterval(() => void look(of), LOOK_EVERY_MS);
    return () => { clearInterval(timer); };
  });

  function another(): void {
    made = null;
    progress = null;
    name = '';
  }
</script>

{#if made === null}
  <form onsubmit={make} novalidate>
    <p>For a server, or a computer without the Anima app. You paste one command in its terminal.</p>
    <Field label="Computer name" constraint="Its name in Devices." error={problem ?? undefined}>
      {#snippet children(link)}<Input {...link} autocomplete="off" spellcheck="false" maxlength={64} bind:value={name} />{/snippet}
    </Field>
    <label><input type="checkbox" bind:checked={remoteCode} /> Let Anima start Claude Code and Codex sessions there</label>
    <FormButton type="submit" tone="primary" {busy}>Make command</FormButton>
  </form>
{:else}
  <div class="made">
    <CommandCode line={made.line} name={made.name} expiresAt={made.expiresAt} {left} {progress} {ended} />
    <div class="actions">
      {#if needsNew}<FormButton tone="primary" {busy} onclick={() => void make()}>Make a new command</FormButton>{/if}
      <FormButton onclick={another}>Add another computer</FormButton>
    </div>
  </div>
{/if}

<style>
  form,
  .made {
    display: grid;
    gap: var(--space-3);
    justify-items: start;
  }

  form p {
    margin: 0;
    line-height: var(--leading-normal);
  }

  form :global(.field),
  .made > :global(:first-child) {
    justify-self: stretch;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
</style>
