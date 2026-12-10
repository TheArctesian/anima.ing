import { expect, it } from 'vitest';
import { COMPARISON_FENCE, GALLERY_FENCE, IMAGE_FENCE, imageReply } from './images';

const SOURCE = 'data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAIAAAABACAIAAABdtOgoAAAAxElEQVR4nO3RQQ2EAADEQKzw5YUUrKAJoyfiHpsmk1RB5/jeJ9153emO+UEA+4kAws0PAthPBBAOAAAA6eYHAewnAggHAACAdPODAPYTAYQDAABAuvlBAPuJAMIBAAAg3fwggP1EAOEAAACQbn4QwH4igHAAAABINz8IYD8RQDgAAACkmx8EsJ8IIBwAAADSzQ8C2E8EEA4AAADp5gcB7CcCCAcAAIB084MA9hMBhAMAAEC6+UEA+4kAwgEAACDd/OCf/QBig/G05ItkfwAAAABJRU5ErkJggg==';
const image = { src: SOURCE, alt: 'Before' };
const fallback = '**The header changed.**';

it('accepts only completed bounded inline PNG comparisons and preserves safe text when refused', () => {
  const comparison = (text: string, complete: boolean) => imageReply(COMPARISON_FENCE, text, complete);
  const encode = (src: string) => JSON.stringify({ before: { ...image, src }, after: image, fallback });
  expect(comparison(encode(SOURCE), true)).toMatchObject({ kind: 'images', images: [{ width: 128, height: 64 }, { width: 128, height: 64 }], fallback });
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

it('validates every ordered gallery entry as one unit and preserves authored fallback', () => {
  const encode = (images: unknown[]) => JSON.stringify({ images, fallback });
  const valid = [image, { ...image, alt: 'After' }];
  const parse = (entries: unknown[]) => imageReply(GALLERY_FENCE, encode(entries), true);
  expect(parse(valid)).toMatchObject({ kind: 'images', format: 'gallery', images: [{ alt: 'Before' }, { alt: 'After' }] });
  for (const invalid of [[], [image], [image, image, image, image, image], [image, { ...image, src: 'https://not-a-preview.invalid/gallery.png' }]]) {
    expect(parse(invalid)).toEqual({ kind: 'unavailable', fallback });
  }
  expect(imageReply(GALLERY_FENCE, encode(valid), false)).toEqual({ kind: 'unavailable', fallback: '' });
});

it('keeps single images on the same bounded raster and fallback contract', () => {
  expect(imageReply(IMAGE_FENCE, JSON.stringify({ image, fallback }), true)).toMatchObject({ kind: 'images', format: 'single', images: [{ alt: 'Before' }] });
  expect(imageReply(IMAGE_FENCE, JSON.stringify({ image: { ...image, src: 'data:image/svg+xml;base64,PHN2Zy8+' }, fallback }), true)).toEqual({ kind: 'unavailable', fallback });
});
