<script lang="ts">
  import { onMount } from 'svelte';
  import type { RouteReview } from './store.svelte';

  const { review }: { review: RouteReview } = $props();
  const input = $derived(review.input);
  const redirect = $derived(input.kind === 'REDIRECT');
  const transport = $derived(input.kind === 'UDP_STREAM' ? 'UDP' : 'TCP');
  const exposure = $derived(input.access === 'PUBLIC' ? 'Public · internet' : 'Private · Anima network');
  let heading: HTMLHeadingElement;

  onMount(() => { heading.focus(); });
</script>

<section class="review" aria-labelledby="route-review">
  <div class="summary">
    <h4 id="route-review" bind:this={heading} tabindex="-1">Review {redirect ? 'redirect' : `${transport} stream`}</h4>
    <p>{redirect
      ? 'The Hub returns this fixed HTTPS destination. Requests do not go to the associated application.'
      : `The Hub forwards ${transport} on the selected port. The application handles encryption and sign-in.`}</p>
    {#if input.kind === 'UDP_STREAM'}
      <p>UDP requires a direct network path from the Hub to the machine.</p>
    {/if}
  </div>
  <dl>
    <div class="fact"><dt>Name</dt><dd class="value">{input.name}</dd></div>
    <div class="fact"><dt>Access</dt><dd>{exposure}</dd></div>
    <div><dt>Application</dt><dd>{review.target.name}</dd><dd class="value id">{input.applicationId}</dd></div>
    <div><dt>Machine</dt><dd>{review.target.machine}</dd><dd class="value id">{input.deviceId}</dd></div>
    {#if redirect}
      <div class="wide"><dt>HTTPS destination</dt><dd class="value">{input.redirectTo}</dd></div>
    {:else}
      <div class="fact"><dt>Hub listen port</dt><dd class="value">{input.listenPort}</dd></div>
      <div class="fact"><dt>Application port</dt><dd class="value">{input.port}</dd></div>
      <div class="fact"><dt>Protocol</dt><dd>{input.protocol ?? 'None specified'}</dd></div>
    {/if}
  </dl>
  <p>{redirect
    ? 'The route starts pending. The Hub checks the name and destination when you add it.'
    : 'The route starts pending. The Hub checks the listen range and conflicts when you add it.'}</p>
</section>

<style>
  .review, .summary {
    display: grid;
    gap: var(--space-3);
  }

  .review {
    overflow-wrap: anywhere;
    padding: var(--space-4);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
  }

  .summary {
    gap: var(--space-1);
  }

  h4, p, dl, dd {
    margin: 0;
  }

  h4 {
    font-size: var(--text-lg);
  }

  p, dt, .id {
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  dl {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, calc(var(--space-16) * 3)), 1fr));
    gap: var(--space-3) var(--space-6);
  }

  .wide {
    grid-column: 1 / -1;
  }

  .value {
    font-family: var(--font-mono);
    overflow-wrap: anywhere;
  }
  @media (max-width: 767.98px) {
    .review { padding: var(--space-3); gap: var(--space-2); }
    h4 { scroll-margin-block-start: var(--space-3); }
    dl { row-gap: var(--space-2); }

    .fact {
      display: flex;
      flex-wrap: wrap;
      align-items: baseline;
      justify-content: space-between;
      column-gap: var(--space-2);
    }
  }
</style>
