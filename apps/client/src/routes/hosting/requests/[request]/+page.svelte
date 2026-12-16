<script lang="ts">
  import { resolve } from '$app/paths';
  import { page } from '$app/state';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import InstallReceipt from '$lib/hosting/requests/InstallReceipt.svelte';
  import { reviewApi, type Review } from '$lib/hosting/requests/api';
  import LoadingState from '$lib/states/LoadingState.svelte';
  import { useHub } from '$lib/hub/context';

  type View = { status: 'loading' } | { status: 'unavailable' } | { status: 'ready'; request: Review };

  const calls = reviewApi(useHub());
  let view = $state<View>({ status: 'loading' });
  let code = $state<string | number | null>('');
  let busy = $state(false);
  let failed = $state('');

  $effect(() => {
    const id = page.params['request'] ?? '';
    let current = true;
    view = { status: 'loading' };
    code = '';
    failed = '';
    void calls.read(id).then((result) => {
      if (!current) return;
      view = result.ok && result.value.hostingReview !== null
        ? { status: 'ready', request: result.value.hostingReview }
        : { status: 'unavailable' };
    });
    return () => { current = false; };
  });

  function expiry(iso: string): string {
    return new Intl.DateTimeFormat(undefined, { dateStyle: 'medium', timeStyle: 'short' }).format(new Date(iso));
  }

  function summary(request: Review): string {
    if (request.state === 'EXPIRED') return 'This request expired.';
    if (request.state === 'QUEUED') return 'The operator approved this install.';
    if (request.blocker === 'HOSTED_APPROVAL_UNAVAILABLE') return 'This hosted hub can track requests. Browser approval is unavailable.';
    return 'Confirm this recipe and target before queuing the install.';
  }

  async function approve(event: SubmitEvent, request: Review): Promise<void> {
    event.preventDefault();
    if (busy || typeof code !== 'string' || !/^[0-9]{6}$/.test(code)) return;
    busy = true;
    failed = '';
    const result = calls.approve({ id: request.id, revision: request.revision, recipeRevision: request.recipeRevision, totpCode: code });
    code = '';
    try {
      const outcome = await result;
      if (view.status !== 'ready' || view.request.id !== request.id) return;
      if (outcome.ok) view = { status: 'ready', request: outcome.value.approveHostingRequest };
      else {
        failed = outcome.error.code === 'FORBIDDEN'
          ? 'Approval was refused. Check your sign-in and use a fresh authenticator code.'
          : 'The hub could not approve this request. Reload it to check its current state.';
      }
    } finally {
      busy = false;
    }
  }
</script>

{#if view.status === 'loading'}
  <LoadingState label="Reading Hosting request" />
{:else if view.status === 'unavailable'}
  <section class="review" aria-label="Hosting request">
    <h2>Request unavailable</h2>
    <p>Open this request in the browser signed in to the operator who owns it.</p>
  </section>
{:else}
  {@const request = view.request}
  <section class="review" aria-labelledby="hosting-review-title">
    <header>
      <h2 id="hosting-review-title">{request.state === 'QUEUED' ? 'Catalogue install' : 'Review catalogue install'}</h2>
      <p>{summary(request)}</p>
    </header>
    {#if request.jobId !== null}
      {#key request.jobId}
        <InstallReceipt id={request.jobId} applicationId={request.applicationId} observe={() => calls.install(request)} />
      {/key}
    {/if}
    <dl class="target">
      <div><dt>Catalogue entry</dt><dd>{request.entryName} · {request.entryVersion}<code class="reference">{request.entryId}</code></dd></div>
      <div><dt>Machine</dt><dd><a href={resolve('/hosting/machines/[machine]', { machine: request.deviceId })}>{request.deviceName}</a><code class="reference">{request.deviceId}</code></dd></div>
    </dl>
    <dl class="references">
      {#if request.needsOpenToNetwork}
        <dt>Machine policy</dt><dd>This recipe publishes a network port and needs the machine's Open to the network setting.</dd>
      {/if}
      <dt>Recipe revision</dt><dd><code>{request.recipeRevision}</code></dd>
      <dt>Request</dt><dd><code>{request.id}</code></dd>
      <dt>Expires</dt><dd><time datetime={request.expiresAt}>{expiry(request.expiresAt)}</time></dd>
    </dl>
    {#if request.state === 'PENDING_REVIEW' && request.blocker === 'OPERATOR_APPROVAL_REQUIRED'}
      <form onsubmit={(event) => void approve(event, request)}>
        <div class="code">
          <label for="hosting-totp">Authenticator code</label>
          <Input id="hosting-totp" type="text" autocomplete="one-time-code" inputmode="numeric" pattern={'[0-9]{6}'} maxlength={6} bind:value={code} required mono />
        </div>
        <FormButton tone="primary" type="submit" {busy}>Approve and queue install</FormButton>
      </form>
    {/if}
    {#if failed !== ''}<p role="alert">{failed}</p>{/if}
  </section>
{/if}

<style>
  .review {
    container-type: inline-size;
    min-inline-size: 0;
    overflow-wrap: anywhere;
    padding: var(--space-4) var(--space-5);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-lg);
    background: var(--surface-raised);
  }

  header { margin-block-end: var(--space-4); }

  h2 {
    font-weight: var(--weight-medium);
    margin: 0;
    font-size: var(--text-lg);
  }

  p {
    margin-block: var(--space-1) 0;
    color: var(--text-secondary);
  }

  .target {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 16rem), 1fr));
    gap: var(--space-4);
    margin: var(--space-4) 0;
  }

  .target dd {
    font-size: var(--text-lg);
    font-weight: var(--weight-medium);
    margin-block-start: var(--space-1);
  }

  .references {
    padding-block-start: var(--space-4);
    border-block-start: var(--border-thin) solid var(--border-subtle);
    display: grid;
    grid-template-columns: minmax(8rem, 1fr) minmax(0, 3fr);
    gap: var(--space-3) var(--space-4);
    margin-block: var(--space-5) 0;
  }

  dt, code { font-size: var(--text-sm); font-weight: var(--weight-regular); }
  dt {
    color: var(--text-secondary);
  }

  dd {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .reference {
    display: block;
    color: var(--text-secondary);
  }

  a {
    color: var(--accent);
  }

  form {
    padding-block-start: var(--space-4);
    border-block-start: var(--border-thin) solid var(--border-subtle);
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--space-2);
    margin-block-start: var(--space-5);
  }

  .code {
    display: grid;
    gap: var(--space-1);
  }

  .code :global(input) {
    inline-size: 10rem;
  }

  @media (max-width: 500px) {
    .references {
      grid-template-columns: minmax(0, 1fr);
      row-gap: var(--space-2);
    }

    dd + dt {
      margin-block-start: var(--space-2);
    }
  }
</style>
