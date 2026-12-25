<script lang="ts">
  import { tick } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Field from '$lib/forms/field/Field.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import type { LinkApi, LinkInvite } from './api';
  import { inviteFailure, secondsLeft } from './devices';
  import InviteCode from './InviteCode.svelte';

  interface Props {
    api: Pick<LinkApi, 'invite'>;
    /** The time for the countdown (CQ-021). */
    now: Date;
    onmade?: () => void;
  }

  const { api, now, onmade }: Props = $props();
  let name = $state('');
  let problem = $state<string | null>(null);
  let busy = $state(false);
  /** The invite on screen, dropped by "Make another" (LOG-007). */
  let made = $state<{ invite: LinkInvite; name: string } | null>(null);

  let form: HTMLFormElement | undefined = $state();
  let resultPanel: HTMLDivElement | undefined = $state();

  // When expiry removes Copy, keep keyboard focus inside this dialog.
  $effect.pre(() => {
    if (!made || !resultPanel || secondsLeft(made.invite.expiresAt, now) > 0) return;
    if (resultPanel.contains(document.activeElement)) {
      resultPanel.querySelector<HTMLButtonElement>(':scope > button')?.focus();
    }
  });

  async function make(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (busy) return;
    const chosen = name.trim();
    if ([...chosen].length > 64) {
      problem = 'Use up to 64 visible characters for the name.';
      return;
    }
    busy = true;
    problem = null;
    const result = await api.invite(chosen);
    busy = false;
    if (!result.ok) {
      problem = inviteFailure(result.error);
      return;
    }
    const moveFocus = form?.querySelector(':focus-visible') != null;
    made = { invite: result.value, name: chosen };
    onmade?.();
    await tick();
    if (moveFocus) resultPanel?.querySelector('button')?.focus();
    else resultPanel?.scrollIntoView?.({ block: 'start' });
  }

  function another(event: MouseEvent): void {
    made = null;
    name = '';
    if (event.detail === 0) void tick().then(() => form?.querySelector('input')?.focus());
  }
</script>

{#if made === null}
  <form bind:this={form} onsubmit={make} novalidate>
    <Field label="Device name (optional)" constraint="The device supplies its own name when left blank." error={problem ?? undefined}>
      {#snippet children(link)}<Input {...link} autocomplete="off" spellcheck="false" maxlength={64} bind:value={name} />{/snippet}
    </Field>
    <FormButton type="submit" tone="primary" busy={busy}>Make invite</FormButton>
  </form>
{:else}
  <div class="made" bind:this={resultPanel}>
    <InviteCode invite={made.invite} name={made.name} {now} />
    <FormButton onclick={another}>Make another</FormButton>
  </div>
{/if}

<style>
  form,
  .made {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    min-inline-size: 0;
    justify-self: stretch;
    overflow-wrap: anywhere;
    gap: var(--space-3);
    justify-items: start;
  }

  :is(form, .made) > :global(button) {
    max-inline-size: 100%;
    block-size: auto;
    min-block-size: var(--control-md);
    white-space: normal;
  }

  @media (pointer: coarse), (max-width: 767.98px) {
    :is(form, .made) :global(button) { min-block-size: var(--target-min-touch); }
  }

  form :global(.field),
  .made > :global(:first-child) {
    justify-self: stretch;
  }
</style>
