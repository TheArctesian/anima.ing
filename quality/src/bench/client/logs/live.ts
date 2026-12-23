// Events that the harness sends to the page Logs over the page's own socket, as the hub sends them: the hub writes only its own events.
import { randomUUID } from "node:crypto";
import type { BrowserContext } from "../engine.ts";

/** In the message of each such event, to count the ones that the page shows. */
export const LIVE_MARK = "bench live";

interface ClientMessage {
  id?: string;
  type?: string;
  payload?: { query?: string };
}

/** The subscription to new events after a message of the page: its id, `null` once it ended (pure). */
export function subscriptionAfter(current: string | null, message: string): string | null {
  const { id, type, payload } = JSON.parse(message) as ClientMessage;
  if (type === "subscribe" && id !== undefined && payload?.query?.includes("eventAdded") === true) return id;
  return type === "complete" && id === current ? null : current;
}

function eventOf(at: number): Record<string, unknown> {
  const device = `device-${String((at % 900) + 1).padStart(5, "0")}`;
  return {
    __typename: "Event", id: randomUUID(), at: new Date().toISOString(), severity: at % 20 === 0 ? "ERROR" : at % 5 === 0 ? "WARNING" : "INFO", source: "CHECK",
    deviceId: randomUUID(), deviceName: device, message: `${device} is ${at % 2 === 0 ? "down" : "up"} (${LIVE_MARK})`,
  };
}

export interface LiveEvents {
  /** One event; false when the page does not listen. */
  send(at: number): boolean;
}

/** Call before the page opens. */
export async function liveEvents(context: BrowserContext): Promise<LiveEvents> {
  let deliver: ((message: string) => void) | undefined;
  let subscription: string | null = null;
  await context.routeWebSocket(/\/graphql/, (socket) => {
    const hub = socket.connectToServer();
    deliver = (message) => { socket.send(message); };
    socket.onMessage((message) => {
      subscription = subscriptionAfter(subscription, String(message));
      hub.send(message);
    });
  });
  return {
    send: (at) => {
      if (subscription === null || deliver === undefined) return false;
      deliver(JSON.stringify({ id: subscription, type: "next", payload: { data: { eventAdded: eventOf(at) } } }));
      return true;
    },
  };
}
