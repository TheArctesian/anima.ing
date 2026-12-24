import { shownName } from '../../../composer/run/shown-name';
import type { ReadResult } from './read';

interface Attachment {
  readonly name: string;
  readonly size: number;
  readonly image?: string;
  readonly text?: string;
}

function extract(file: File, signal: AbortSignal): Promise<ReadResult> {
  const worker = new Worker(new URL('./reader.worker.ts', import.meta.url), { type: 'module' });
  const { promise, resolve, reject } = Promise.withResolvers<ReadResult>();
  const abort = (): void => resolve({ problem: 'Reading cancelled.' });
  signal.addEventListener('abort', abort);
  const timer = setTimeout(() => resolve({ problem: 'Reading took longer than 15 seconds.' }), 15_000);
  // PDF.js also posts a worker-ready event during module initialization.
  worker.onmessage = (event: MessageEvent<{ attachment?: ReadResult }>) => {
    if (event.data.attachment) resolve(event.data.attachment);
  };
  worker.onerror = (event) => {
    event.preventDefault();
    resolve({ problem: 'The local file reader failed.' });
  };
  try {
    worker.postMessage(file);
  } catch (error) {
    reject(error);
  }
  return promise.finally(() => {
    signal.removeEventListener('abort', abort);
    clearTimeout(timer);
    worker.terminate();
  });
}

export class Attachments {
  items = $state.raw<readonly Attachment[]>([]);
  problem = $state('');
  reading = $state(false);
  #controller?: AbortController;

  get text(): string {
    return this.items.map((file) => file.text ? '\n\nAttached file ' + file.name + '\n' + file.text : '').join('');
  }

  get images(): string[] {
    return this.items.flatMap((file) => file.image ? [file.image] : []);
  }

  get imageInput(): { images?: string[] } {
    const images = this.images;
    return images.length ? { images } : {};
  }

  clear(): void {
    this.#controller?.abort();
    this.reading = false;
    this.items = [];
    this.problem = '';
  }

  async attach(files: readonly File[]): Promise<void> {
    if (!files.length) return;
    if (this.reading) {
      const [only] = files;
      this.problem = 'Not attached: ' + (only && files.length === 1 ? shownName(only.name) : files.length + ' files') + '. Chat was still reading the other files. Try again when they are ready.';
      return;
    }
    this.problem = '';
    if (this.items.length + files.length > 20) {
      this.problem = 'Attach up to 20 files per message.';
      return;
    }
    const total = [...this.items, ...files].reduce((sum, file) => sum + file.size, 0);
    if (files.some((file) => file.size > 10 * 1024 * 1024) || total > 16 * 1024 * 1024) {
      this.problem = 'Attach up to 10 MB per file and 16 MB in total.';
      return;
    }
    this.#controller = new AbortController();
    const { signal } = this.#controller;
    this.reading = true;
    try {
      for (const file of files) {
        const result = await extract(file, signal);
        if (signal.aborted) return;
        const name = shownName(file.name);
        if ('problem' in result) {
          this.problem = name + ' — ' + result.problem;
          return;
        }
        this.items = [...this.items, { name, size: file.size, ...result }];
      }
    } catch {
      if (!signal.aborted) this.problem = 'Could not open the local file reader.';
    } finally {
      if (!signal.aborted) this.reading = false;
    }
  }
}
