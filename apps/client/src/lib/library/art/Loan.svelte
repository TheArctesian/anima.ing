<script lang="ts">
  import { useHub } from '$lib/hub/context';
  import { remind } from '../imports/api';
  import type { Book } from '../catalogue';
  let { book }: { book: Book } = $props();
  const hub = useHub();
  let date = $state('');
  let busy = $state(false);
  let message = $state('');
  async function schedule() {
    const when = new Date(date);
    if (!(when.getTime() > Date.now())) {
      message = 'Choose a future time.';
      return;
    }
    busy = true;
    const result = await hub.request(remind, {
      input: {
        name: 'Book loan',
        message: ('Check on the return of ' + book.title).replace(/\s+/g, ' ').slice(0, 200),
        trigger: { type: 'time', once: when.toISOString() },
      },
    });
    busy = false;
    message = result.ok ? 'Reminder scheduled.' : result.error.message;
    if (result.ok) date = '';
  }
</script>

<p>Lent {book.lentOn} · {book.personId}</p>
<label>Check on return<input type="datetime-local" bind:value={date} /></label>
<button onclick={schedule} disabled={!date || busy}>Set reminder</button>
<p role="status">{message}</p>

<style>
  /* Leave room for the native date, time, day period and calendar button together. */
  @media (max-width: 22rem) {
    input[type='datetime-local'] {
      padding-inline: var(--space-1);
    }
  }
</style>
