// Test support: what the Hosting readiness panel of one machine shows.

/** The next-step lines of the Hosting readiness panel, in order; each names its owner first (H69, H176). */
export const nextSteps = (): string[] =>
  [...document.querySelectorAll('section[aria-labelledby="readiness"] dd.next')].map((step) => step.textContent.trim());
