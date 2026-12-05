<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { ApiKey } from './api';
  import { isExpired, lastUsedText, madeForLabel, scopeLabel, shownDate } from './listing';

  interface Props {
    key: ApiKey;
    /** The time the expiry mark is measured against. */
    expiredAt: Date;
    onRevoke: () => void;
    placeholder?: boolean;
  }

  const { key, expiredAt, onRevoke, placeholder = false }: Props = $props();
  const expired = $derived(isExpired(key, expiredAt));
</script>

<!-- A row like a setting: the name over one line of facts, Revoke at the end. The facts stay a list of terms for a
     screen reader; on screen the terms that the value already says are left out. -->
<li aria-label={placeholder ? undefined : key.name} class:placeholder>
  <div class="text">
    <strong>{key.name}</strong>
    <dl>
      <div><dt class="unseen">Scope</dt><dd>{scopeLabel(key.scope)}</dd></div>
      <div><dt class="unseen">Used by</dt><dd>{madeForLabel(key.madeFor)}</dd></div>
      <div><dt class="unseen">Prefix</dt><dd class="mono">{key.prefix}</dd></div>
      <div>
        <dt>Expires</dt>
        <dd>
          <time datetime={key.expiresAt}>{shownDate(key.expiresAt)}</time>
          {#if expired}<span class="expired">Expired</span>{/if}
        </dd>
      </div>
      <div>
        <dt>Last used</dt>
        <dd>
          {#if key.lastUsedAt === null}Never{:else}<time datetime={key.lastUsedAt}>{lastUsedText(key)}</time>{/if}
        </dd>
      </div>
    </dl>
  </div>
  <FormButton tabindex={0} tone="ghost" aria-label="Revoke {key.name}" data-revoke={key.id} onclick={onRevoke}>Revoke</FormButton>
</li>

<style>
  li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--space-2) var(--space-6);
    padding: var(--space-3) var(--space-1);
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  .text {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    min-inline-size: 0;
  }

  strong {
    min-inline-size: 0;
    font-weight: var(--weight-medium);
    overflow-wrap: anywhere;
  }

  /* One line of facts with a dot between them. */
  dl {
    display: flex;
    flex-wrap: wrap;
    gap: 0 var(--space-2);
    margin: 0;
    color: var(--text-tertiary);
    font-size: var(--text-sm);
  }

  dl > div {
    display: flex;
    gap: var(--space-1);
  }

  dl > div + div::before {
    content: '·' / '';
    margin-inline-end: var(--space-1);
  }

  dt,
  dd {
    margin: 0;
  }

  .unseen {
    position: absolute;
    inline-size: var(--border-thin);
    block-size: var(--border-thin);
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  .mono {
    font-family: var(--font-mono);
  }

  /* A skeleton row: blocks where the text would be, no shimmer, so reduced motion needs no change (5.7.3, Loading). */
  .placeholder :is(strong, dt, dd),
  .placeholder > :global(button) {
    border-color: transparent;
    border-radius: var(--radius-sm);
    background: var(--surface-raised);
    color: transparent;
  }

  /* An expired key is marked with the word, and a bar beside it, never by colour alone (UI-003). */
  .expired {
    margin-inline-start: var(--space-1);
    padding-inline-start: var(--space-1);
    border-inline-start: var(--border-focus) solid var(--status-warning);
    color: var(--text);
    font-weight: var(--weight-medium);
  }
</style>
