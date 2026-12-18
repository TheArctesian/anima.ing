import { expect, it } from 'vitest';
import { decode } from './barcode';

it('reads an EAN-13 ISBN from luminance without sending a photo', async () => {
  // Printed modules for 9780306406157, with quiet zones on either side.
  const left = ['0111011', '0001001', '0100111', '0111101', '0100111', '0101111'];
  const right = ['1011100', '1110010', '1010000', '1100110', '1001110', '1000100'];
  const line = '0'.repeat(12) + '101' + left.join('') + '01010' + right.join('') + '101' + '0'.repeat(12);
  const width = line.length * 4;
  const gray = Uint8ClampedArray.from({ length: width * 100 }, (_, i) => (line[Math.floor((i % width) / 4)] === '1' ? 0 : 255));
  expect(await decode(gray, width, 100)).toBe('9780306406157');
});
