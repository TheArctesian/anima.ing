<script lang="ts">
  import { pageTitle } from '$lib/page/title';
  import { usePage } from '$lib/page/workspace/context';
  import Odometer from '$lib/motion/odometer/Odometer.svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import { press } from '$lib/motion/roles/press';
  import { tallyQuery, type Tally } from '../list/look';
  import type { ListQuery } from '../query';
  import { NAME_DEBOUNCE_MS, debounced } from '../toolbar/toolbar';
  import '$lib/nav/phone/head.css';
  import './list.css';

  const page = usePage();

  interface Props {
    tally: Tally;
    query: ListQuery;
    onQueryChange: (query: ListQuery) => void;
    onAddDevice: () => void;
  }

  const { tally, query, onQueryChange, onAddDevice }: Props = $props();
  const only = $derived(query.statuses.length === 1 ? query.statuses[0] : null);
  let text = $state('');
  const send = debounced(() => {
    onQueryChange({ ...query, name: text });
  }, NAME_DEBOUNCE_MS);

  /** The URL is the truth: Back, Forward and "Clear filters" change the name from outside. */
  $effect(() => {
    text = query.name;
    send.cancel();
  });
  $effect(() => send.cancel);
</script>

<svelte:head>{#if page.active}<title>{pageTitle('Devices')}</title>{/if}</svelte:head>

<!-- Keep the page heading available to screen readers without a separate title row. -->
<div class="phone-devices-head">
  <h1>Devices</h1>
  <div class="device-actions">
    <label class="phone-search" role="search">
      <span class="label">Search by name</span>
      <span class="search-icon"><Icon name="carbon:search" size="lg" /></span>
      <input
        type="search"
        placeholder="Search"
        value={text}
        oninput={(event) => {
          text = event.currentTarget.value;
          send();
        }}
      />
    </label>
    <!-- tabindex="0": WebKit skips plain buttons when Tab is pressed unless they are focusable (NAV-005). -->
    <button type="button" class="phone-head-button" tabindex="0" aria-label="Add device" onclick={onAddDevice} {@attach press()}><Icon name="carbon:add" size="lg" /></button>
  </div>
  {#if tally.parts.length > 1 || only !== null}
    <div class="tally" role="group" aria-label="Show devices by status">
      {#each tally.parts as part (part.status)}
        <button type="button" tabindex="0" aria-pressed={only === part.status} onclick={() => {
          send.cancel();
          onQueryChange(tallyQuery({ ...query, name: text }, part.status));
        }}>
          <span class="dot {part.status.toLowerCase()}" aria-hidden="true"></span><b><Odometer value={part.count} /></b>{part.words.replace(/^./, (first) => first.toUpperCase())}
        </button>
      {/each}
    </div>
  {/if}
</div>
