import { beforeEach, describe, expect, it, vi } from 'vitest';
import { BuilderShellError, desktopBuilderShell } from './shell';

const core = vi.hoisted(() => ({ invoke: vi.fn(), isTauri: vi.fn() }));
const events = vi.hoisted(() => ({ listen: vi.fn() }));
vi.mock('@tauri-apps/api/core', () => core);
vi.mock('@tauri-apps/api/event', () => events);

const JOB = { commit: 'a'.repeat(40), target: 'LINUX_X86_64', version: '0.1.12' };
const KEY_TEXT = 'RWRTY0Iysecret-key-text';

beforeEach(() => {
  core.invoke.mockReset();
  core.isTauri.mockReset().mockReturnValue(true);
  events.listen.mockReset();
});

describe('the build steps (BLD-027)', () => {
  it('BLD-027: each step is a fixed command that carries only the job fields, never a program or a path', async () => {
    core.invoke.mockResolvedValue('Anima_0.1.12_amd64.AppImage');
    await desktopBuilderShell.checkout(JOB.commit);
    await desktopBuilderShell.runGates(JOB.commit);
    await desktopBuilderShell.bundle(JOB);
    await desktopBuilderShell.cancel();
    expect(core.invoke.mock.calls).toEqual([
      ['builder_checkout', { commit: JOB.commit }],
      ['builder_gates_run', { commit: JOB.commit }],
      ['builder_bundle', { job: JOB }],
      ['builder_cancel', {}],
    ]);
  });

  it('BLD-027, LOG-007: a refused step keeps only the known code, never the shell text', async () => {
    core.invoke.mockRejectedValue({ code: 'not-on-main', message: `secret ${KEY_TEXT}` });
    const error: unknown = await desktopBuilderShell.checkout(JOB.commit).catch((reason: unknown) => reason);
    expect(error).toBeInstanceOf(BuilderShellError);
    expect((error as BuilderShellError).code).toBe('not-on-main');
    expect(JSON.stringify(error) + String(error)).not.toContain(KEY_TEXT);
    core.invoke.mockRejectedValue({ code: 'run-anything' });
    await expect(desktopBuilderShell.runGates(JOB.commit)).rejects.toMatchObject({ code: 'failed' });
  });

  it('BLD-026: outside the desktop app no step reaches a shell', async () => {
    core.isTauri.mockReturnValue(false);
    await expect(desktopBuilderShell.checkTools()).rejects.toMatchObject({ code: 'not-desktop' });
    await expect(desktopBuilderShell.onLine(() => undefined)).resolves.toBeTypeOf('function');
    expect(core.invoke).not.toHaveBeenCalled();
    expect(events.listen).not.toHaveBeenCalled();
  });

  it('BLD-048: output lines arrive from the builder-line event; other payloads are ignored', async () => {
    let deliver: (event: { payload: unknown }) => void = () => undefined;
    events.listen.mockImplementation((_name: string, handler: typeof deliver) => {
      deliver = handler;
      return Promise.resolve(() => undefined);
    });
    const lines: string[] = [];
    await desktopBuilderShell.onLine((line) => lines.push(line));
    deliver({ payload: { step: 'gates', text: 'cargo fmt --check' } });
    deliver({ payload: { step: 'gates' } });
    deliver({ payload: 'raw' });
    expect(events.listen).toHaveBeenCalledWith('builder-line', expect.any(Function));
    expect(lines).toEqual(['cargo fmt --check']);
  });
});

