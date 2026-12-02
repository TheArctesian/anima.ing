import { describe, expect, test } from 'bun:test';
import type { IconNode } from '../../src/icons/svg.ts';
import { tileOf, type Backdrop } from '../../src/icons/tile.ts';

const BACKDROP: Backdrop = {
  surfaces: { dark: ['#1B1D21', '#3B4252'], light: ['#E5E9F0', '#FFFFFF'] },
  tiles: { dark: ['#16181B'], light: ['#F6F7F8'] },
};

function painted(...fills: string[]): IconNode[] {
  return fills.map((fill) => ['path', { d: 'M0 0h24v24H0z', fill }]);
}

describe('the tile behind a faint colour mark (UI-014, R-NEW-brandcolour)', () => {
  test('puts a dark mark on a light tile in the dark appearance only', () => {
    expect(tileOf('debian', painted('#A80030'), '#A80030', BACKDROP)).toEqual({ appearances: ['dark'], shade: 'light' });
  });

  test('puts a light mark on a dark tile in the light appearance only', () => {
    expect(tileOf('grafana', painted('#FFF100'), '#FFF100', BACKDROP)).toEqual({ appearances: ['light'], shade: 'dark' });
  });

  test('puts a middle mark that is faint in both appearances on the tile where it has the most contrast', () => {
    expect(tileOf('mid', painted('#1793D1'), '#1793D1', BACKDROP)).toEqual({ appearances: ['dark', 'light'], shade: 'dark' });
  });

  test('gives a tile in the dark appearance to a mark whose black parts would vanish there', () => {
    expect(tileOf('linux', painted('#000000', '#FFFFFF', '#E68C3F'), '#E68C3F', BACKDROP)).toMatchObject({ appearances: ['dark', 'light'], shade: 'light' });
  });

  test('gives no tile to a mark that is 3:1 or more on each surface of each appearance', () => {
    expect(tileOf('strong', painted('#D2492F'), '#D2492F', { ...BACKDROP, surfaces: { dark: ['#000000'], light: ['#FFFFFF'] } })).toBeUndefined();
  });
});
