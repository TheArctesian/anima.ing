import { tick } from 'svelte';

/** After a keyboard decision, read the next subject without putting another action under Enter. */
export function requestFocus() {
  let pending: { key: string; origin: EventTarget | null } | undefined;
  return {
    remember(event: MouseEvent | undefined, key: string | undefined) {
      pending = event?.detail === 0 && key ? { key, origin: event.currentTarget } : undefined;
    },
    subject(key: string) {
      return (node: HTMLElement) => {
        if (!pending || pending.key !== key) return;
        const { origin } = pending;
        pending = undefined;
        void tick().then(() => {
          if (!node.isConnected || node.closest('[hidden], [inert]')) return;
          if (document.activeElement === document.body || document.activeElement === origin) node.focus();
        });
      };
    },
  };
}
