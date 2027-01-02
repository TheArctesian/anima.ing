<script lang="ts">
  import { onMount } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Field from '$lib/forms/field/Field.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import { phoneLayout } from '$lib/nav/phone/layout.svelte';
  import type { OwnSignIn } from './sign-in.svelte';

  const { flow, vendor }: { flow: OwnSignIn; vendor: string } = $props();
  // The response disappears with this challenge, including on expiry or failure.
  let returned = $state('');
  let form = $state<HTMLFormElement>();

  onMount(() => { form?.querySelector('input')?.focus({ preventScroll: true }); });

  function submit(event: SubmitEvent): void {
    event.preventDefault();
    if (flow.takes(returned)) void flow.reply(returned);
  }

  /** A paste of the whole code needs no button; anything else that came in stays for the person to check. */
  function received(event: Event & { currentTarget: HTMLInputElement }): void {
    const value = event.currentTarget.value;
    if (event instanceof InputEvent && event.inputType === 'insertFromPaste' && flow.recognises(value)) void flow.reply(value);
  }

  function reveal(event: FocusEvent): void {
    const input = event.currentTarget;
    if (input instanceof HTMLInputElement && phoneLayout()) {
      input.scrollIntoView?.({ block: 'center', inline: 'nearest' });
    }
  }
</script>

<form bind:this={form} onsubmit={submit} autocomplete="off">
  <Field label="Approve it at {vendor}, then paste the code here">
    {#snippet children(link)}
      <Input {...link} type="password" bind:value={returned} oninput={received} onfocus={reveal} maxlength={1024} autocomplete="off" autocapitalize="off" spellcheck={false} />
    {/snippet}
  </Field>
  {#if returned === ''}
    <p>It finishes when you paste.</p>
  {:else}
    <FormButton type="submit" tone="primary" size="sm" aria-disabled={!flow.takes(returned)}>Finish sign-in</FormButton>
  {/if}
</form>

<style>
  form {
    display: grid;
    gap: var(--space-2);
    justify-items: start;
    max-inline-size: calc(var(--space-16) * 6);
  }

  form > :global(:first-child) {
    inline-size: 100%;
  }

  p {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }
</style>
