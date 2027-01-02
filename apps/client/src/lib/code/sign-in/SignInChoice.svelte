<script lang="ts">
  import type { SignInProgram } from '$lib/agent-threads/live/wire/sign-in';
  import type { LocalSignIn } from './local-sign-in.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import type { LinkOpening } from '$lib/sources/connect/browser';
  import { visitWith } from '../bots/runner/own/visit';
  import ProviderKeyForm from './ProviderKeyForm.svelte';
  import { KEYS, type Way, WAYS } from './ways';

  interface Props {
    flow: LocalSignIn;
    program: SignInProgram;
    /** The program is signed in now: this one comes beside it, or takes its place. */
    again?: boolean;
    opener?: (() => LinkOpening) | undefined;
  }

  const { flow, program, again = false, opener }: Props = $props();
  const ways = $derived(WAYS[program]);
  let typing = $state(false);

  /** Inside the click: a browser opens a tab, and takes a copy, only from there. */
  function start(way: Way): void {
    void flow.start(program, way.with, visitWith(way.givesCode, opener), again);
  }
</script>

{#if typing}
  <ProviderKeyForm onback={() => { typing = false; }} onsave={(way, key) => { typing = false; void flow.save(way, key); }} />
{:else if ways.length === 1}
  {#each ways as way (way.with)}
    <div><FormButton tone={again ? 'secondary' : 'primary'} size={again ? 'sm' : 'md'} onclick={() => { start(way); }}>{again ? 'Sign in again' : `Sign in with ${way.name}`}</FormButton></div>
  {/each}
{:else}
  <div class="choice" role="group" aria-label="Sign in with">
    {#each ways as way (way.with)}
      <button type="button" onclick={() => { start(way); }}>
        <span class="words"><span>{way.name}</span><small>{way.line}</small></span><Icon name="carbon:launch" size="sm" />
      </button>
    {/each}
    <button type="button" onclick={() => { typing = true; }}>
      <span class="words"><span>A key of another provider</span><small>{KEYS.slice(0, -1).map((each) => each.name).join(', ')} or {KEYS.at(-1)?.name}. They bill each request.</small></span><Icon name="carbon:chevron-right" size="sm" />
    </button>
  </div>
{/if}

<style>
  .choice {
    display: grid;
    border-radius: var(--radius-control);
    background: var(--surface-base);
    overflow: hidden;
  }

  .choice button {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    min-block-size: calc(var(--space-12) + var(--space-1));
    padding: var(--space-2) var(--space-3);
    border: 0;
    background: none;
    color: var(--text);
    font: inherit;
    text-align: start;
    cursor: pointer;
  }

  .choice button + button {
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  .choice button:hover {
    background: var(--surface-hover);
  }

  .choice button:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: calc(-1 * var(--border-focus));
  }

  .words {
    display: grid;
    flex: 1;
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  small {
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }
</style>
