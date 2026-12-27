<script lang="ts">
  import { MediaQuery } from 'svelte/reactivity';
  import { capabilities } from '$lib/platform/platform';
  import Menu from '../../../kit/Menu.svelte';
  import type { MenuEntry } from '../../../kit/menu';
  import TopBand from '../../../shell/TopBand.svelte';

  const { title, cloud = '', entries, onChoose }: { title: string; /** Who gets this conversation outside the machines of the person. */ cloud?: string; entries: readonly MenuEntry[]; onChoose: (id: string) => void } = $props();
  // Leave a readable title after reserving the mode switch and, on frameless windows, native controls.
  const separate = new MediaQuery(capabilities().framelessWindow ? 'width < 30rem' : 'width < 22rem');
</script>

{#snippet identity()}
  <div class="identity">
    <h1 title={title}>{title}</h1>
    {#if cloud !== ''}<span class="cloud">{cloud}</span>{/if}
    <div class="options">
      <Menu label="Chat options" face={{ icon: 'ellipsis' }} side={{ side: 'below', align: 'end' }} {entries} {onChoose} />
    </div>
  </div>
{/snippet}

<TopBand clearsWindowControls>
  {#if !separate.current}{@render identity()}{/if}
</TopBand>
{#if separate.current}
  <div class="below">{@render identity()}</div>
{/if}

<style>
  .identity { display: contents; }

  .below {
    display: flex;
    flex: none;
    align-items: center;
    padding-inline: var(--space-3);
  }

  .below h1 { flex: 1; }

  /* Media queries use the browser default text size. A larger in-app
     type scale can also put the title below the mode switch. */
  @container conversation (width < 22rem) {
    :global([data-switch-room] > [data-code-band]):has(.identity > .options) {
      block-size: auto;
      padding-block-start: var(--code-band);
      padding-inline: var(--space-3);
    }

    h1 { flex: 1; }
  }

  @container conversation (width < 19rem) {
    .identity:has(.cloud) {
      display: grid;
      flex: 1;
      min-inline-size: 0;
      grid-template-columns: minmax(0, 1fr) auto;
      align-items: center;
    }

    .options { grid-area: 1 / 2; }

    .identity .cloud {
      grid-column: 1 / -1;
      margin-inline-start: 0;
      white-space: normal;
      overflow-wrap: anywhere;
    }
  }

  h1 {
    min-inline-size: 0;
    margin: 0;
    overflow: hidden;
    font-size: var(--code-text-body);
    font-weight: var(--weight-medium);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .options {
    display: flex;
    flex: none;
    margin-inline-start: var(--space-1);
  }

  @media (any-pointer: coarse), (width < 40rem) {
    .options {
      --code-control-dense: var(--target-min-touch);
      --code-menu-item: var(--target-min-touch);
    }
  }

  .cloud {
    flex: none;
    margin-inline-start: var(--space-2);
    color: var(--text-secondary);
    font-size: var(--code-text-meta);
    white-space: nowrap;
  }
</style>
