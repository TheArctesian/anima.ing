<script lang="ts">
  import { tick } from 'svelte';
  import Field from '$lib/forms/field/Field.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import Segmented from '$lib/forms/segmented/Segmented.svelte';
  import ErrorState from '$lib/states/ErrorState.svelte';
  import LoadingState from '$lib/states/LoadingState.svelte';
  import Notice from '$lib/states/Notice.svelte';
  import type { ApplicationRouteAccess, ApplicationRouteKind } from '$lib/hub/generated/graphql';
  import { isStream } from '../route';
  import { KIND_CHOICES, kindOff, protocols } from './draft';
  import type { RouteAdding } from './store.svelte';
  import RouteReview from './RouteReview.svelte';
  import NameField from './NameField.svelte';
  import TargetChoice from './TargetChoice.svelte';

  /** Add a route (tasks H21 and H40; mockup routes, Frames 2 and 4). The hub checks the name, the ports and the address. */
  interface Props {
    adding: RouteAdding;
    /** The domains of the connected DNS accounts, and the one to start with. */
    domains?: readonly string[];
    domain?: string;
    oncancel: () => void;
  }

  const { adding, domains = [], domain = '', oncancel }: Props = $props();
  const kinds = $derived(KIND_CHOICES.filter(({ kind }) => kindOff(kind, adding.hosted) === null).map(({ kind, label }) => ({ value: kind, label })));
  const kindLine = $derived(KIND_CHOICES.find(({ kind }) => kind === adding.draft.kind)?.line ?? '');
  const stream = $derived(isStream(adding.draft.kind));
  const lacks = $derived(adding.tried ? (adding.lacks ?? '') : '');
  const next = $derived(domains.length > 0
    ? 'Next, Anima shows you the DNS record to add.'
    : adding.hosted ? 'Then the hub gives the DNS records to add.' : 'The hub refuses the add when your account has no second factor.');
  const ACCESS = [
    { value: 'PRIVATE', label: 'Private' },
    { value: 'PUBLIC', label: 'Public' },
  ] as const;
  $effect(() => {
    void adding.load();
  });

  let form = $state<HTMLFormElement>();

  async function edit(): Promise<void> {
    adding.edit();
    await tick();
    form?.querySelector<HTMLElement>('[role="radio"][aria-checked="true"]')?.focus();
  }

  function submit(event: SubmitEvent): void {
    event.preventDefault();
    void adding.submit();
  }
</script>

{#if adding.status === 'failed'}
  <ErrorState message={adding.problem} onRetry={() => void adding.load()} />
{:else if adding.status === 'loading'}
  <LoadingState label="Reading the applications of your machines" />
{:else}
  <form bind:this={form} class="form" onsubmit={submit} novalidate>
    {#if adding.review !== null}
      <RouteReview review={adding.review} />
    {:else}
      <fieldset aria-label="Route settings" disabled={adding.sending}>
        <div class="kind">
          <Segmented label="Kind" options={kinds} value={adding.draft.kind} onchange={(kind: ApplicationRouteKind) => { adding.chooseKind(kind); }} />
          <p class="sec">{kindLine}</p>
          {#if adding.hosted}<p class="sec">TCP and UDP streams: {kindOff('TCP_STREAM', true)}</p>{/if}
        </div>
        <NameField name={adding.draft.name} {domains} {domain} onchange={(name) => { adding.change({ name }); }} />
        <TargetChoice {adding} />
        {#if adding.draft.kind === 'REDIRECT'}
          <Field label="Redirect to" constraint="One https:// address. Nothing of a request is added to it.">
            {#snippet children(link)}<Input {...link} mono spellcheck="false" autocapitalize="off" placeholder="https://" value={adding.draft.redirectTo} oninput={(event) => { adding.change({ redirectTo: event.currentTarget.value }); }} />{/snippet}
          </Field>
        {/if}
        {#if stream}
          <Field label="Port of the hub" constraint="From the stream range that you set; not below 1024. The hub refuses a reserved port.">
            {#snippet children(link)}<Input {...link} mono inputmode="numeric" value={adding.draft.listenPort} oninput={(event) => { adding.change({ listenPort: event.currentTarget.value }); }} />{/snippet}
          </Field>
          <Field label="Protocol" constraint="A public stream needs a protocol with its own sign-in and TLS.">
            {#snippet children(link)}
              <Select {...link} value={adding.draft.protocol} onchange={(event) => { adding.change({ protocol: event.currentTarget.value }); }}>
                <option value="">None</option>
                {#each protocols(adding.draft.kind) as protocol (protocol)}<option value={protocol}>{protocol}</option>{/each}
              </Select>
            {/snippet}
          </Field>
        {/if}
        <div class="access">
          <Segmented label="Access" options={ACCESS} value={adding.draft.access} onchange={(access: ApplicationRouteAccess) => { adding.change({ access }); }} />
          <p class="sec">{adding.draft.access === 'PRIVATE' ? 'Only your devices on the network of Anima reach it.' : 'Anyone on the internet, once the machine gives its consent.'}</p>
        </div>
      </fieldset>
    {/if}
    {#if adding.refusal !== ''}<Notice tone="error" title="The hub did not add the route" line={adding.refusal} />{/if}
    {#if adding.review === null}<p class="sec" role="status">{lacks === '' ? next : lacks}</p>{/if}
    <div class="toolbar">
      {#if adding.review !== null}
        <FormButton onclick={() => void edit()} disabled={adding.sending}>Back to edit</FormButton>
        <div class="grow"></div>
        <FormButton type="submit" tone="primary" busy={adding.sending}>Add route</FormButton>
      {:else}
        <FormButton onclick={oncancel} disabled={adding.sending}>Cancel</FormButton>
        <div class="grow"></div>
        <FormButton type="submit" tone="primary" busy={adding.sending}>{adding.draft.kind === 'WEB' ? 'Add route' : 'Review route'}</FormButton>
      {/if}
    </div>
  </form>
{/if}

<style>
  .toolbar {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    flex-wrap: wrap;
  }

  .grow {
    flex: 1 1 auto;
    min-inline-size: 0;
  }

  .form,
  fieldset,
  .kind,
  .access {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  fieldset {
    min-inline-size: 0;
    margin: 0;
    padding: 0;
    border: 0;
  }

  .form, fieldset {
    gap: var(--space-4);
  }

  .sec {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .form :global([role="radiogroup"]) {
    flex-wrap: wrap;
    max-inline-size: 100%;
    block-size: auto;
  }

  .form :global([role="radio"]) {
    flex: 1 1 auto;
    justify-content: center;
    min-block-size: calc(var(--control-md) - var(--space-2));
  }

  .form :global(:is(.field input, .select)) { inline-size: 100%; }

  @media (max-width: 767.98px) {
    .form :global(button) {
      min-block-size: var(--target-min-touch);
      max-inline-size: 100%;
      block-size: auto;
      white-space: normal;
      overflow-wrap: anywhere;
    }
    .form :global([role="radio"]) { min-block-size: var(--target-min-touch); }
    .form { --control-md: var(--target-min-touch); }
  }
</style>
