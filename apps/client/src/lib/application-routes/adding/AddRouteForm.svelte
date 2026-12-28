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
  import TargetChoice from './TargetChoice.svelte';

  /** Add a route (tasks H21 and H40; mockup routes, Frames 2 and 4). The hub checks the name, the ports and the address. */
  const { adding, oncancel }: { adding: RouteAdding; oncancel: (event: MouseEvent) => void } = $props();
  const kinds = $derived(KIND_CHOICES.filter(({ kind }) => kindOff(kind, adding.hosted) === null).map(({ kind, label }) => ({ value: kind, label })));
  const kindLine = $derived(KIND_CHOICES.find(({ kind }) => kind === adding.draft.kind)?.line ?? '');
  const stream = $derived(isStream(adding.draft.kind));
  const lacks = $derived(adding.tried ? (adding.lacks ?? '') : '');
  const ACCESS = [
    { value: 'PRIVATE', label: 'Private' },
    { value: 'PUBLIC', label: 'Public' },
  ] as const;
  let heading: HTMLHeadingElement;
  let error: HTMLDivElement | undefined = $state();
  $effect(() => {
    void readTargets();
  });

  async function readTargets(event?: MouseEvent): Promise<void> {
    const title = heading;
    if (!event?.detail) title.focus();
    await adding.load();
    await tick();
    // Do not reclaim focus from navigation or a different draft after a slow inventory read.
    if (!title.isConnected || document.activeElement !== title) return;
    (error?.querySelector('button') ?? selectedKind())?.focus();
  }

  let form = $state<HTMLFormElement>();

  function selectedKind() {
    return form?.querySelector<HTMLElement>('[role="radio"][aria-checked="true"]');
  }

  async function edit(): Promise<void> {
    adding.edit();
    await tick();
    selectedKind()?.focus();
  }

  async function submit(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    const field = document.activeElement;
    const draft = adding;
    await draft.submit();
    // Disabling the fieldset releases focus when Enter submits the Web name.
    if (draft.refusal === '' || !(field instanceof HTMLInputElement)) return;
    await tick();
    if (!form?.contains(field)) return;
    if (document.activeElement === document.body) field.focus({ preventScroll: true });
    if (document.activeElement === field) field.scrollIntoView({ block: 'center' });
  }
</script>

<div class="toolbar">
  <nav class="crumb" aria-label="Breadcrumb">
    <button type="button" class="back" disabled={adding.sending} onclick={oncancel}>Routes</button>
    <span aria-hidden="true">/</span>
    <h3 bind:this={heading} tabindex="-1">Add a route</h3>
  </nav>
</div>

{#if adding.status === 'failed'}
  <div bind:this={error}><ErrorState message={adding.problem} onRetry={readTargets} /></div>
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
        <div class="cols">
          <div class="col"><TargetChoice {adding} /></div>
          <div class="col">
            <Field label="Name" constraint="A name of a domain that you own. Not a wildcard, not a name of the hub.">
              {#snippet children(link)}<Input {...link} mono spellcheck="false" autocapitalize="off" placeholder="wiki.example.com" value={adding.draft.name} oninput={(event) => { adding.change({ name: event.currentTarget.value }); }} />{/snippet}
            </Field>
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
          </div>
        </div>
      </fieldset>
    {/if}
    {#if adding.refusal !== ''}<Notice tone="error" title="The hub did not add the route" line={adding.refusal} />{/if}
    <div class="toolbar">
      {#if adding.review !== null}
        <div class="grow"></div>
        <FormButton onclick={() => void edit()} disabled={adding.sending}>Back to edit</FormButton>
        <FormButton type="submit" tone="primary" busy={adding.sending}>Add route</FormButton>
      {:else}
        <p class="sec grow" role="status">{lacks === '' ? (adding.hosted ? 'Then the hub gives the DNS records to add.' : 'The hub refuses the add when your account has no second factor.') : lacks}</p>
        <FormButton onclick={oncancel} disabled={adding.sending}>Cancel</FormButton>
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

  .crumb {
    display: flex;
    align-items: baseline;
    gap: var(--space-2);
  }

  h3 {
    margin: 0;
    font-size: var(--text-lg);
    font-weight: 400;
  }

  .back {
    padding: 0;
    border: 0;
    background: none;
    color: var(--accent);
    font: inherit;
    cursor: pointer;
  }

  h3:focus-visible, .back:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
  }

  .form,
  fieldset,
  .col,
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

  .cols {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, calc(var(--space-16) * 4)), 1fr));
    gap: var(--space-6);
  }

  .col {
    gap: var(--space-3);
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
    min-block-size: calc(var(--control-md) - var(--space-2));
  }

  .crumb, .col {
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  @media (max-width: 767.98px) {
    .form :global(button), .back {
      min-block-size: var(--target-min-touch);
      max-inline-size: 100%;
      block-size: auto;
      white-space: normal;
      overflow-wrap: anywhere;
    }
    .form :global([role="radio"]) { min-block-size: var(--target-min-touch); }
    .form { --control-md: var(--target-min-touch); }
    .toolbar > .grow { flex-basis: 100%; }
    .toolbar > .grow:empty { display: none; }
  }
</style>
