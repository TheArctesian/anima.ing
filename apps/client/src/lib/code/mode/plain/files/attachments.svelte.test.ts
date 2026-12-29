// @vitest-environment jsdom
import { expect, it, vi } from 'vitest';
import { PlainConversation } from '../chat.svelte';
import { chatKey } from '../record';
import { Attachments } from './attachments.svelte';

const send = vi.hoisted(() => vi.fn<(_input: unknown, receive: (fragment: string) => void) => Promise<void>>());
vi.mock('$lib/desktop/model-chat', () => ({
  sendChat: send,
  cancelChat: vi.fn(),
  listChatModels: () => Promise.resolve({ data: [{ id: 'text' }, { id: 'visual', capabilities: ['vision'] }] }),
}));

it('checks the selected model and sends each file once without persisting the content', async () => {
  const origin = 'https://local.example.test';
  const key = chatKey(origin, 'one');
  const chat = new PlainConversation(origin, key);
  await chat.loadModels();
  const image = 'data:image/png;base64,iVBORw0KGgo=';
  chat.files.items = [{ name: 'chart.png', size: 8, image }, { name: 'doc.pdf', text: 'private', size: 7 }];
  chat.draft = 'Describe';
  await chat.ask();
  expect(chat.attachmentProblem).toContain('vision');
  expect(send).not.toHaveBeenCalled();
  chat.model = 'visual';
  send.mockRejectedValueOnce(new Error('offline')).mockImplementation((_, receive) => {
    receive('answer');
    return Promise.resolve();
  });
  await chat.ask();
  expect(chat.files.items).toHaveLength(2);
  await chat.ask();
  expect(send.mock.calls[1]?.[0]).toMatchObject({ images: [image], messages: [{ role: 'user', content: expect.stringContaining('private') }] });
  expect(chat.files.items).toHaveLength(0);
  chat.save(chat.draft, chat.turns);
  expect(localStorage.getItem(key)).toContain('Describe');
  expect(localStorage.getItem(key)).not.toMatch(/chart|private|base64/);
  chat.draft = 'Again';
  await chat.ask();
  expect(JSON.stringify(send.mock.calls[2]?.[0])).not.toMatch(/private|base64/);
  chat.close();
});

it('says which files it did not take while it reads others', async () => {
  vi.stubGlobal('Worker', class { postMessage(): void { /* It never answers. */ } terminate(): void { /* Nothing runs. */ } });
  try {
    const files = new Attachments();
    const reading = files.attach([new File(['a'], 'large.pdf')]);
    await files.attach([new File(['b'], 'photo.png')]);
    expect(files.problem).toContain('Not attached: photo.png');
    files.clear();
    await reading;
    expect(files.problem).toBe('');
  } finally {
    vi.unstubAllGlobals();
  }
});

it('rejects large batches before starting any reader', async () => {
  const files = new Attachments();
  await files.attach(Array<File>(21).fill(new File(['abc'], 'x.txt')));
  expect(files.problem).toContain('20 files');
  await files.attach([new File([new Uint8Array(10 * 1024 * 1024 + 1)], 'large.pdf')]);
  expect(files.problem).toContain('10 MB');
  expect(files.items).toEqual([]);
});
