<script lang="ts">
  import Field from '$lib/forms/field/Field.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import type { OwnSignIn } from './sign-in.svelte';

  const { flow }: { flow: OwnSignIn } = $props();
  // The response disappears with this challenge, including on expiry or failure.
  let returned = $state('');

  function submit(event: SubmitEvent): void {
    event.preventDefault();
    if (flow.takes(returned)) void flow.reply(returned);
  }

  function reveal(event: FocusEvent): void {
    const input = event.currentTarget;
    if (input instanceof HTMLInputElement && window.matchMedia('(max-width: 767.98px)').matches) {
      input.scrollIntoView?.({ block: 'center', inline: 'nearest' });
    }
  }
</script>

<form onsubmit={submit}>
  <Field label="Approve, then paste the code that the page shows">
    {#snippet children(link)}
      <Input {...link} type="password" bind:value={returned} onfocus={reveal} maxlength={1024} autocomplete="off" autocapitalize="off" spellcheck={false} />
    {/snippet}
  </Field>
  <FormButton type="submit" tone="primary" size="sm" aria-disabled={!flow.takes(returned)}>Finish sign-in</FormButton>
</form>

<style>
  form {
    display: grid;
    gap: var(--space-3);
    justify-items: start;
  }
</style>
