import { describe, expect, it } from 'vitest';
import { parseUsage } from '../usage/usage';
import { POOL_ANSWER } from '../usage/usage.fixture';
import { parseCard, paymentRow } from './card';

const VISA = { brand: 'visa', last4: '4242', exp_month: 4, exp_year: 2028 };
const SAVED = { state: 'saved', brand: 'visa', last4: '4242', expiry: { month: 4, year: 2028 } };

describe('the card on file in the answer of the account (HM-T71)', () => {
  it('HM-T71: takes a card, no card, and no member as three different things', () => {
    expect(parseUsage({ ...POOL_ANSWER, card: VISA })?.card).toEqual(SAVED);
    expect(parseUsage({ ...POOL_ANSWER, card: null })?.card).toEqual({ state: 'none' });
    expect(parseUsage(POOL_ANSWER)?.card).toBeNull();
    expect(parseCard({ brand: 'visa', last4: '4242' })).toEqual({ ...SAVED, expiry: null });
    expect(parseCard({ ...VISA, exp_year: undefined })).toEqual({ ...SAVED, expiry: null });
  });

  it('HM-T71: takes a malformed card as not known and keeps the rest of the answer', () => {
    for (const card of ['visa', 7, {}, { ...VISA, last4: '42' }, { ...VISA, last4: 4242 }, { ...VISA, last4: '4242424242424242' }, { ...VISA, brand: '' }, { ...VISA, exp_month: 13 }, { ...VISA, exp_year: '2028' }]) {
      const usage = parseUsage({ ...POOL_ANSWER, card });
      expect(usage?.card).toBeNull();
      expect(usage?.amount?.minor).toBe(412);
    }
  });

  it('HM-T71: names the brand, and says that a card has expired only after its month ends', () => {
    const card = parseCard({ ...VISA, brand: 'amex' });
    if (card === null) throw new Error('the card must parse');
    expect(paymentRow(card, new Date('2028-04-30T23:59:59Z'))).toEqual({ value: 'American Express ending 4242', hint: 'Expires 04/2028', link: 'Change card' });
    expect(paymentRow(card, new Date('2028-05-01T00:00:00Z')).hint).toBe('Expired 04/2028');
    expect(paymentRow({ state: 'none' }, new Date())).toEqual({ value: 'No card', hint: null, link: 'Add a card' });
  });
});
