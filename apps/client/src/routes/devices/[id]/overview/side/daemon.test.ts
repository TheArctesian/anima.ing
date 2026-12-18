import { expect, it } from 'vitest';
import { daemonFacts, daemonVersionText, type DaemonDevice } from './daemon';

const COMMIT = '2f2b1b6490c3a1e5d7f8a9b0c1d2e3f4a5b6c7d8';
const BUILD = { versionKnown: true, commit: COMMIT, architecture: 'x86_64', updater: 'UNIT' } as const;
const DAEMON: DaemonDevice = { metricsSource: 'DAEMON', daemonBuild: BUILD };

it('R-897, ROL-051: the card names the architecture, the short commit and that the daemon can update itself', () => {
  expect(daemonFacts(DAEMON)).toEqual([
    { label: 'Build', text: 'x86_64 · commit 2f2b1b6' },
    { label: 'Updates', text: 'Can update itself' },
  ]);
});

it('ROL-044, AOS-030: a daemon with no second unit needs a manual installation, and one of Anima OS is updated with the OS', () => {
  const updates = (updater: 'NONE' | 'ANIMA_OS') => daemonFacts({ ...DAEMON, daemonBuild: { ...BUILD, updater } }).at(-1)?.text;
  expect(updates('NONE')).toBe('Needs a manual installation');
  expect(updates('ANIMA_OS')).toBe('Updated with Anima OS');
});

it('R-897: a daemon older than the report has no build and no update function; a device with no daemon has no facts', () => {
  expect(daemonFacts({ metricsSource: 'DAEMON', daemonBuild: null })).toEqual([{ label: 'Updates', text: 'Needs a manual installation' }]);
  expect(daemonFacts({ metricsSource: 'SSH', daemonBuild: null })).toEqual([]);
  expect(daemonFacts({ ...DAEMON, daemonBuild: { ...BUILD, commit: null } })[0]?.text).toBe('x86_64 · commit not known');
});

it('ROL-051: a build with no release version says that its version is unknown, never 0.1.0', () => {
  expect(daemonVersionText({ daemonVersion: null, daemonBuild: { ...BUILD, versionKnown: false } })).toBe('Version unknown, not a release build');
  expect(daemonVersionText({ daemonVersion: '0.8.26', daemonBuild: BUILD })).toBe('0.8.26');
  expect(daemonVersionText({ daemonVersion: null, daemonBuild: null })).toBe('Version not known');
});
