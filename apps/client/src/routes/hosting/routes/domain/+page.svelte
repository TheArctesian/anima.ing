<script lang="ts">
  import DomainStages from '$lib/hosting/domains/DomainStages.svelte';
  import { resolve } from '$app/paths';
  import { goto } from '$app/navigation';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Field from '$lib/forms/field/Field.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import MarkdownLink from '$lib/agent-threads/view/markdown/MarkdownLink.svelte';
  import { readDomains, reviewAddress } from '$lib/hosting/domains/api';
  import type { HostingDomainZonesQuery } from '$lib/hub/generated/graphql';
  import { useHub } from '$lib/hub/context';
  import { capabilities } from '$lib/platform/platform';

  const hub = useHub();
  const api = readDomains(hub);
  const inApp = capabilities().keyStore;
  let domain = $state('');
  let busy = $state(false);
  let problem = $state('');
  let issue = $state('');
  let review = $state('');
  let zones = $state<HostingDomainZonesQuery['hostingDomainZones'] | null>(null);

  async function refresh(): Promise<void> {
    const answer = await api.list();
    if (answer.ok) {
      zones = answer.value.hostingDomainZones;
      issue = '';
    } else {
      issue = answer.error.message;
    }
  }

  $effect(() => { void refresh(); });

  async function prepare(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (busy) return;
    busy = true;
    problem = '';
    review = '';
    const answer = await api.prepare(domain);
    busy = false;
    if (!answer.ok) {
      problem = answer.error.message;
      return;
    }
    const { id, reviewPath } = answer.value.prepareHostingDomainConnection;
    const address = reviewAddress(hub.address.origin, reviewPath, id);
    if (address === null) {
      problem = 'The Hub did not return a valid review address.';
    } else if (inApp) {
      review = address;
    } else {
      await goto(resolve('/hosting/routes/domain/[request]', { request: id }));
    }
  }
</script>

<div class="domains">
  <a href={resolve('/hosting/routes')}>Back to Routes</a>
  <DomainStages current="DNS zone" />
  <h2>Connect a domain</h2>
  <p>Choose the zone you manage. A signed-in operator confirms it in the Hub browser before reviewing DNS guidance.</p>
  <form onsubmit={prepare}>
    <h3>Manual DNS</h3>
    <p>Leave the zone blank to choose it during review. Preparing a connection makes no DNS changes.</p>
    <Field label="DNS zone (optional)">
      {#snippet children(link)}<Input {...link} mono bind:value={domain} maxlength={253} autocapitalize="none" spellcheck="false" placeholder="example.com" />{/snippet}
    </Field>
    <FormButton type="submit" tone="primary" {busy}>Prepare manual connection</FormButton>
  </form>
  {#if problem !== ''}<p role="alert">{problem}</p>{/if}
  {#if review !== ''}
    <div class="review" role="status">
      <MarkdownLink text="Review in browser" href={review} />
      <p>Sign in to this Hub if asked, then use this link to return to the request.</p>
    </div>
  {/if}
  <section aria-label="Manual zones">
    <header><h3>Manual zones</h3><FormButton size="sm" onclick={() => void refresh()}>Refresh</FormButton></header>
    {#if issue !== ''}<p role="alert">{issue}</p>
    {:else if zones === null}<p role="status">Reading manual zones…</p>
    {:else if zones.length === 0}<p>No manual zones selected yet.</p>
    {:else}
      <ul>
        {#each zones as zone (zone.id)}
          <li><a href={resolve('/hosting/routes/domain/[request]', { request: zone.id })}>{zone.zone}</a><span>Waiting for DNS proof</span></li>
        {/each}
      </ul>
    {/if}
  </section>
</div>

<style>
  .domains, form, section {
    display: grid;
    justify-items: start;
    gap: var(--space-3);
  }
  .domains { max-inline-size: 52rem; gap: var(--space-4); }
  h2, h3, p, ul { margin: 0; }
  h2 { font-size: var(--text-lg); }
  h3 { font-size: var(--text-md); }
  p, span { font-size: var(--text-sm); }
  form {
    box-sizing: border-box;
    padding: var(--space-5);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-lg);
    background: var(--surface-raised);
  }
  form :global(.field) { inline-size: min(100%, 28rem); min-inline-size: 0; }
  ul, header { inline-size: 100%; }
  li, header { justify-content: space-between; }
  li a { font-family: var(--font-mono); overflow-wrap: anywhere; }
  li span { display: inline-flex; align-items: center; gap: var(--space-2); }
  li span::before {
    content: '';
    inline-size: var(--space-2);
    block-size: var(--space-2);
    border-radius: var(--radius-pill);
    background: var(--status-unknown);
  }
  p, span { color: var(--text-secondary); }
  form, section { inline-size: 100%; }
  a { color: var(--accent); text-underline-offset: 0.15em; }
  .review { background: var(--surface-sunken); padding: var(--space-3); }
  .review p { margin-block-start: var(--space-2); }
  section { margin-block-start: var(--space-6); }
  header, li { display: flex; align-items: center; flex-wrap: wrap; gap: var(--space-3); }
  ul { padding-inline-start: 0; list-style: none; }
  li { padding-block: var(--space-2); border-block-start: var(--border-thin) solid var(--border-subtle); }
</style>
