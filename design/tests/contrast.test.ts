import { describe, expect, test } from 'bun:test';
import {
  contrastRatio,
  deriveToContrast,
  MalformedColourError,
  UnreachableContrastError,
} from '../src/contrast.ts';

const NORD_0 = '#2E3440';
const NORD_6 = '#ECEFF4';
const NORD_13 = '#EBCB8B';

describe('contrast ratio (UI-005, MAT-005)', () => {
  test('UI-005: black on white is 21:1', () => {
    expect(contrastRatio('#000000', '#FFFFFF')).toBeCloseTo(21, 9);
  });
  test('UI-005: a malformed colour is refused, never NaN', () => {
    expect(() => contrastRatio('#FFF', NORD_6)).toThrow(MalformedColourError);
    expect(() => contrastRatio('red', NORD_6)).toThrow(MalformedColourError);
    expect(() => contrastRatio('#GGGGGG', NORD_6)).toThrow(MalformedColourError);
  });
});

describe('derived light primitives (UI-005, D-27, R-086)', () => {
  test('D-27: a colour that already passes is kept at 0 %', () => {
    expect(deriveToContrast('#000000', NORD_0, NORD_6, 3)).toEqual({ colour: '#000000', mixPercent: 0 });
  });
  test('D-27: an unreachable minimum is a typed error', () => {
    expect(() => deriveToContrast(NORD_13, NORD_0, NORD_6, 30)).toThrow(UnreachableContrastError);
  });
});
