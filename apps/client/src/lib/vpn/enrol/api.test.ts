import { expect, it } from 'vitest';
import { fakeHub } from '../vpn.fixture';
import { enrolApi } from './api';

it('R-055: a false answer is an error, not an approval', async () => {
  const fake = fakeHub({ ApproveSiteRoute: { approveSiteRoute: false } });
  const result = await enrolApi(fake.hub).approve('site-home');
  expect(result.ok).toBe(false);
});
