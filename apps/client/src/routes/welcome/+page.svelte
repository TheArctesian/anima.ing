<script lang="ts">
  import { onMount } from 'svelte';
  import { resolve } from '$app/paths';
  import { localHubCarried } from '$lib/desktop/local-hub/shell';
  import { press } from '$lib/motion/roles/press';
  import { capabilities } from '$lib/platform/platform';
  import { firstRunChoices } from './welcome';

  const { localHub, deviceLink, cloudAccount } = capabilities();
  /** Unknown until the shell answers; "Create" stays hidden until then. */
  let carried = $state(false);
  const choices = $derived(firstRunChoices({ deviceLink, cloudAccount, localHub, carried }));
  let title: HTMLElement | undefined = $state();

  onMount(() => {
    title?.focus();
    if (localHub) void localHubCarried().then((answer) => (carried = answer));
  });
</script>

<svelte:head><title>Welcome – Anima.ing</title></svelte:head>

<!--
  The first screen of the first run (FRN-001, HMD-022): every way to reach a hub in one column, after Linear's sign-in.
  The first way this device can use is the one filled button; the others are outlined; making a hub here is a quiet link.
  Ways this device cannot use are left out, and one line says why.
-->
<h1 tabindex="-1" bind:this={title}>Sign in to Anima.ing</h1>
<p class="lead">Choose how this device reaches your hub.</p>

<div class="ways">
  {#each choices.ways as way, index (way.id)}
    <a class={['button', index === 0 ? 'primary' : 'secondary']} href={resolve(way.href)} {@attach press()}>{way.title}</a>
  {/each}
</div>

{#if choices.create !== null}
  <a class="quiet" href={resolve(choices.create.href)}>{choices.create.title}</a>
{/if}
{#if choices.note !== null}<p class="note">{choices.note}</p>{/if}
{#if choices.signUp !== null}
  <p class="foot">No account? <a href={resolve(choices.signUp)}>Sign up</a></p>
{/if}

<style>
  h1:focus-visible,
  a:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
  }

  .lead {
    margin: 0 0 var(--space-2);
    color: var(--text-secondary);
  }

  .ways {
    display: grid;
    gap: var(--space-3);
  }

  .button {
    box-sizing: border-box;
    display: flex;
    align-items: center;
    justify-content: center;
    min-block-size: var(--control-lg);
    padding: 0 var(--space-4);
    border: var(--border-thin) solid transparent;
    border-radius: var(--radius-control);
    color: var(--text);
    font-weight: var(--weight-medium);
    text-align: center;
    text-decoration: none;
    transition: background-color var(--duration-fast) var(--ease-enter);
  }

  .primary {
    background: var(--accent);
    color: var(--on-accent);
  }

  .secondary {
    border-color: var(--border-strong);
  }

  @media (hover: hover) {
    .primary:hover {
      background: var(--accent-hover);
    }

    .secondary:hover {
      background: var(--surface-hover);
    }
  }

  .quiet {
    justify-self: center;
    margin-block-start: var(--space-2);
    padding-block-start: var(--space-4);
    border-block-start: var(--border-thin) solid var(--border-subtle);
    inline-size: 100%;
    color: var(--text-secondary);
    font-size: var(--text-sm);
    text-align: center;
    text-decoration: none;
  }

  .quiet:hover {
    color: var(--text);
  }

  .note,
  .foot {
    margin: 0;
    color: var(--text-tertiary);
    font-size: var(--text-sm);
    text-align: center;
  }

  .foot a {
    color: var(--accent);
  }
</style>
