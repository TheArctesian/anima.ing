import { expect, type Locator } from '@playwright/test';

export function holdReply(text: string): void {
  const shell = Reflect.get(window, '__TAURI_INTERNALS__') as {
    invoke: (name: string, args?: Record<string, unknown>) => Promise<unknown>;
  };
  const invoke = shell.invoke;
  shell.invoke = (name, args) => {
    if (name !== 'model_chat_send') return invoke(name, args);
    const channel = args?.['onEvent'] as { onmessage: (event: { text: string }) => void };
    channel.onmessage({ text });
    return new Promise(resolve => Reflect.set(window, 'finishReply', () => resolve(null)));
  };
  const copies: string[] = [];
  Reflect.set(window, 'snippetCopies', copies);
  Object.defineProperty(navigator, 'clipboard', {
    value: { writeText: async (source: string) => { copies.push(source); } },
  });
}

/** A redraw can replace the element after the locator resolves it. A detached element has no
 * computed colour, so resolve the locator again. */
async function readStyles(node: Locator, scope: 'lines' | 'tokens') {
  let styles: Awaited<ReturnType<typeof stylesOnce>> = [];
  await expect(async () => { styles = await stylesOnce(node, scope); }).toPass({ timeout: 10_000 });
  return styles;
}

function stylesOnce(node: Locator, scope: 'lines' | 'tokens') {
  return node.evaluate((root, mode) => {
    if (!root.isConnected) throw new Error('A redraw replaced the source');
    const elements = mode === 'tokens' ? Array.from(root.querySelectorAll(':scope > span')) : [root];
    return elements.map(line => {
      const backgrounds: string[] = [];
      let opacity = 1;
      for (let element: Element | null = line; element; element = element.parentElement) {
        const style = getComputedStyle(element);
        opacity *= Number(style.opacity);
        backgrounds.unshift(style.backgroundColor);
      }
      const style = getComputedStyle(line);
      return {
        kind: ['file', 'hunk', 'removed', 'added'].find(kind => line.classList.contains(kind)),
        text: line.textContent, ink: style.color, tint: style.backgroundColor, opacity, backgrounds,
        palette: document.documentElement.dataset['palette'], theme: document.documentElement.dataset['theme'],
      };
    });
  }, scope);
}

export async function sampleInk(nodes: Locator, scope: 'lines' | 'tokens' = 'lines') {
  // Firefox can crash on evaluateAll inside an open disclosure. Resolve each line separately.
  // A phone transcript can remount while the grammar loads. Resolve the syntax wrapper
  // and read every token in one browser task instead of enumerating transient spans.
  const lines = scope === 'tokens' ? [nodes] : await nodes.all();
  const batches = await Promise.all(lines.map(node => readStyles(node, scope)));
  return nodes.page().evaluate(rows => {
    const canvas = document.createElement('canvas');
    canvas.width = canvas.height = 1;
    const paint = canvas.getContext('2d', { willReadFrequently: true });
    if (!paint) throw new Error('Cannot measure patch colours');
    const pixel = () => {
      const channels = paint.getImageData(0, 0, 1, 1).data;
      return {
        hex: '#' + Array.from(channels.slice(0, 3), channel => channel.toString(16).padStart(2, '0')).join(''),
        alpha: channels[3],
      };
    };
    return rows.map(({ backgrounds, ...sample }) => {
      paint.clearRect(0, 0, 1, 1);
      for (const colour of [...backgrounds, sample.ink]) {
        if (!CSS.supports('color', colour)) throw new Error('Unresolved source colour: ' + colour);
      }
      for (const colour of backgrounds) {
        paint.fillStyle = colour;
        paint.fillRect(0, 0, 1, 1);
      }
      const background = pixel();
      paint.fillStyle = sample.ink;
      paint.fillRect(0, 0, 1, 1);
      return { ...sample, background, foreground: pixel() };
    });
  }, batches.flat());
}
