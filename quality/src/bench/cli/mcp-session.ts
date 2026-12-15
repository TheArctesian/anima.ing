// A JSON-RPC conversation with `anima mcp` over its standard streams (newline-delimited, MCP stdio transport).

export interface RpcMessage {
  id?: number;
  result?: { isError?: boolean; structuredContent?: unknown };
  error?: { message: string };
}

/** Complete JSON lines in a buffer and the unfinished rest (pure). */
export function splitLines(buffer: string): { messages: RpcMessage[]; rest: string } {
  const parts = buffer.split("\n");
  const rest = parts.pop() ?? "";
  const messages = parts.filter((line) => line.trim() !== "").map((line) => JSON.parse(line) as RpcMessage);
  return { messages, rest };
}

export class McpFailed extends Error {
  constructor(what: string, detail: string) {
    super(`bench: anima mcp ${what}: ${detail}`);
    this.name = "McpFailed";
  }
}

export interface McpSession {
  /** Send one request and wait for its answer; the time is from the write to the answer line. */
  request: (method: string, params: unknown) => Promise<{ ms: number; message: RpcMessage; bytes: number }>;
  notify: (method: string) => void;
  close: () => Promise<{ exitCode: number; stderr: string }>;
}

/** Start the process and read its stdout in the background; each answer line wakes its waiting request. */
export function openMcp(argv: string[], env: Record<string, string>): McpSession {
  const child = Bun.spawn(argv, { env, stdin: "pipe", stdout: "pipe", stderr: "pipe" });
  const waiting = new Map<number, (answer: { message: RpcMessage; bytes: number }) => void>();
  let nextId = 1;
  void (async () => {
    const decoder = new TextDecoder();
    let buffer = "";
    for await (const chunk of child.stdout) {
      buffer += decoder.decode(chunk, { stream: true });
      const { messages, rest } = splitLines(buffer);
      buffer = rest;
      for (const message of messages) {
        if (message.id !== undefined) waiting.get(message.id)?.({ message, bytes: Buffer.byteLength(JSON.stringify(message)) });
      }
    }
  })();
  const write = (value: unknown): void => {
    child.stdin.write(JSON.stringify(value) + "\n");
    void child.stdin.flush();
  };
  return {
    request(method, params) {
      const id = nextId++;
      const started = performance.now();
      return new Promise((resolve, reject) => {
        const timer = setTimeout(() => reject(new McpFailed(method, "no answer in 60 s")), 60_000);
        waiting.set(id, ({ message, bytes }) => {
          clearTimeout(timer);
          waiting.delete(id);
          resolve({ ms: performance.now() - started, message, bytes });
        });
        write({ jsonrpc: "2.0", id, method, params });
      });
    },
    notify(method) {
      write({ jsonrpc: "2.0", method });
    },
    async close() {
      void child.stdin.end();
      const exitCode = await child.exited;
      return { exitCode, stderr: await new Response(child.stderr).text() };
    },
  };
}
