import { tick } from 'svelte';

/** The navigator and compact list replace one another. Keep focus independent of selection. */
export async function restoreReleaseFocus(columns: HTMLElement, wide: boolean) {
  const previous = document.activeElement;
  if (!previous || !columns.contains(previous)) return;
  const source = previous.closest<HTMLElement>('[data-release]');
  if (!source) return;
  const { release, job } = source.dataset;
  const focusedJob = source.matches('article') ? previous.closest<HTMLElement>('[data-job]')?.dataset.job : undefined;
  await tick();
  if (!columns.isConnected || previous.isConnected || document.activeElement !== document.body) return;

  const detail = Array.from(columns.querySelectorAll<HTMLElement>('article[data-release]'))
    .find(element => element.dataset.release === release);
  if (detail) {
    focusJob(detail, job, focusedJob);
    return;
  }
  if (!wide) return;
  const destination = Array.from(columns.querySelectorAll<HTMLElement>('nav button[data-release]'))
    .find(element => element.dataset.release === release);
  destination?.focus();
}

function focusJob(destination: HTMLElement, job: string | undefined, focusedJob: string | undefined) {
  if (destination.closest('[hidden], [inert]')) {
    const group = destination.closest('[data-attempts]');
    group?.querySelector<HTMLButtonElement>('button[aria-expanded]')?.focus();
    return;
  }
  const selected = destination.querySelector<HTMLButtonElement>('button[aria-pressed="true"]');
  const buttons = Array.from(destination.querySelectorAll<HTMLButtonElement>('button[data-job]'));
  const focused = buttons.find(button => button.dataset.job === focusedJob);
  const preferred = buttons.find(button => button.dataset.job === job);
  (focused ?? selected ?? preferred ?? buttons[0])?.focus();
}
