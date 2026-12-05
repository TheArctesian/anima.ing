// @vitest-environment jsdom
import { expect, it } from 'vitest';
import { keepFileDropInApp } from './file-drop';

function drag(type: 'dragover' | 'drop', types: string[]): DragEvent {
  const event = new Event(type, { cancelable: true });
  Object.defineProperty(event, 'dataTransfer', { value: { types, dropEffect: 'copy' } });
  return event as DragEvent;
}

it('keeps stray file drops from navigating away without overriding an accepting zone', () => {
  const outside = drag('dragover', ['Files']);
  keepFileDropInApp(outside);
  expect(outside.defaultPrevented).toBe(true);
  expect(outside.dataTransfer?.dropEffect).toBe('none');

  const drop = drag('drop', ['Files']);
  keepFileDropInApp(drop);
  expect(drop.defaultPrevented).toBe(true);

  const accepted = drag('dragover', ['Files']);
  accepted.preventDefault();
  keepFileDropInApp(accepted);
  expect(accepted.dataTransfer?.dropEffect).toBe('copy');

  const text = drag('drop', ['text/plain']);
  keepFileDropInApp(text);
  expect(text.defaultPrevented).toBe(false);
});
