import { expect, it } from 'vitest';
import { comparison } from './reply';

const SOURCE = 'data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAIAAAABACAIAAABdtOgoAAAAxElEQVR4nO3RQQ2EAADEQKzw5YUUrKAJoyfiHpsmk1RB5/jeJ9153emO+UEA+4kAws0PAthPBBAOAAAA6eYHAewnAggHAACAdPODAPYTAYQDAABAuvlBAPuJAMIBAAAg3fwggP1EAOEAAACQbn4QwH4igHAAAABINz8IYD8RQDgAAACkmx8EsJ8IIBwAAADSzQ8C2E8EEA4AAADp5gcB7CcCCAcAAIB084MA9hMBhAMAAEC6+UEA+4kAwgEAACDd/OCf/QBig/G05ItkfwAAAABJRU5ErkJggg==';
const image = { src: SOURCE, alt: 'Before' };
const fallback = '**The header changed.**';

it('accepts only completed bounded inline PNG comparisons and preserves safe text when refused', () => {
  const encode = (src: string) => JSON.stringify({ before: { ...image, src }, after: image, fallback });
  expect(comparison(encode(SOURCE), true)).toMatchObject({ kind: 'images', before: { width: 128, height: 64 }, fallback });
  for (const src of [
    'https://not-a-preview.invalid/test.png',
    'data:image/svg+xml;base64,PHN2Zy8+',
    SOURCE.slice(0, -12),
    SOURCE + 'AAAA',
    'data:image/png;base64,' + 'A'.repeat(140_000),
  ]) expect(comparison(encode(src), true)).toMatchObject({ kind: 'unavailable' });
  expect(comparison(encode('https://not-a-preview.invalid/test.png'), true)).toEqual({ kind: 'unavailable', fallback });
  expect(comparison(encode(SOURCE), false)).toEqual({ kind: 'unavailable', fallback: '' });
  expect(comparison(JSON.stringify({ before: image, after: image, fallback, action: 'open' }), true)).toMatchObject({ kind: 'unavailable' });
});
