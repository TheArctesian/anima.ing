/** What the account and the App Store say of Solo (`contracts/apple-subscription.md`). */
export type AppleSolo =
  | { readonly state: 'off' | 'card' }
  /** The price is the text of the App Store, in the currency of the person. */
  | { readonly state: 'offer'; readonly price: string; readonly period: 'month' | 'year' }
  | { readonly state: 'apple'; readonly until: Date | null; readonly renews: boolean; readonly failed: boolean };

const ENDED = ['solo', 'lapsed', 'other_account', 'waiting', 'card', 'pending', 'nothing'] as const;
export type Ended = (typeof ENDED)[number];

const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === 'object' && value !== null;

function dayOf(value: unknown): Date | null {
  const at = typeof value === 'string' ? new Date(value) : null;
  return at === null || Number.isNaN(at.getTime()) ? null : at;
}

export function soloOf(value: unknown): AppleSolo | undefined {
  if (!isRecord(value)) return undefined;
  switch (value.state) {
    case 'off':
    case 'card':
      return { state: value.state };
    case 'offer':
      return typeof value.price === 'string' && value.price !== '' && (value.period === 'month' || value.period === 'year')
        ? { state: 'offer', price: value.price, period: value.period }
        : undefined;
    case 'apple':
      return { state: 'apple', until: dayOf(value.until), renews: value.renews === true, failed: value.failed === true };
    default:
      return undefined;
  }
}

export const endedOf = (value: unknown): Ended | undefined => ENDED.find((one) => one === value);

const ENDED_TEXT: Readonly<Record<Ended, string>> = {
  solo: 'Your hub is on Solo.',
  lapsed: 'That subscription has ended. You can subscribe again.',
  other_account: 'That subscription belongs to another Anima.ing account. Sign in to that account to use it.',
  waiting: 'You are subscribed. Your hub changes to Solo in a few minutes.',
  card: 'This account already pays for its plan with a card. Cancel one of the two subscriptions.',
  pending: 'The App Store waits for an approval. Your hub changes to Solo after it.',
  nothing: 'No subscription was found for your Apple Account.',
};

export const endedText = (ended: Ended): string => ENDED_TEXT[ended];

export const SUBSCRIBE_FAILED = 'The App Store did not finish the purchase. Try again.';
export const RESTORE_FAILED = 'The App Store did not answer. Try again.';
export const MANAGE_FAILED = 'The subscriptions did not open. Try again.';

/** Length, price and renewal, as Guideline 3.1.2 of the App Store review asks before a purchase. */
export const offerText = (offer: Extract<AppleSolo, { state: 'offer' }>): string =>
  `Your hub is always on, so checks and alerts run with every device of yours off. ${offer.price} a ${offer.period}. It renews each ${offer.period} until you cancel in your Apple Account.`;

export function paidText(paid: Extract<AppleSolo, { state: 'apple' }>, locale?: string): string {
  if (paid.failed) return 'The last payment failed. Update your payment method in your Apple Account to keep Solo.';
  if (paid.until === null) return 'You pay for Solo through Apple.';
  const day = paid.until.toLocaleDateString(locale, { dateStyle: 'long' });
  return paid.renews ? `You pay for Solo through Apple. It renews on ${day}.` : `You cancelled Solo. It runs until ${day}, and then your hub is free.`;
}
