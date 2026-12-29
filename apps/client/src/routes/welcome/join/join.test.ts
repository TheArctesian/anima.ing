import { describe, expect, it, vi } from 'vitest';
import type { LinkResult, Joined } from '$lib/desktop/link/shell';
import { joinHub } from './join';

const INVITE = 'anima-invite.1.c2VjcmV0';

function parts(answer: LinkResult<Joined>) {
  return { join: vi.fn(() => Promise.resolve(answer)), clearToken: () => Promise.resolve(), saveAddress: () => undefined };
}

describe('joinHub (FRN-005)', () => {
  it.each(['busy', 'bad-invite', 'not-carried'] as const)('FRN-005: a join refused before the hub saw the invite (%s) keeps it usable', async (problem) => {
    const outcome = await joinHub(INVITE, parts({ ok: false, problem, message: 'x' }));
    expect(outcome).toEqual({ joined: false, message: 'x', inviteKept: true });
  });

  it('FRN-005: an empty paste sends nothing', async () => {
    const join = parts({ ok: true, value: { fingerprint: 'f', port: 1 } });
    expect(await joinHub('   ', join)).toEqual({ joined: false, message: 'Paste the invite from the hub.', inviteKept: true });
    expect(join.join).not.toHaveBeenCalled();
  });
});
