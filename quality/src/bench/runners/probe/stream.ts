// Decode complete SSE events. Neither HTTP chunks nor content deltas are tokens.
type Fields = Record<string, unknown>;

function object(value: unknown): Fields {
  if (!value || typeof value !== "object" || Array.isArray(value)) throw new Error("Expected an object");
  return value as Fields;
}

function fragment(value: unknown): string {
  if (value == null) return "";
  if (typeof value !== "string") throw new Error("Invalid delta");
  return value;
}

function count(value: unknown): number {
  if (typeof value !== "number" || !Number.isSafeInteger(value) || value < 0) throw new Error("Invalid count");
  return value;
}

class Usage {
  private tokens?: number;
  private predicted?: number;
  private milliseconds?: unknown;

  read(packet: Fields) {
    if (packet.timings != null) {
      const timings = object(packet.timings);
      if (timings.predicted_n != null) this.predicted = count(timings.predicted_n);
      this.milliseconds = timings.predicted_ms;
    }
    if (packet.usage == null) return;
    const usage = object(packet.usage);
    const tokens = count(usage.completion_tokens);
    if (this.tokens !== undefined && tokens !== this.tokens) throw new Error("Conflicting completion counts");
    if (usage.total_tokens != null && count(usage.total_tokens) !== tokens + count(usage.prompt_tokens)) {
      throw new Error("Inconsistent token totals");
    }
    this.tokens = tokens;
  }

  rate(limit: number, elapsed: number, total: number) {
    const tokens = this.tokens;
    if (!tokens || tokens > limit || (this.predicted !== undefined && tokens !== this.predicted)) {
      throw new Error("Missing or inconsistent usage");
    }
    // Prefer native decode duration. For an unmeasurable interval (one
    // buffered chunk) use the conservative whole request rate.
    const ms = this.milliseconds;
    const native = this.predicted === tokens && typeof ms === "number" && ms > 0 && ms <= total + 1;
    const streamed = elapsed > 0 && tokens > 1 ? (tokens - 1) / elapsed : tokens / total;
    const tokensPerSecond = 1000 * (native ? tokens / ms : streamed);
    if (!Number.isFinite(tokensPerSecond) || tokensPerSecond <= 0) throw new Error("Missing timing");
    return { tokens, tokensPerSecond };
  }
}

class Tool {
  private id = "";
  private name = "";
  private args = "";
  private type = "";

  read(value: unknown) {
    const call = object(value);
    if (call.index !== 0) throw new Error("Unexpected tool index");
    this.id += fragment(call.id);
    this.type += fragment(call.type);
    const fn = object(call.function);
    this.name += fragment(fn.name);
    this.args += fragment(fn.arguments);
  }

  valid() {
    if (!this.id.trim() || this.type !== "function" || this.name !== "record_number") return false;
    const args = object(JSON.parse(this.args));
    return args.value === 7 && Object.keys(args).length === 1;
  }
}

export class Stream {
  private pending = "";
  private lines: string[] = [];
  private readonly usage = new Usage();
  private tool?: Tool;
  private done = false;
  private finish = "";
  private text = "";
  private first?: number;
  private last = 0;

  push(chunk: string, elapsed: number) {
    const lines = (this.pending + chunk).split("\n");
    this.pending = lines.pop() ?? "";
    for (const line of lines) this.line(line.trimEnd(), elapsed);
  }

  end(elapsed: number) {
    this.line(this.pending.trimEnd(), elapsed);
    this.line("", elapsed);
    if (!this.done) throw new Error("Truncated stream");
  }

  private line(line: string, elapsed: number) {
    if (line.startsWith("event:") && line.slice(6).trim() === "error") throw new Error("Error event");
    if (line.startsWith("data:")) this.lines.push(line.slice(5).trimStart());
    if (line || !this.lines.length) return;
    if (this.done) throw new Error("Late event");
    const body = this.lines.join("\n");
    this.lines = [];
    if (body === "[DONE]") this.done = true;
    else this.event(object(JSON.parse(body)), elapsed);
  }

  private event(packet: Fields, elapsed: number) {
    if (packet.error != null) throw new Error("Runner error");
    this.usage.read(packet);
    const choices: unknown = packet.choices;
    if (choices == null && packet.usage != null) return;
    if (!Array.isArray(choices) || choices.length > 1) throw new Error("Invalid choices");
    if (!choices.length) return;
    const choice = object(choices[0]);
    if (this.finish || (choice.index != null && choice.index !== 0)) throw new Error("Unexpected choice");
    this.delta(object(choice.delta ?? {}), elapsed);
    this.finish = fragment(choice.finish_reason);
    if (!["", "stop", "length", "tool_calls"].includes(this.finish)) throw new Error("Rejected generation");
  }

  private delta(delta: Fields, elapsed: number) {
    if (delta.role != null && delta.role !== "assistant") throw new Error("Unexpected role");
    if (delta.tool_calls != null) this.calls(delta.tool_calls);
    const content = fragment(delta.content);
    if (content) {
      this.text += content;
      if (content.trim()) this.first ??= elapsed;
      this.last = elapsed;
    }
  }

  private calls(value: unknown) {
    if (!Array.isArray(value)) throw new Error("Invalid tool calls");
    for (const entry of value) {
      this.tool ??= new Tool();
      this.tool.read(entry);
    }
  }

  interruptible() {
    return this.first !== undefined && !this.done && !this.finish && !this.tool;
  }

  called() {
    return this.done && this.finish === "tool_calls" && this.tool?.valid() === true;
  }

  answer() {
    if (!this.done || this.tool || this.finish === "tool_calls" || this.first === undefined) {
      throw new Error("Missing generated answer");
    }
    return { text: this.text, firstMs: this.first };
  }

  sample(limit: number, totalMs: number) {
    const { text, firstMs } = this.answer();
    return { text, firstMs, totalMs, ...this.usage.rate(limit, this.last - firstMs, totalMs) };
  }
}
