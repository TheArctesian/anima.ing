<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import CopyText from '$lib/forms/copy/CopyText.svelte';
  import Odometer from '$lib/motion/odometer/Odometer.svelte';
  import { countdownText } from '../devices';
  import type { CommandLine, Progress } from './command';

  interface Props {
    /** Its code is drawn and copied only: never logged, put in an attribute or announced (LOG-007). */
    line: CommandLine;
    name: string;
    expiresAt: string;
    /** The seconds that the code still works. */
    left: number;
    /** Null for a computer that was on the link before: its progress does not show there. */
    progress: Progress | null;
    /** The code ended before the computer was in Devices, and no more can come of it. */
    ended: boolean;
  }

  const { line, name, expiresAt, left, progress, ended }: Props = $props();
  let open = $state(false);
</script>

<div class="command">
  {#if progress === 'added'}
    <p role="status">{name} is in Devices.</p>
  {:else if progress === 'joined' && ended}
    <p role="status">{name} joined, but its daemon did not start in time, so it is not in Devices. Make a new command and paste it there.</p>
  {:else if left > 0 || progress === 'joined'}
    {#if progress !== 'joined'}
      <p>On {name}, log in as the user that will run Anima, not as root. Paste this command in the terminal. Nobody signs in there.</p>
      <CopyText label="Command" text={line.text} shown={open ? line.text : line.covered} buttonLabel="Copy command" onfailed={() => { open = true; }} />
      <div class="row">
        <!-- Not a live region: a countdown read out every second would drown the page. -->
        <p class="quiet">Works once. Expires in <time datetime={expiresAt}><Odometer value={countdownText(left)} /></time></p>
        <FormButton size="sm" tone="ghost" aria-expanded={open} onclick={() => { open = !open; }}>{open ? 'Hide code' : 'Show code'}</FormButton>
      </div>
    {/if}
    {#if progress === null}
      <p class="quiet">{name} is on the link already. The command adds that computer again. For a different computer, use a different name.</p>
    {:else}
      <p class="quiet" role="status">{progress === 'joined' ? `${name} joined. Its daemon is starting.` : `Waiting for ${name}.`}</p>
    {/if}
  {:else}
    <p role="status">The code expired. Make a new command.</p>
  {/if}
</div>

<style>
  .command {
    display: grid;
    gap: var(--space-3);
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
  }

  p {
    margin: 0;
    line-height: var(--leading-normal);
  }

  .quiet {
    color: var(--text-secondary);
    font-size: var(--text-sm);
    font-variant-numeric: tabular-nums;
  }
</style>
