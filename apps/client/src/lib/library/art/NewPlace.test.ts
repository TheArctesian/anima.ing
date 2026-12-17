// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { assert, expect, it, vi } from 'vitest';
import NewPlace from './NewPlace.svelte';
const request = vi.hoisted(() => vi.fn());
vi.mock('$lib/hub/context', () => ({ useHub: () => ({ request }) }));

it('requires a location for the first place and reuses its ID for a shelf', async () => {
  const created = vi.fn();
  const app = mount(NewPlace, { target: document.body, props: { places: [], busy: false, error: '', created } });
  const enter = (index: number, value: string) => {
    const input = document.querySelectorAll('input')[index];
    assert(input);
    input.value = value;
    input.dispatchEvent(new Event('input', { bubbles: true }));
    flushSync();
  };
  const expand = () => {
    const details = document.querySelector('details');
    assert(details);
    details.open = true;
    details.dispatchEvent(new Event('toggle'));
    flushSync();
  };
  try {
    expand();
    enter(0, 'House');
    const button = document.querySelector('button');
    assert(button);
    expect(button.disabled).toBe(true);
    enter(1, '-30');
    enter(2, '70');
    request.mockResolvedValueOnce({ ok: true, value: { createPlace: { id: 'home', title: 'House' } } });
    button.click();
    await vi.waitFor(() => expect(created).toHaveBeenCalledOnce());
    expect(request.mock.calls[0]?.[1].input).toMatchObject({ latitude: -30, longitude: 70, radiusM: 50 });
    expect(document.querySelector('details')?.open).toBe(false);
  } finally {
    await unmount(app);
  }
  const child = mount(NewPlace, {
    target: document.body,
    props: { places: [{ id: 'home', title: 'House' }], busy: false, error: '', created },
  });
  try {
    expand();
    enter(0, 'Shelf');
    request.mockResolvedValueOnce({ ok: true, value: { createPlace: { id: 'shelf', title: 'Shelf' } } });
    document.querySelector('button')?.click();
    await vi.waitFor(() => expect(created).toHaveBeenCalledTimes(2));
    expect(request.mock.calls[1]?.[1].input).toEqual({ name: 'Shelf', parentId: 'home', category: 'storage', icon: 'pin' });
  } finally {
    await unmount(child);
  }
});
