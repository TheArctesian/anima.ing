import type { BuildPlacement } from './api';
import type { BuildNodePin } from './placement.svelte';
import { targetWords } from './records';

// The Hub lists last reported capabilities, including nodes excluded from automatic placement.
export function targetHint(pin: BuildNodePin, target: keyof typeof targetWords, isPrivate: boolean): string {
  if (pin.reading || pin.saving) return 'Checking build nodes…';
  if (!pin.placement || pin.error) return 'Refresh build nodes to check target support.';
  if (pin.hasChanges) return 'Save the build node selection to check its target.';
  const { pinned, candidates } = pin.placement;
  if (pinned) {
    const current = pinned.target && candidates.some((node) => node.id === pinned.id
      && node.target === pinned.target && node.privateCheckout === pinned.privateCheckout);
    if (!current || !pinned.target || !Object.hasOwn(targetWords, pinned.target)) {
      return 'Cannot confirm the pinned target. Refresh build nodes.';
    }
    return 'The saved pin determines this target.';
  }
  if (isPrivate) return 'The target follows the node you pin for private checkout.';
  return reportedSupport(candidates, target);
}

function reportedSupport(candidates: BuildPlacement['candidates'], target: keyof typeof targetWords): string {
  const matches = candidates.filter((node) => node.target === target).length;
  if (matches === 1) return '1 node reported support for this target.';
  if (matches > 1) return `${matches} nodes reported support for this target.`;
  const other = target === 'LINUX_X86_64' ? 'LINUX_AARCH64' : 'LINUX_X86_64';
  return candidates.some((node) => node.target === other)
    ? `No match reported. Check whether your app supports ${targetWords[other]}.`
    : 'No node reported support for this target. The build may wait.';
}
