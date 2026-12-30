// @vitest-environment jsdom
import { flushSync, mount, tick, unmount } from 'svelte';
import type { AppleStore } from '$lib/desktop/cloud/shell';
import { answer as answered } from '$lib/hosted/account';
import { afterEach, describe, expect, it } from 'vitest';
import PlanBillingRows from './PlanBillingRows.svelte';
import { ESTIMATE_NOTE, FURTHER_HUB, NOT_AVAILABLE, NOT_CHARGED, OWES, SIGNED_OUT, parseUsage, type UsageAnswer } from './usage';
import { POOL_ANSWER, withHub } from './usage.fixture';

let app: ReturnType<typeof mount> | undefined;

afterEach(async () => {
  if (app) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

const NOW = new Date('2026-11-20T08:05:00Z');
const words = () => (document.body.textContent ?? '').replace(/\s+/g, ' ');

async function rows(answer: UsageAnswer, store: AppleStore | null = null): Promise<void> {
  app = mount(PlanBillingRows, { target: document.body, props: { read: () => Promise.resolve(answer), now: () => NOW, store } });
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
    expect(shown).toContain('$7 a month, plus tax');
    expect(shown).toContain('12 h awake, 0.5 h asleep.');
    expect(shown).toContain('$4.12');
    expect(shown).toContain(ESTIMATE_NOTE);
    expect(shown).toContain('The invoice for November 2026 comes at the start of December 2026.');
    expect(shown).toContain('Figures from 5 min ago');
    expect(document.querySelector('a')?.getAttribute('href')).toBe('https://cloud.anima.ing/account');
  });

  it('shows no price and no amount on the free plan, and says that nothing is charged', async () => {
    const free = withHub({ plan: 'free', month_price: { running: 0, asleep: 0 } });
    await rows(figures({ ...free, budget: { ...POOL_ANSWER.budget, state: 'no_budget' } }));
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

  it('R-906: on a further hub, says that it draws on the monthly usage in the place of a price', async () => {
    await rows(figures(withHub({ included: false })));
    expect(words()).toContain(FURTHER_HUB);
    expect(words()).not.toContain('$7 a month');
  });

  it('HM-T69: shows the monthly usage and the extra use between the month so far and the billing, and nothing new with no budget', async () => {
    await rows(figures());
    const shown = words();
    const at = ['This month so far', 'Monthly usage', '42% used', 'Extra use', 'On, up to $20.00 a month', 'Billing'].map((text) => shown.indexOf(text));
    expect(at.every((place, index) => place > (at[index - 1] ?? -1))).toBe(true);
    if (app) await unmount(app);
    await rows(figures({ ...POOL_ANSWER, budget: undefined }));
    expect(words()).not.toMatch(/Monthly usage|Extra use/);
    expect(words()).toContain('Billing');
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

describe('Plan and billing with Solo bought through Apple (M5-10)', () => {
  it('M5-10: in the iPhone app sells Solo through Apple, and no link or text sends the person to pay elsewhere', async () => {
    const store: AppleStore = {
      solo: () => Promise.resolve(answered({ state: 'offer', price: '¤1.00', period: 'month' })),
      subscribe: () => Promise.resolve(answered('solo')),
      restore: () => Promise.resolve(answered('nothing')),
      manage: () => Promise.resolve(answered(true)),
    };
    const budget = { ...POOL_ANSWER.budget, state: 'paused', used_percent: 100, warning: 100 };
    await rows(figures({ ...POOL_ANSWER, budget }), store);
    await tick();
    flushSync();
    expect(words()).toContain('Subscribe');
    expect(words()).not.toContain('in your account');
    expect([...document.querySelectorAll('a')].filter((link) => link.href.includes('cloud.anima.ing'))).toEqual([]);
  });

  it('M5-10: a plan bought through Apple shows no price and no invoice of Anima.ing', async () => {
    await rows(figures({ ...POOL_ANSWER, paid_through: 'apple' }));
    expect(words()).toContain('Paid through Apple.');
    expect(words()).toContain('Apple charges your plan.');
    expect(words()).not.toContain('The invoice for');
  });
});

describe('the payment card in Plan and billing (HM-T71)', () => {
  const CARD = { brand: 'visa', last4: '4242', exp_month: 4, exp_year: 2028 };
  const cardLink = () => document.querySelector<HTMLAnchorElement>('a[href="https://cloud.anima.ing/account/billing"]');

  it('HM-T71: shows the card on file with its expiry and a link to change it, and keeps "Open account"', async () => {
    await rows(figures({ ...POOL_ANSWER, card: CARD }));
    expect(words()).toContain('Payment method');
    expect(words()).toContain('Visa ending 4242');
    expect(words()).toContain('Expires 04/2028');
    expect([cardLink()?.textContent?.trim(), cardLink()?.target]).toEqual(['Change card', '_blank']);
    expect(words()).toContain('Open account');
  });

  it('HM-T71: says that an old card has expired', async () => {
    await rows(figures({ ...POOL_ANSWER, card: { ...CARD, exp_year: 2025 } }));
    expect(words()).toContain('Expired 04/2025');
  });

  it('HM-T71: with no card, offers to add one', async () => {
    await rows(figures({ ...POOL_ANSWER, card: null }));
    expect(words()).toContain('No card');
    expect(cardLink()?.textContent?.trim()).toBe('Add a card');
  });

  it('HM-T71: leaves the row out when the card is not known, through Apple, when another pays and in the iPhone app', async () => {
    const store: AppleStore = {
      solo: () => Promise.resolve(answered({ state: 'offer', price: '¤1.00', period: 'month' })),
      subscribe: () => Promise.resolve(answered('solo')),
      restore: () => Promise.resolve(answered('nothing')),
      manage: () => Promise.resolve(answered(true)),
    };
    const cases: readonly (readonly [unknown, AppleStore | null])[] = [
      [POOL_ANSWER, null],
      [{ ...POOL_ANSWER, card: { brand: 'visa' } }, null],
      [{ ...POOL_ANSWER, card: CARD, paid_through: 'apple' }, null],
      [{ ...withHub({ paid_by_another: true }), card: null }, null],
      [{ ...POOL_ANSWER, card: CARD }, store],
    ];
    for (const [answer, shop] of cases) {
      await rows(figures(answer), shop);
      expect(words()).not.toContain('Payment method');
      expect(cardLink()).toBeNull();
      if (app) await unmount(app);
      app = undefined;
      document.body.replaceChildren();
    }
  });

  it('HM-T71: reads the figures again when the person comes back from the page of the card', async () => {
    let asked = 0;
    const read = () => {
      asked += 1;
      return Promise.resolve(figures({ ...POOL_ANSWER, card: asked === 1 ? null : CARD }));
    };
    app = mount(PlanBillingRows, { target: document.body, props: { read, now: () => NOW } });
    await tick();
    await tick();
    flushSync();
    window.dispatchEvent(new Event('focus'));
    expect(asked).toBe(1);
    cardLink()?.addEventListener('click', (event) => event.preventDefault());
    cardLink()?.click();
    window.dispatchEvent(new Event('focus'));
    flushSync();
    await tick();
    await tick();
    flushSync();
    expect(asked).toBe(2);
    expect(words()).toContain('Visa ending 4242');
  });
});
