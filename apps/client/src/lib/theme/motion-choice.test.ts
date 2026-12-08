// @vitest-environment jsdom
import { describe, expect, it } from 'vitest';
import { DEFAULT_MOTION, storedMotion } from './motion-choice';

function memoryStorage(entries: Record<string, string> = {}): Storage {
  const values = new Map(Object.entries(entries));
  return {
    get length() {
      return values.size;
    },
    clear: () => {
      values.clear();
    },
    getItem: (key) => values.get(key) ?? null,
    key: (index) => [...values.keys()][index] ?? null,
    removeItem: (key) => {
      values.delete(key);
    },
    setItem: (key, value) => {
      values.set(key, value);
    },
  };
}

describe('storedMotion (MOT-043, D-28)', () => {
  it('MOT-043: is System when nothing is stored', () => {
    expect(DEFAULT_MOTION).toBe('system');
    expect(storedMotion(memoryStorage())).toBe('system');
  });

  it('MOT-043: an unknown stored value gives System, and is never passed on', () => {
    for (const text of ['on', 'REDUCE', '', 'reduce"] body{', ' full', 'true']) {
      expect(storedMotion(memoryStorage({ 'anima.motion': text }))).toBe('system');
    }
  });

  it('MOT-043: a storage that refuses to be read gives System', () => {
    const refusing: Storage = {
      ...memoryStorage(),
      getItem: () => {
        throw new Error('refused');
      },
    };
    expect(storedMotion(refusing)).toBe('system');
  });
});
