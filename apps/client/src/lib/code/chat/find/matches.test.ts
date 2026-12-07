// @vitest-environment jsdom
import { expect, it } from 'vitest';
import { matchesIn } from './matches';

it('finds literal text across rendered Markdown spans and skips closed content, controls, and other turns', () => {
  const transcript = document.createElement('main');
  transcript.innerHTML = `
    <p>Match (one)</p>
    <article data-turn-key="first">
      <p>match <em>(one)</em>; <a href="/elsewhere">MATCH (ONE)</a></p>
      <p>match </p><p>(one)</p>
      <button>Match (one)</button>
      <details><summary>Work</summary><p>Match (one)</p></details>
    </article>
    <article data-turn-key="second"><p>Match (one)</p></article>
  `;
  expect(matchesIn(transcript, 'Match (one)').matches.map(({ range }) => range.toString())).toEqual([
    'match (one)', 'MATCH (ONE)', 'Match (one)',
  ]);
});
