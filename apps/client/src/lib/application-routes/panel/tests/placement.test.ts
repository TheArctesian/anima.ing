import { expect, it } from 'vitest';
import { placeAtEnd } from '../placement';

const MENU = { width: 180, height: 200 };
const ROOM = { width: 390, height: 800 };

it('HOST-076: the menu of a row ends where its button ends, and opens upward near the bottom', () => {
  expect(placeAtEnd({ top: 100, bottom: 140, right: 370 }, MENU, ROOM, 8)).toEqual({ left: 190, top: 140 });
  expect(placeAtEnd({ top: 700, bottom: 740, right: 370 }, MENU, ROOM, 8)).toEqual({ left: 190, top: 500 });
});

it('HOST-076: the menu stays in a window that has no room on either side', () => {
  expect(placeAtEnd({ top: 90, bottom: 130, right: 100 }, MENU, { width: 390, height: 240 }, 8)).toEqual({ left: 8, top: 8 });
});
