import type { Locator } from '@playwright/test';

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

export async function sampleInk(nodes: Locator) {
  return nodes.evaluateAll(lines => lines.map(line => {
    // Let the engine paint its computed sRGB mixtures over the real stack of surface colours.
    const paint = document.createElement('canvas').getContext('2d');
    if (!paint) throw new Error('Cannot measure patch colours');
    const pixel = () => {
      const channels = paint.getImageData(0, 0, 1, 1).data;
      return {
        hex: '#' + Array.from(channels.slice(0, 3), channel => channel.toString(16).padStart(2, '0')).join(''),
        alpha: channels[3],
      };
    };
    const backgrounds: string[] = [];
    let opacity = 1;
    for (let element: Element | null = line; element; element = element.parentElement) {
      const style = getComputedStyle(element);
      opacity *= Number(style.opacity);
      backgrounds.unshift(style.backgroundColor);
    }
    for (const colour of backgrounds) {
      paint.fillStyle = colour;
      paint.fillRect(0, 0, 1, 1);
    }
    const background = pixel();
    const style = getComputedStyle(line);
    paint.fillStyle = style.color;
    paint.fillRect(0, 0, 1, 1);
    return {
      kind: ['file', 'hunk', 'removed', 'added'].find(kind => line.classList.contains(kind)), text: line.textContent, ink: style.color, tint: style.backgroundColor, opacity,
      background, foreground: pixel(), palette: document.documentElement.dataset['palette'],
      theme: document.documentElement.dataset['theme'],
    };
  }));
}
