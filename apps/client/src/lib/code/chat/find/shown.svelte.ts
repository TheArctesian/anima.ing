import { tick } from 'svelte';

export class ThreadSearch {
  private thread = $state<string | null>(null);
  private origin: HTMLElement | undefined;
  root = $state<HTMLElement>();
  field = $state<{ focus(): void }>();

  shown(thread: string | null): boolean {
    return thread !== null && thread === this.thread;
  }

  changed(thread: string | null): void {
    if (!this.shown(thread)) this.close(false);
  }

  async open(thread: string, from: EventTarget | null): Promise<void> {
    if (!this.shown(thread)) this.origin = from instanceof HTMLElement ? from : undefined;
    this.thread = thread;
    await tick();
    this.field?.focus();
  }

  close(restore = true): void {
    this.thread = null;
    if (restore) this.origin?.focus();
    this.origin = undefined;
  }
}
