<script lang="ts">
  import type { ServerCertificate } from '$lib/sessions/api';
  import { validUntil } from './warnings';

  const { certificate, label = 'Server certificate' }: { certificate: ServerCertificate; label?: string } = $props();
</script>

<div class="certificate">
  <dl aria-label={label}>
    <dt>Fingerprint (SHA-256)</dt>
    <dd>{#each certificate.fingerprintSha256.split(':') as pair, index (index)}{#if index > 0}:<wbr />{/if}{pair}{/each}</dd>
    {#if certificate.subject}<dt>Subject</dt><dd>{certificate.subject}</dd>{/if}
    {#if certificate.notAfter}<dt>Valid until</dt><dd>{validUntil(certificate.notAfter)}</dd>{/if}
  </dl>
</div>

<style>
  .certificate {
    container-type: inline-size;
    min-inline-size: 0;
  }

  dl {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-1) var(--space-3);
    margin: 0;
    overflow-wrap: anywhere;
    font-size: var(--text-sm);
  }

  dt { color: var(--text-secondary); }
  dd + dt { margin-block-start: var(--space-2); }

  dd {
    margin: 0;
    color: var(--text);
    font-family: var(--font-mono);
    user-select: text;
  }

  @container (min-width: 30rem) {
    dl { grid-template-columns: minmax(0, 35%) minmax(0, 1fr); }
    dd + dt { margin-block-start: 0; }
  }
</style>
