// VPN-013, VPN-014: the parsers accept the shapes test/contract.sh captured from Headscale 0.29.7.
import { describe, expect, it } from 'bun:test';
import { parseNodes } from '../src/inventory.ts';
import { PREAUTH_PLACEHOLDER } from '../src/redact.ts';

const deployFixture = (name: string): Promise<unknown> => Bun.file(new URL(`fixtures/${name}`, import.meta.url)).json();

describe('captured fixtures', () => {
  it('VPN-013: the real node list parses, without any key', async () => {
    const raw = await deployFixture('nodes.json');
    const nodes = parseNodes(raw);
    expect(nodes.map((node) => node.name)).toEqual(['hub', 'router-home', 'mac', 'stranger', 'odd', 'mac2']);
    expect(nodes.find((node) => node.name === 'hub')).toMatchObject({ user: 'tagged-devices', tags: ['tag:hub'], expiry: null, preAuthKeyId: 1 });
    expect(nodes.find((node) => node.name === 'mac')?.expiry).toBeInstanceOf(Date);
    expect(JSON.stringify(raw)).toContain(PREAUTH_PLACEHOLDER);
    expect(JSON.stringify(nodes)).not.toMatch(/REDACTED|nodekey:|mkey:|discokey:/);
  });

  it('VPN-014: a registered node (auth register) has an expiry and no pre-auth key', async () => {
    for (const name of ['register.json', 'register-again.json']) {
      const reply = (await deployFixture(name)) as { id: number; name: string; expiry: { seconds: number }; pre_auth_key?: unknown };
      expect(reply).toMatchObject({ id: 6, name: 'mac2' });
      expect(reply.expiry.seconds).toBeGreaterThan(0);
      expect(reply.pre_auth_key).toBeUndefined();
    }
  });
});
