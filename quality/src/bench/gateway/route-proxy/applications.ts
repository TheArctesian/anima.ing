// The applications behind the stand-in hub: what each does with a connection.
import type { Socket } from "node:net";

export type Application = (socket: Socket) => void;

/** The bytes of one message on a live connection. */
export const MESSAGE_BYTES = 100;
/** The first byte of a message that asks for two messages in a row. */
export const ASKS_FOR_TWO = "2";
/** The pause between those two, so that they leave as two writes. */
const BETWEEN_TWO_MS = 1;

const SWITCHING = "HTTP/1.1 101 Switching Protocols\r\nupgrade: websocket\r\nconnection: upgrade\r\n\r\n";

/** Calls `then` once, at the end of the head of the request. */
function atHead(socket: Socket, then: () => void): void {
  let head = "";
  const onData = (bytes: Buffer): void => {
    head += bytes.toString("latin1");
    if (!head.includes("\r\n\r\n")) return;
    socket.off("data", onData);
    then();
  };
  socket.on("data", onData);
}

/** Writes `answer` to each request, and closes. */
export const answering = (answer: Buffer): Application => (socket) => atHead(socket, () => socket.end(answer));

/** Gives back the bytes as they come. The frames of a UDP stream go back as the same frames. */
export const echo: Application = (socket) => {
  socket.pipe(socket);
};

/** Takes the upgrade to a WebSocket and gives each message back, twice when it asks for two. The proxy does not read the messages. */
export const liveEcho: Application = (socket) => {
  atHead(socket, () => {
    let waiting = Buffer.alloc(0);
    socket.on("data", (bytes: Buffer) => {
      waiting = Buffer.concat([waiting, bytes]);
      while (waiting.length >= MESSAGE_BYTES) {
        const message = waiting.subarray(0, MESSAGE_BYTES);
        waiting = waiting.subarray(MESSAGE_BYTES);
        socket.write(message);
        if (message.toString("latin1", 0, 1) === ASKS_FOR_TWO) setTimeout(() => socket.write(message), BETWEEN_TWO_MS);
      }
    });
    socket.write(SWITCHING);
  });
};
