import { expect, it } from 'vitest';
import { commandLine, progressOf } from './command';

const INSTALL = { invite: 'anima-invite.1.Y29kZQ.hub', claim: 'Q2xhaW0' };

it('HM-T70: the line gives the code to the script in its environment, and the covered line has no part of it', () => {
  const line = commandLine(INSTALL, true);
  expect(line?.text).toBe("curl -fsSL https://anima.ing/install.sh | ANIMA_INSTALL_CODE='anima-install.1.Q2xhaW0.anima-invite.1.Y29kZQ.hub' sh");
  expect(line?.covered).not.toMatch(/Q2xhaW0|Y29kZQ/);
  expect(commandLine({ ...INSTALL, invite: null }, false)?.text).toBe("curl -fsSL https://anima.ing/install.sh | ANIMA_INSTALL_CODE='anima-install.1.Q2xhaW0' sh -s -- --again --no-remote-code");
});

it('HM-T70: a code that could end the quotes of the shell gives no line', () => {
  expect(commandLine({ ...INSTALL, claim: "x'; rm -r ~; '" }, true)).toBeNull();
});

it('HM-T70: a computer waits, joins under its name, and is added at its address on the link', () => {
  const linked = [{ name: 'server', address: 'fd41:4e49:4d41::7' }];
  expect(progressOf('server', [], ['fd41:4e49:4d41::7'])).toBe('waiting');
  expect(progressOf('server', linked, ['nas.lan'])).toBe('joined');
  expect(progressOf('server', linked, ['FD41:4E49:4D41:0:0:0:0:7'])).toBe('added');
});
