import { expect, it } from 'vitest';
import { EMPTY_DRAFT, kindOff, missing, routeInput, targetChoices, withKind, type Draft } from '../draft';
import { MAIL, VPN, WIKI } from './adding.fixture';

const TARGETS = [MAIL, WIKI, VPN];
const web: Draft = { ...EMPTY_DRAFT, target: WIKI.key, port: 3000, name: 'Wiki.Example.com ' };

it('Section 16.4: a new route is private and web', () => {
  expect(EMPTY_DRAFT.access).toBe('PRIVATE');
  expect(EMPTY_DRAFT.kind).toBe('WEB');
});

it('OD-HOST-47: a hosted hub offers no stream; a hub that a person hosts offers each kind', () => {
  expect(kindOff('TCP_STREAM', true)).toContain('hub that you host');
  expect(kindOff('UDP_STREAM', true)).not.toBeNull();
  expect(kindOff('REDIRECT', true)).toBeNull();
  expect(kindOff('UDP_STREAM', false)).toBeNull();
});

it('H40: the choices are the ports of the transport of the kind; a redirect chooses an application with no port', () => {
  expect(targetChoices(TARGETS, 'WEB').map((each) => each.line)).toEqual(['atlas · TCP port 993', 'atlas · TCP port 8080', 'nas · TCP port 3000']);
  expect(targetChoices(TARGETS, 'UDP_STREAM').map((each) => each.line)).toEqual(['atlas · UDP port 51820']);
  expect(targetChoices(TARGETS, 'REDIRECT').map((each) => each.port)).toEqual([null, null, null]);
});

it('H40: a change of kind drops what the new kind does not take', () => {
  const stream = withKind({ ...web, listenPort: '9993', protocol: 'imaps' }, 'TCP_STREAM');
  expect(stream.port).toBe(3000);
  expect(withKind(stream, 'UDP_STREAM')).toMatchObject({ port: null, protocol: '', listenPort: '9993' });
  expect(withKind(stream, 'REDIRECT')).toMatchObject({ port: null, listenPort: '', protocol: '' });
});

it('H21: the form names the first thing that it lacks, in the order of the form', () => {
  expect(missing(EMPTY_DRAFT, TARGETS)).toBe('Choose an application.');
  expect(missing({ ...web, port: null }, TARGETS)).toBe('Choose a port of the application.');
  expect(missing({ ...web, name: ' ' }, TARGETS)).toBe('Type a name.');
  expect(missing({ ...web, kind: 'REDIRECT', port: null, redirectTo: 'http://x' }, TARGETS)).toContain('https://');
  expect(missing({ ...web, kind: 'TCP_STREAM', listenPort: 'x' }, TARGETS)).toBe('Type the port of the hub.');
  expect(missing({ ...web, kind: 'TCP_STREAM', listenPort: '9993', access: 'PUBLIC' }, TARGETS)).toBe('A public stream needs a protocol.');
  expect(missing(web, TARGETS)).toBeNull();
});

it('H40: the input holds only the fields of its kind', () => {
  expect(routeInput(web, WIKI)).toEqual({ name: 'wiki.example.com', applicationId: 'app-wiki', deviceId: 'device-nas', kind: 'WEB', access: 'PRIVATE', port: 3000, listenPort: null, protocol: null, redirectTo: null });
  expect(routeInput({ ...web, kind: 'REDIRECT', port: null, redirectTo: ' https://git.example.com ', listenPort: '1' }, WIKI)).toMatchObject({ port: null, listenPort: null, redirectTo: 'https://git.example.com' });
  expect(routeInput({ ...web, kind: 'TCP_STREAM', target: MAIL.key, port: 993, listenPort: '9993', protocol: 'imaps', access: 'PUBLIC' }, MAIL)).toMatchObject({ kind: 'TCP_STREAM', access: 'PUBLIC', port: 993, listenPort: 9993, protocol: 'imaps', redirectTo: null });
});
