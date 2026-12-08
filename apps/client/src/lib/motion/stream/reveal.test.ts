import { expect, it } from 'vitest';
import { nextStreamFrame, StreamReveal } from './reveal';

it('keeps separate 150 ms deadlines when a second suffix arrives during a reveal', () => {
  const reveal = new StreamReveal('The ');
  reveal.append('The quick fox', 0);
  reveal.append('The quick fox jumps', 100);
  expect(reveal.sample(50, 'The ')).toBe('The qui');
  expect(reveal.sample(150, 'The qui')).toBe('The quick fox j');
  expect(reveal.sample(250, 'The quick fox j')).toBe('The quick fox jumps');
  expect(reveal.pending).toBe(false);
});

it('reveals suffixes that arrive within 50 ms on the first arrival’s schedule', () => {
  const reveal = new StreamReveal('Read: ');
  const first = 'abcdefghij';
  const second = 'klmnopqrst';
  const third = 'uvwxyz0123';
  reveal.append('Read: ' + first, 0);
  reveal.append('Read: ' + first + second, 49);
  reveal.append('Read: ' + first + second + third, 50);

  expect(reveal.sample(150, 'Read: ')).toBe('Read: ' + first + second + 'uvwxyz0');
  expect(reveal.sample(200, 'Read: ' + first + second)).toBe('Read: ' + first + second + third);
});

it('does not split a grapheme or briefly retract text when a suffix completes one', () => {
  const reveal = new StreamReveal('A');
  reveal.append('A👩‍💻B', 0);
  expect(reveal.sample(50, 'A')).toBe('A');
  expect(reveal.sample(150, 'A')).toBe('A👩‍💻B');

  reveal.flush('e');
  reveal.append('e\u0301lan', 0);
  expect(reveal.sample(0, 'e')).toBe('e');
  expect(reveal.sample(150, 'e')).toBe('e\u0301lan');
});

it('commits at most once per 60 Hz interval on a 120 Hz clock', () => {
  const first = nextStreamFrame(null, 0);
  expect(nextStreamFrame(first, 8)).toBeNull();
  const second = nextStreamFrame(first, 17);
  expect(second).not.toBeNull();
  expect(nextStreamFrame(second, 25)).toBeNull();
  expect(nextStreamFrame(second, 34)).not.toBeNull();
});