describe('the upload (BLD-060, BLD-063)', () => {
  const FILE = { name: 'Anima_0.1.12_amd64.AppImage', sha256: 'a'.repeat(64), size: 5 };
  const UPDATER = FILE.name;

  it('BLD-063, R-117: the release files and the unsigned updater file name are read for the job, each field checked', async () => {
    core.invoke.mockResolvedValue({ files: [FILE], updater: UPDATER });
    await expect(desktopBuilderShell.releaseFiles(JOB)).resolves.toEqual({ files: [FILE], updater: UPDATER });
    expect(core.invoke).toHaveBeenCalledWith('builder_release_files', { target: JOB.target, version: JOB.version });
  });

  it.each([
    ['an upper-case SHA-256', { files: [{ ...FILE, sha256: 'A'.repeat(64) }], updater: UPDATER }],
    ['a 63-character SHA-256', { files: [{ ...FILE, sha256: 'a'.repeat(63) }], updater: UPDATER }],
    ['a size of 0', { files: [{ ...FILE, size: 0 }], updater: UPDATER }],
    ['a size of 1.5', { files: [{ ...FILE, size: 1.5 }], updater: UPDATER }],
    ['a numeric name', { files: [{ ...FILE, name: 3 }], updater: UPDATER }],
    ['no files', { files: [], updater: UPDATER }],
    ['an empty updater name', { files: [FILE], updater: '' }],
    ['a signed updater', { files: [FILE], updater: { file: FILE.name, signature: 'c2ln' } }],
    ['no updater', { files: [FILE], updater: undefined }],
  ])('BLD-063, R-117: an answer with %s is a bundle failure', async (_name, answer) => {
    core.invoke.mockResolvedValue(answer);
    await expect(desktopBuilderShell.releaseFiles(JOB)).rejects.toMatchObject({ code: 'bundle' });
  });

  it('BLD-060: an upload carries the job and the presigned upload, and no bytes or text of the web view', async () => {
    core.invoke.mockResolvedValue(null);
    const upload = { name: 'SHA256SUMS', url: 'https://r2.example/x', headers: [{ name: 'content-length', value: '5' }] };
    await desktopBuilderShell.upload(JOB, { ...upload, extra: 'x' } as typeof upload);
    await desktopBuilderShell.upload(JOB, { ...upload, name: FILE.name });
    expect(core.invoke.mock.calls).toEqual([
      ['builder_upload', { job: { target: JOB.target, version: JOB.version, upload } }],
      ['builder_upload', { job: { target: JOB.target, version: JOB.version, upload: { ...upload, name: FILE.name } } }],
    ]);
  });
});

describe('checkTools (BLD-028)', () => {
  it.each([
    ['WIN2: the native Windows builder', { os: 'WINDOWS', arch: 'X86_64', missing: ['tauri-packages', 'go-race-compiler'] }],
    ['BLD-028: a Linux builder', { os: 'LINUX', arch: 'X86_64', missing: ['cargo-nextest', 'postgres', 'updater-public-key'] }],
    ['BLD-083: a Mac without the Developer ID identity', { os: 'MACOS', arch: 'AARCH64', missing: ['signing-identity'] }],
    ['BLD-028: a Mac without the x86_64 standard library', { os: 'MACOS', arch: 'AARCH64', missing: ['rust-target-x86_64-apple-darwin'] }],
    ['S12 T3: a Linux builder without the tools of the PostgreSQL tree', { os: 'LINUX', arch: 'X86_64', missing: ['tree-tools'] }],
  ])('%s: reads the platform and the missing tools', async (_name, answer) => {
    core.invoke.mockResolvedValue(answer);
    await expect(desktopBuilderShell.checkTools()).resolves.toEqual(answer);
    expect(core.invoke).toHaveBeenCalledWith('builder_tools_check', {});
  });

  it.each([
    null,
    'LINUX',
    { os: 'UNKNOWN', arch: 'X86_64', missing: [] },
    { os: 'LINUX', arch: 'MIPS', missing: [] },
    { os: 'LINUX', arch: 'X86_64', missing: ['compiler'] },
    // R-117: the builder holds no updater key, so a key is never a missing tool.
    { os: 'LINUX', arch: 'X86_64', missing: ['updater-key'] },
    { os: 'LINUX', arch: 'X86_64', missing: ['updater-key-locked'] },
  ])(
    'BLD-028: refuses %j',
    async (answer) => {
      core.invoke.mockResolvedValue(answer);
      await expect(desktopBuilderShell.checkTools()).rejects.toMatchObject({ code: 'failed' });
    },
  );
});
