import { describe, expect, it } from 'vitest';
import { firstRunChoices } from './welcome';

describe('the first-run choices (FRN-001)', () => {
  it('R-129: a shell with the link but no cloud commands does not offer the hosted sign-in', () => {
    const shell = firstRunChoices({ deviceLink: true, cloudAccount: false, localHub: false, carried: false });
    expect(shell.ways.map((way) => way.title)).toEqual(['Continue with an invite', 'Continue with a hub address']);
    expect([shell.create, shell.signUp]).toEqual([null, null]);
  });

  it('M3-1, HMD-022: a phone app lists the account, an invite and a hub address, with no hub of its own', () => {
    const phone = firstRunChoices({ deviceLink: true, cloudAccount: true, localHub: false, carried: false });
    expect(phone.ways.map((way) => way.title)).toEqual(['Continue with Anima.ing account', 'Continue with an invite', 'Continue with a hub address']);
    expect([phone.create, phone.note, phone.signUp]).toEqual([null, null, '/welcome/hosted']);
  });
});
