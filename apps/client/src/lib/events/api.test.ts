import { describe, expect, it } from 'vitest';
import { fakeHub } from '$lib/devices/hub.fixture';
import type { HubError } from '$lib/hub/hub';
import { eventsApi, type LogEvent } from './api';

function sinkOf() {
  const heard: (LogEvent | HubError | 'complete')[] = [];
  return {
    heard,
    sink: {
      next: (value: LogEvent) => heard.push(value),
      error: (error: HubError) => heard.push(error),
      complete: () => heard.push('complete'),
    },
  };
}

describe('eventsApi.watch', () => {
  it('LOG-010 forwards the end of the subscription when the hub closes, and a later watch ends at once', async () => {
    const fake = fakeHub();
    const { heard, sink } = sinkOf();
    eventsApi(fake.hub).watch('INFO', sink);
    await fake.hub.close();
    eventsApi(fake.hub).watch('INFO', sink);
    expect(heard).toEqual(['complete', 'complete']);
    expect(fake.listeners('EventAdded')).toBe(0);
  });
});
