<script lang="ts">
  import KeyTable from '../palette/keys/KeyTable.svelte';
  import { keyRules, thisKeySet } from '../palette/keys/web';

  const available = new Set([
    'commandPalette.toggle', 'sidebar.toggle', 'chat.find', 'thread.settle',
    'mode.toggle', 'navigation.back', 'navigation.forward', 'threadPanel.toggle',
    'thread.pin', 'thread.previous', 'thread.next', 'thread.nextNeedsYou', 'thread.doneNextNeedsYou',
  ]);

  const keys = thisKeySet();
  const rules = keyRules(keys).filter(({ command, key }) =>
    available.has(command) || (command === 'chat.new' && key === 'mod+n'),
  );
</script>

<KeyTable {keys} {rules} />
