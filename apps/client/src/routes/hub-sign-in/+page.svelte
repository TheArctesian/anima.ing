<script lang="ts">
  import { onMount } from 'svelte';
  import { enterGateway, leftGateway, mayEnterByItself, unusedPage } from '$lib/hosted/gateway/here';
  import { press } from '$lib/motion/roles/press';

  // A hosted hub has no password that a person knows (HMD-038), so this sign-in page has no form (HMD-059, HMD-063).
  const left = leftGateway();
  // An open page that no person used waits for the person too (SF-239).
  const unused = !left && unusedPage();
  let going = $state(false);

  function enter(): void {
    going = true;
    enterGateway();
  }

  onMount(() => {
    if (mayEnterByItself()) enter();
  });
</script>

<svelte:head><title>Sign in · Anima.ing</title></svelte:head>

<main>
  <div class="panel">
    {#if left}
      <h1>Signed out</h1>
      <p>This browser is signed out of your hub.</p>
    {:else if unused && !going}
      <h1>Signed out</h1>
      <p>This browser was signed out because the page was not in use.</p>
    {:else if going}
      <h1>Signing in</h1>
      <p>Your hub is opening.</p>
    {:else}
      <h1>Sign in again</h1>
      <p>Your hub could not open a session for this browser.</p>
    {/if}
    <button type="button" tabindex="0" disabled={going} onclick={enter} {@attach press()}>{left || unused ? 'Sign in' : 'Try again'}</button>
  </div>
</main>

<style>
  main {
    display: grid;
    place-items: center;
    min-block-size: 100dvh;
    padding: var(--space-6);
    box-sizing: border-box;
  }

  /* The first run's column (operator, 2026-12-04): centred text, a compact heading, one filled button. */
  .panel {
    display: grid;
    gap: var(--space-4);
    inline-size: min(100%, calc(var(--space-16) * 6));
    text-align: center;
  }

  h1 {
    margin: 0;
    font-size: var(--text-2xl);
    font-weight: var(--weight-medium);
    line-height: var(--leading-tight);
  }

  p {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  button {
    block-size: var(--control-lg);
    border: 0;
    border-radius: var(--radius-md);
    background: var(--accent);
    color: var(--on-accent);
    font: inherit;
    font-weight: var(--weight-medium);
    cursor: pointer;
  }

  button:disabled {
    opacity: var(--opacity-disabled);
    cursor: default;
  }

  @media (hover: hover) {
    button:not(:disabled):hover {
      background: var(--accent-hover);
    }
  }
</style>
