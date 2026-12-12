// @vitest-environment jsdom
import { flushSync, mount, tick, unmount } from 'svelte';
import { afterEach, describe, expect, it } from 'vitest';
import PlanBillingRows from './PlanBillingRows.svelte';
import { ESTIMATE_NOTE, NOT_AVAILABLE, NOT_CHARGED, OWES, SIGNED_OUT, parseUsage, type UsageAnswer } from './usage';
import { POOL_ANSWER, withHub } from './usage.fixture';

let app: ReturnType<typeof mount> | undefined;

afterEach(async () => {
  if (app) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

const NOW = new Date('2026-11-20T08:05:00Z');
const words = () => (document.body.textContent ?? '').replace(/\s+/g, ' ');

async function rows(answer: UsageAnswer): Promise<void> {
  app = mount(PlanBillingRows, { target: document.body, props: { read: () => Promise.resolve(answer), now: () => NOW } });
  await tick();
  await tick();
  flushSync();
}

const figures = (answer: unknown = POOL_ANSWER): UsageAnswer => {
  const usage = parseUsage(answer);
  if (usage === undefined) throw new Error('the fixture must parse');
  return { state: 'figures', usage };
};

describe('Plan and billing in Settings on a hosted hub (HM-T68)', () => {
  it('shows the plan with its price, the use and amount of the month, how it is billed and the time of the figures', async () => {
    await rows(figures());
    const shown = words();
    expect(shown).toContain('Hobby');
    expect(shown).toContain('$7.00 a month, plus tax');
    expect(shown).toContain('12 h awake, 0.5 h asleep.');
    expect(shown).toContain('$4.12');
    expect(shown).toContain(ESTIMATE_NOTE);
    expect(shown).toContain('The invoice for November 2026 comes at the start of December 2026.');
    expect(shown).toContain('Figures from 5 min ago');
    expect(document.querySelector('a')?.getAttribute('href')).toBe('https://cloud.anima.ing/account');
  });

  it('shows no price and no amount on the free plan, and says that nothing is charged', async () => {
    await rows(figures(withHub({ plan: 'free', month_price: { running: 0, asleep: 0 } })));
    const shown = words();
    expect(shown).toContain('Free');
    expect(shown).toContain(NOT_CHARGED);
    expect(shown).not.toContain('a month');
    expect(shown).not.toContain(ESTIMATE_NOTE);
  });

  it('says "Not available just now" for a price that a pool before HM-D43 does not give, and keeps the amount', async () => {
    await rows(figures(withHub({ month_price: undefined })));
    const shown = words();
    expect(shown).toContain(NOT_AVAILABLE);
    expect(shown).toContain('$4.12');
  });

  it('points to the account when it owes, and says what to do with no sign-in or no answer', async () => {
    await rows(figures({ ...POOL_ANSWER, owes: true }));
    expect(words()).toContain(OWES);
    if (app) await unmount(app);
    await rows({ state: 'signed-out' });
    expect(words()).toContain(SIGNED_OUT);
    if (app) await unmount(app);
    await rows({ state: 'unavailable' });
    expect(words()).toContain(NOT_AVAILABLE);
  });
});
