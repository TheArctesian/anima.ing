<script lang="ts">
  import { resolve } from '$app/paths';
  import { page } from '$app/state';
  import { tick } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import LoadingState from '$lib/states/LoadingState.svelte';
  import { useHub } from '$lib/hub/context';
  import {
    thresholdApi,
    type DeviceThresholdReceipt,
    type DeviceThresholdReview,
  } from './api';
  import { exactUuid, formatBasisPoints, formatMoment, operationLabel } from './words';

  const calls = thresholdApi(useHub());
  const title = $props.id();
  const device = $derived(page.params['machine'] ?? '');
  const requestId = $derived(page.params['request'] ?? '');
  let review = $state.raw<DeviceThresholdReview | null>(null);
  let receipt = $state.raw<DeviceThresholdReceipt | null>(null);
  let loading = $state(true);
  let submitting = $state(false);
  let readAfterWrite = $state(false);
  let heading = $state<HTMLElement | null>(null);
  let sequence = 0;

  function matches(value: DeviceThresholdReceipt, expectedDevice: string, expectedRequest: string): boolean {
    return value.deviceId === expectedDevice && value.id === expectedRequest && exactUuid(value.revision);
  }

  function approvesProposal(saved: DeviceThresholdReceipt, proposed: DeviceThresholdReceipt): boolean {
    return matches(saved, proposed.deviceId, proposed.id) && saved.state === 'APPROVED'
      && saved.revision === proposed.revision && saved.operation === proposed.operation;
  }

  function current(expectedDevice: string, expectedRequest: string, ticket: number): boolean {
    return sequence === ticket && device === expectedDevice && requestId === expectedRequest;
  }

  async function load(expectedDevice: string, expectedRequest: string): Promise<void> {
    const ticket = ++sequence;
    loading = true;
    submitting = false;
    readAfterWrite = false;
    review = null;
    receipt = null;
    try {
      if (!exactUuid(expectedDevice) || !exactUuid(expectedRequest)) return;
      const answer = await calls.review(expectedRequest);
      if (!current(expectedDevice, expectedRequest, ticket) || !answer.ok) return;
      const proposal = answer.value.deviceThresholdReview;
      if (!matches(proposal.request, expectedDevice, expectedRequest)) return;
      review = proposal;
      if (proposal.request.state === 'APPROVED') receipt = proposal.request;
    } finally {
      if (current(expectedDevice, expectedRequest, ticket)) loading = false;
    }
  }

  $effect(() => {
    const targetDevice = device;
    const targetRequest = requestId;
    void load(targetDevice, targetRequest);
    return () => { sequence += 1; };
  });

  async function confirm(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    const snapshot = review;
    const expectedDevice = device;
    const expectedRequest = requestId;
    if (submitting || readAfterWrite || snapshot === null || snapshot.approvalIntent === null
      || snapshot.request.state !== 'PENDING' || !matches(snapshot.request, expectedDevice, expectedRequest)) return;

    const ticket = ++sequence;
    submitting = true;
    review = { ...snapshot, approvalIntent: null };
    try {
      const answer = await calls.approve(expectedRequest, snapshot.request.revision, snapshot.approvalIntent);
      if (!current(expectedDevice, expectedRequest, ticket)) return;
      const saved = answer.ok ? answer.value.approveDeviceThresholdChange : null;
      if (saved && approvesProposal(saved, snapshot.request)) {
        receipt = saved;
        await tick();
        if (current(expectedDevice, expectedRequest, ticket)) heading?.focus();
      } else {
        readAfterWrite = true;
      }
    } finally {
      if (current(expectedDevice, expectedRequest, ticket)) submitting = false;
    }
  }
</script>

