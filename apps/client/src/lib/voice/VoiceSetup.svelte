<script lang="ts">
  import type { Snippet } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import DownloadLine from './DownloadLine.svelte';
  import type { VoiceControl } from './voice.svelte';
  import { SPEECH_WORDS } from './voice';

  interface Props {
    control: VoiceControl;
  }

  const { control }: Props = $props();
  const hearing = $derived(control.hearing);
  const microphone = $derived(control.status?.microphone);

  // Keep keyboard focus with its instructions when the whole step fits.
  // A pointer press must not move the button before the click arrives.
  function revealStep(event: FocusEvent & { currentTarget: HTMLLIElement }) {
    const row = event.currentTarget;
    const target = event.target;
    if (!(target instanceof HTMLElement) || !target.matches(':focus-visible')) return;
    requestAnimationFrame(() => {
      if (target !== document.activeElement) return;
      const panel = row.closest('[role="dialog"]');
      if (panel && row.offsetHeight <= panel.clientHeight) {
        row.scrollIntoView({ block: 'nearest', inline: 'nearest' });
      }
    });
  }
</script>

{#snippet step(number: number, done: boolean, title: string, body: Snippet)}
  <li onfocusin={revealStep}>
    <span class="number" class:done>{#if done}<Icon name="carbon:checkmark" size="sm" />{:else}{number}{/if}</span>
    <div class="step">
      <strong>{title}</strong>
      {@render body()}
    </div>
  </li>
{/snippet}

{#snippet hear()}
  {#if hearing.kind === 'ready'}
    <p>Speech model ready. Audio stays on this Mac.</p>
  {:else}
    <p>Speech model: {SPEECH_WORDS}</p>
    {#if hearing.kind === 'moving'}
      <DownloadLine words={hearing.words} part={hearing.part} />
    {:else}
      {#if hearing.kind === 'failed'}<p class="wrong" role="alert">{hearing.reason}</p>{/if}
      <FormButton tone="primary" busy={control.busy} onclick={() => void control.download()}>Download</FormButton>
    {/if}
  {/if}
{/snippet}

{#snippet allow()}
  {#if microphone === 'allowed'}
    <p>The microphone is allowed.</p>
  {:else if microphone === 'denied' || microphone === 'restricted'}
    <p class="wrong">The microphone is off for Anima.</p>
    <FormButton tone={hearing.kind === 'ready' ? 'primary' : 'secondary'} busy={control.busy} onclick={() => void control.openSettings('microphone')}>Open System Settings</FormButton>
  {:else if microphone === 'unavailable'}
    <p class="wrong">This build of Anima cannot use the microphone.</p>
  {:else}
    <p>macOS asks you one time. The microphone is open only while you hold the key.</p>
    <FormButton tone={hearing.kind === 'ready' ? 'primary' : 'secondary'} busy={control.busy} onclick={() => void control.askMicrophone()}>Allow microphone</FormButton>
  {/if}
{/snippet}

<ol>
  {@render step(1, hearing.kind === 'ready', 'Let this Mac hear you', hear)}
  {@render step(2, microphone === 'allowed', 'Let Anima use the microphone', allow)}
</ol>
<p class="caption">Experimental. For now it only shows the words that it hears. It cannot press anything yet.</p>
{#if control.problem !== null}<p class="caption wrong" role="alert">{control.problem}</p>{/if}
<div class="foot">
  <FormButton tone={control.ready ? 'primary' : 'secondary'} fill busy={control.busy} aria-disabled={!control.ready} onclick={() => void control.turnOn()}>Turn on</FormButton>
</div>

<style>
  ol {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    margin: 0;
    padding: var(--space-4);
    list-style: none;
  }

  li {
    display: grid;
    grid-template-columns: var(--space-6) minmax(0, 1fr);
    gap: var(--space-3);
  }

  .number {
    display: grid;
    place-items: center;
    block-size: var(--space-6);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-pill);
    font-size: var(--text-sm);
  }

  .done {
    border-color: var(--status-up);
    color: var(--status-up);
  }

  .step {
    display: flex;
    flex-direction: column;
    align-items: start;
    gap: var(--space-2);
  }

  .step > :global(.download) {
    align-self: stretch;
  }

  strong {
    font-weight: var(--weight-medium);
  }

  p {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .caption {
    padding: 0 var(--space-4) var(--space-3);
  }

  .wrong {
    color: var(--status-down-text);
  }

  .foot {
    display: grid;
    padding: 0 var(--space-4) var(--space-4);
  }
</style>
