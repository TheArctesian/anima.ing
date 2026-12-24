// Test support: what the Hosting readiness panel of one machine shows.

/** The next-step lines of the Hosting readiness panel, in order; each names its owner first (H69, H176). */
export const nextSteps = (): string[] =>
  [...document.querySelectorAll('section[aria-labelledby="readiness"] dd.next')].map((step) => step.textContent.trim());

/** The lines of the panel row whose term is `term`, in order. */
export const rowLines = (term: string): string[] => {
  const row = [...document.querySelectorAll('section[aria-labelledby="readiness"] dl > div')].find((each) => each.querySelector('dt')?.textContent === term);
  return [...(row?.querySelectorAll('dd') ?? [])].map((line) => line.textContent.trim());
};