<section class="review" aria-labelledby={title}>
  {#if exactUuid(device)}
    <a class="back" href={resolve('/hosting/machines/[machine]', { machine: device })}>Back to machine</a>
  {/if}

  {#if loading}
    <LoadingState label="Reading threshold proposal" />
  {:else if review === null}
    <h2 id={title}>Threshold review unavailable</h2>
    <p>Open this request in the signed-in Hub browser for the exact device.</p>
    <FormButton tone="ghost" onclick={() => void load(device, requestId)}>Read again</FormButton>
  {:else if receipt}
    <h2 id={title} tabindex="-1" bind:this={heading}>Threshold change approved</h2>
    <p>{operationLabel(receipt.operation)}</p>
    <dl>
      <div><dt>Request</dt><dd class="identifier">{receipt.id}</dd></div>
      <div><dt>Rule</dt><dd class="identifier">{receipt.ruleId ?? '—'}</dd></div>
      <div><dt>Updated revision</dt><dd class="identifier">{receipt.ruleRevision ?? '—'}</dd></div>
    </dl>
  {:else}
    <h2 id={title}>{operationLabel(review.request.operation)}</h2>
    <dl>
      <div><dt>Device</dt><dd class="identifier">{review.request.deviceId}</dd></div>
      <div><dt>Request</dt><dd class="identifier">{review.request.id}</dd></div>
      {#if review.metric}
        <div><dt>Metric</dt><dd>{review.metric === 'CPU' ? 'CPU' : 'Memory'}</dd></div>
      {/if}
      {#if review.proposedThresholdBasisPoints !== null}
        <div><dt>Proposed threshold</dt><dd>{formatBasisPoints(review.proposedThresholdBasisPoints)}</dd></div>
      {/if}
      {#if review.previousThresholdBasisPoints !== null}
        <div><dt>Current threshold</dt><dd>{formatBasisPoints(review.previousThresholdBasisPoints)}</dd></div>
      {/if}
      {#if review.request.ruleId}
        <div><dt>Rule</dt><dd class="identifier">{review.request.ruleId}</dd></div>
      {/if}
      {#if review.request.operation === 'MUTE'}
        <div><dt>Mute until</dt><dd>{formatMoment(review.proposedMuteUntil)}</dd></div>
      {/if}
      {#if review.request.operation === 'CLEAR_MUTE'}
        <div><dt>Current mute ends at</dt><dd>{formatMoment(review.previousMuteUntil)}</dd></div>
      {/if}
      {#if review.destinationIds.length > 0}
        <div class="destinations">
          <dt>Disposable destinations</dt>
          <dd>
            <ul>
              {#each review.destinationIds as destination (destination)}
                <li class="identifier">{destination}</li>
              {/each}
            </ul>
          </dd>
        </div>
      {/if}
      <div><dt>Proposal expires at</dt><dd>{formatMoment(review.request.expiresAt)}</dd></div>
    </dl>

    {#if review.request.state === 'INELIGIBLE'}
      <p role="status">The Hub restarted after preparation. Prepare a new request.</p>
    {:else if review.request.state === 'EXPIRED'}
      <p role="status">This proposal expired. Prepare a new request.</p>
    {:else if readAfterWrite || (!submitting && review.approvalIntent === null)}
      <p role="status">Read the saved result before confirming again.</p>
      <FormButton tone="ghost" onclick={() => void load(device, requestId)}>Read request</FormButton>
    {:else}
      <form onsubmit={confirm}>
        <FormButton tone="primary" type="submit" disabled={submitting || review.approvalIntent === null}>
          {submitting ? 'Confirming…' : 'Confirm threshold change'}
        </FormButton>
      </form>
    {/if}
  {/if}
</section>

<style>
  .review {
    max-inline-size: 48rem;
    padding: clamp(var(--space-4), 3vw, var(--space-7));
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-lg);
  }

  .back {
    display: inline-block;
    color: var(--accent);
    margin-block-end: var(--space-4);
  }

  h2, dd, ul {
    margin: 0;
  }

  h2 {
    font-size: var(--text-xl);
    font-weight: var(--weight-medium);
  }

  dl {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-4);
    margin: var(--space-5) 0;
  }

  dt, p {
    color: var(--text-secondary);
  }

  dt {
    font-size: var(--text-sm);
  }

  .identifier {
    font-family: var(--font-mono);
    overflow-wrap: anywhere;
  }

  .destinations {
    grid-column: 1 / -1;
  }

  ul {
    padding-inline-start: var(--space-5);
  }

  @media (max-width: 540px) {
    dl {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
