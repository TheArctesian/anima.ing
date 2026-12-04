"""How the simulator reaches a hub: HTTP and WebSocket over the hub's link socket.

`anima-link` starts each stream to that socket with a PROXY v2 header whose source is the
device's link address (`link/hublink/deviceheader.go`). The simulator writes the same header,
so the hub sees each simulated device as a device of its own.
"""

import asyncio
import base64
import ipaddress
import json
import os
import struct

SIGNATURE = bytes([0x0D, 0x0A, 0x0D, 0x0A, 0x00, 0x0D, 0x0A, 0x51, 0x55, 0x49, 0x54, 0x0A])
LINK_BASE = int(ipaddress.IPv6Address("fd41:4e49:4d41::"))
TIMEOUT = 10.0  # the daemon's own limit for one request


def link_address(number):
    return ipaddress.IPv6Address(LINK_BASE + number)


def proxy_header(number):
    source, target = link_address(number).packed, link_address(1).packed
    return SIGNATURE + bytes([0x21, 0x21]) + struct.pack(">H", 36) + source + target + struct.pack(">HH", 40000, 8443)


class Peer:
    """One HTTP/1.1 connection that stays open, as the daemon's and the client's do."""

    def __init__(self, socket_path, number):
        self.socket_path, self.number = socket_path, number
        self.reader = self.writer = None
        self.lock = asyncio.Lock()

    async def open(self):
        self.reader, self.writer = await asyncio.open_unix_connection(self.socket_path, limit=1 << 22)
        if self.number is not None:  # None: a real `anima-link device`, which names itself
            self.writer.write(proxy_header(self.number))

    def close(self):
        if self.writer:
            self.writer.close()
        self.reader = self.writer = None

    async def request(self, method, path, body=b"", headers=(), timeout=TIMEOUT):
        """Returns (status, headers, body). A broken connection is opened again once."""
        async with self.lock:
            for attempt in (1, 2):
                reused = self.writer is not None
                try:
                    return await asyncio.wait_for(self._exchange(method, path, body, headers), timeout)
                except asyncio.TimeoutError:
                    self.close()
                    raise
                except (OSError, asyncio.IncompleteReadError, ValueError, IndexError):
                    self.close()
                    if attempt == 2 or not reused:
                        raise

    async def _exchange(self, method, path, body, headers):
        if self.writer is None:
            await self.open()
        lines = [f"{method} {path} HTTP/1.1", "Host: 127.0.0.1", f"Content-Length: {len(body)}"]
        if body:
            lines.append("Content-Type: application/json")
        lines += [f"{name}: {value}" for name, value in headers]
        self.writer.write(("\r\n".join(lines) + "\r\n\r\n").encode() + body)
        await self.writer.drain()
        head = (await self.reader.readuntil(b"\r\n\r\n")).decode("latin-1").split("\r\n")
        status = int(head[0].split()[1])
        answer = [tuple(part.strip() for part in line.split(":", 1)) for line in head[1:] if ":" in line]
        fields = {name.lower(): value for name, value in answer}
        if fields.get("transfer-encoding") == "chunked":
            content = await self._chunks()
        else:
            length = int(fields.get("content-length", 0))
            content = await self.reader.readexactly(length) if length else b""
        if fields.get("connection") == "close":
            self.close()
        return status, answer, content

    async def _chunks(self):
        parts = []
        while True:
            size = int((await self.reader.readuntil(b"\r\n")).split(b";")[0], 16)
            parts.append(await self.reader.readexactly(size))
            await self.reader.readexactly(2)
            if size == 0:
                return b"".join(parts)


class Subscriber:
    """The dashboard's one `graphql-transport-ws` connection."""

    def __init__(self, socket_path, number, headers):
        self.socket_path, self.number, self.headers = socket_path, number, headers

    async def run(self, documents, on_event):
        reader, writer = await asyncio.open_unix_connection(self.socket_path, limit=1 << 22)
        try:
            writer.write(proxy_header(self.number))
            key = base64.b64encode(os.urandom(16)).decode()
            lines = ["GET /graphql HTTP/1.1", "Host: 127.0.0.1", "Upgrade: websocket", "Connection: Upgrade",
                     f"Sec-WebSocket-Key: {key}", "Sec-WebSocket-Version: 13",
                     "Sec-WebSocket-Protocol: graphql-transport-ws"]
            lines += [f"{name}: {value}" for name, value in self.headers]
            writer.write(("\r\n".join(lines) + "\r\n\r\n").encode())
            head = await reader.readuntil(b"\r\n\r\n")
            if b" 101 " not in head.split(b"\r\n")[0] + b" ":
                raise OSError("upgrade refused: " + head.split(b"\r\n")[0].decode())
            await self._send(writer, {"type": "connection_init", "payload": {}})
            while True:
                message = await self._receive(reader, writer)
                if message["type"] == "connection_ack":
                    for number, document in enumerate(documents):
                        await self._send(writer, {"id": str(number), "type": "subscribe", "payload": {"query": document}})
                elif message["type"] == "ping":
                    await self._send(writer, {"type": "pong"})
                elif message["type"] in ("next", "error"):
                    on_event(message)
        finally:
            writer.close()

    @staticmethod
    async def _send(writer, message, opcode=1):
        data = message if isinstance(message, bytes) else json.dumps(message).encode()
        mask = os.urandom(4)
        size = len(data)
        head = bytes([0x80 | opcode])
        if size < 126:
            head += bytes([0x80 | size])
        else:
            head += bytes([0x80 | 126]) + struct.pack(">H", size)
        writer.write(head + mask + bytes(byte ^ mask[index % 4] for index, byte in enumerate(data)))
        await writer.drain()

    async def _receive(self, reader, writer):
        text = b""
        while True:
            first, second = await reader.readexactly(2)
            size = second & 0x7F
            if size == 126:
                size = struct.unpack(">H", await reader.readexactly(2))[0]
            elif size == 127:
                size = struct.unpack(">Q", await reader.readexactly(8))[0]
            data = await reader.readexactly(size)
            opcode = first & 0x0F
            if opcode == 8:
                raise OSError(f"closed by the hub: {data[2:].decode(errors='replace')}")
            if opcode == 9:
                await self._send(writer, data, opcode=10)
                continue
            if opcode == 10:
                continue
            text += data
            if first & 0x80:
                return json.loads(text)
