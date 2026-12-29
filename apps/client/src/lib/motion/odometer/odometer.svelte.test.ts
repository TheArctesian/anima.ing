// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import { installAnimations, played } from '../../forms/animations.fixture';
import Odometer from './Odometer.svelte';

const preference = vi.hoisted(() => ({ reduced: false }));
vi.mock('../preference', () => ({ motionPreference: () => preference }));

let app: ReturnType<typeof mount>;
function show(value: string) {
  installAnimations();
  played.length = 0;
  const props = $state({ value });
  app = mount(Odometer, { target: document.body, props });
  flushSync();
  return (next: string) => flushSync(() => { props.value = next; });
}

afterEach(async () => {
  await unmount(app);
  preference.reduced = false;
});

it('leaves the initial reading still and rolls only changed places, including carry', () => {
  const update = show('199.4%');
  expect(played).toHaveLength(0);
  update('200.4%');
  expect(played.map(({ element }) => element.getAttribute('data-previous'))).toEqual(['1', '9', '9']);
  expect(played.every(({ keyframes }) => keyframes[0]?.translate === '0 100%')).toBe(true);
  expect(document.body.textContent).toBe('200.4%');
});

it('keeps places aligned when adding a thousands separator or dropping a fraction', () => {
  const update = show('999.1 / 1024 MB');
  update('1,999 / 1024 MB');
  expect(played).toHaveLength(0);
  update('1,998 / 1024 MB');
  expect(played).toHaveLength(1);
  expect(played[0]?.element.textContent).toBe('8');
});

it('shows reduced-motion changes immediately', () => {
  preference.reduced = true;
  const update = show('09:59');
  update('10:00');
  expect(document.body.textContent).toBe('10:00');
  expect(played).toHaveLength(0);
});
