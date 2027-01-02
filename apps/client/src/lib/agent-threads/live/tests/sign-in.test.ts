import { expect, it } from 'vitest';
import { outcomeFrom } from '../run';
import { signInPage } from '../wire/sign-in';

const PAGE =
  'https://github.com/login/oauth/authorize?client_id=Ov23ctDVkRmgkPke0Mmm&redirect_uri=http%3A%2F%2F127.0.0.1%3A50123%2Fcallback&scope=repo&state=made&code_challenge=made&code_challenge_method=S256';

const waiting = (row: Record<string, unknown>): unknown => ({ outcome: 'sign_in', sign_in: { program: 'copilot', with: 'github_copilot', phase: 'waiting', ...row } });

it('th263: reads the page of Copilot, and the page and the code of OpenCode', () => {
  expect(outcomeFrom(waiting({ page: PAGE }))).toEqual({
    outcome: 'sign_in',
    signIn: { program: 'copilot', with: 'github_copilot', phase: 'waiting', page: PAGE, code: null },
  });
  const device = { program: 'opencode', page: 'https://github.com/login/device', code: 'WDJB-MJHT' };
  expect(outcomeFrom(waiting(device))).toMatchObject({ signIn: { code: 'WDJB-MJHT' } });
  expect(outcomeFrom(waiting({ ...device, code: '<b>' }))).toBeNull();
  expect(outcomeFrom({ outcome: 'sign_in' })).toEqual({ outcome: 'sign_in', signIn: null });
});

it('th263: an address that is not the page of the vendor never comes to the screen', () => {
  for (const [from, to] of [
    ['https://github.com/', 'http://github.com/'],
    ['https://github.com/', 'https://github.com.example/'],
    ['https://github.com/', 'https://example@github.com/'],
    ['https://github.com/', 'https://github.com:444/'],
    ['Ov23ctDVkRmgkPke0Mmm', 'other'],
    ['127.0.0.1%3A50123', 'example.com%3A50123'],
    ['127.0.0.1%3A50123', '127.0.0.1%3A99999'],
    ['state=made', 'state='],
    ['&scope', '&client_id=other&scope'],
  ] as const) {
    const page = PAGE.replace(from, to);
    expect(page).not.toBe(PAGE);
    expect(signInPage('copilot', 'github_copilot', page), page).toBe(false);
  }
  expect(signInPage('opencode', 'opencode_account', 'https://opencode.ai/console/device?code=A')).toBe(true);
  expect(signInPage('opencode', 'opencode_account', 'https://notopencode.ai/device')).toBe(false);
  expect(signInPage('opencode', 'opencode_account', 'https://other.opencode.ai/device')).toBe(false);
  expect(signInPage('opencode', 'github_copilot', 'https://github.com/login/device?x=1')).toBe(false);
  expect(signInPage('copilot', 'opencode_account', 'https://opencode.ai/')).toBe(false);
});
