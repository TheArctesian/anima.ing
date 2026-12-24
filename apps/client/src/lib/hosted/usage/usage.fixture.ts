/** An answer of the pool in the form of `contracts/account-usage.md`. */
export const POOL_ANSWER = {
  account: 'cus_test',
  period: '2026-11',
  until: 1_795_161_600,
  currency: 'usd',
  lines: [
    { size: 'solo', plan: 'hobby', kind: 'running', seconds: 40_000, hours: '11.1', amount: 300 },
    { size: 'solo', plan: 'hobby', kind: 'running', seconds: 5_000, hours: '1.3', amount: 112 },
    { size: 'solo', plan: 'hobby', kind: 'asleep', seconds: 1_800, hours: '0.5', amount: 0 },
  ],
  total: 412,
  prices_set: true,
  hubs: [
    {
      id: 'h1', state: 'running', size: 'solo', plan: 'hobby', paid_by_another: false, disk_limit_bytes: 10_000_000_000, disk_used_bytes: 2_500_000_000,
      // A sample price, not one of Anima.ing: this repository holds none (R-434).
      month_price: { running: 700, asleep: 700 },
    },
  ],
  // The monthly usage (R-906); a sample cap, not one of Anima.ing. `starts_again` is 2026-12-01 00:00 UTC.
  budget: {
    version: 1, period: '2026-11', starts_again: 1_796_083_200, costs_set: true, state: 'open', used_percent: 42, warning: null,
    parts: [{ part: 'compute', always_on: false, percent: 42 }],
    extra: { on: true, cap: 2000, used: 0, currency: 'usd' },
  },
};

export const withHub = (hub: Record<string, unknown>) => ({ ...POOL_ANSWER, hubs: [{ ...POOL_ANSWER.hubs[0], ...hub }] });

export const withBudget = (budget: Record<string, unknown>) => ({ ...POOL_ANSWER, budget: { ...POOL_ANSWER.budget, ...budget } });
