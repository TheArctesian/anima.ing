// @vitest-environment jsdom
import { expect, it } from 'vitest';
import { button, settle, show, unmountPage } from '../../harness/page.harness';
import { answers, device } from '../../page.fixture.svelte';

async function open(protocol: string): Promise<void> {
  const toggle = document.querySelector<HTMLButtonElement>(`[data-connection="${protocol}"] [aria-expanded]`);
  if (toggle === null) throw new Error(`no ${protocol} row`);
  if (toggle.getAttribute('aria-expanded') !== 'true') toggle.click();
  await settle();
}

const notes = (protocol: string) => [...document.querySelectorAll(`[data-connection="${protocol}"] [role="note"]`)].map((note) => note.textContent);

it('RA-020: ignoring the certificate, standard RDP security and unencrypted VNC each show their warning, and safe settings none', async () => {
  const base = device();
  const rdp = { ...base.rdp, enabled: true, username: 'admin' };
  const vnc = { ...base.vnc, enabled: true };
  await show(answers({ Device: { device: device({ rdp, vnc }) } }), '?tab=settings&section=rdp');
  await open('rdp');
  await open('vnc');
  expect([notes('rdp'), notes('vnc')]).toEqual([[], []]);
  await unmountPage();

  const risky = device({ rdp: { ...rdp, ignoreCertificate: true, security: 'RDP' }, vnc, accessWarnings: ['UNENCRYPTED_VNC'] });
  await show(answers({ Device: { device: risky } }), '?tab=settings&section=rdp');
  await open('rdp');
  await open('vnc');
  expect(notes('rdp').join(' ')).toContain('Ignoring the certificate');
  expect(notes('rdp').join(' ')).toContain('Standard RDP security is weak');
  expect(notes('vnc').join(' ')).toContain('VNC is not encrypted');
});

it('DEV-011: a typed password is a hidden field the browser does not remember', async () => {
  await show(answers(), '?tab=settings&section=ssh');
  button('Replace', '[data-connection="ssh"]').click();
  await settle();
  const password = document.getElementById('device-credential-password');
  expect([password?.getAttribute('type'), password?.getAttribute('autocomplete')]).toEqual(['password', 'new-password']);
});

it('DEV-012: with key sign-in the key field and its passphrase are kept from the browser, and the passphrase is hidden', async () => {
  await show(answers({ Device: { device: device({}, { auth: 'PRIVATE_KEY' }) } }), '?tab=settings&section=ssh');
  button('Replace', '[data-connection="ssh"]').click();
  await settle();
  const key = document.getElementById('device-credential-privateKey-key');
  const passphrase = document.getElementById('device-credential-privateKey-key-passphrase');
  expect([key?.tagName, key?.getAttribute('spellcheck'), key?.getAttribute('autocomplete')]).toEqual(['TEXTAREA', 'false', 'new-password']);
  expect([passphrase?.getAttribute('type'), passphrase?.getAttribute('autocomplete')]).toEqual(['password', 'new-password']);
});
