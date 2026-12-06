import { frameNumber, MAX_DISPLAY_EDGE, packetFrom } from './avcc';

const MAX_DECODE_QUEUE = 4;

export class ScreenPlayback {
  private readonly decoder: VideoDecoder;
  private waitingForKey = true;
  private incoming: number | undefined;
  private last = 0;

  constructor(
    private readonly canvas: HTMLCanvasElement,
    private readonly context: CanvasRenderingContext2D,
    private readonly generation: number,
    private readonly signal: (drawn: boolean) => void,
  ) {
    this.decoder = new VideoDecoder({ output: (frame) => this.draw(frame), error: () => signal(false) });
  }

  close(): void {
    if (this.decoder.state !== 'closed') this.decoder.close();
    this.context.clearRect(0, 0, this.canvas.width, this.canvas.height);
  }

  receive(value: unknown): boolean {
    if (typeof value === 'string' && this.incoming === undefined) {
      this.incoming = frameNumber(value, this.generation, this.last);
      return this.incoming !== undefined;
    }
    return value instanceof ArrayBuffer && this.receiveBytes(value);
  }

  private receiveBytes(bytes: ArrayBuffer): boolean {
    const packet = packetFrom(bytes);
    if (packet === undefined) return false;
    switch (packet.kind) {
      case 'configuration':
        if (this.incoming !== undefined) return false;
        this.waitingForKey = true;
        this.decoder.reset();
        this.decoder.configure(packet.config);
        return true;
      case 'seed':
        return this.incoming === undefined;
      case 'key':
      case 'delta':
        return this.decodePicture(packet);
    }
  }

  private decodePicture(packet: { kind: 'key' | 'delta'; bytes: Uint8Array<ArrayBuffer> }): boolean {
    if (this.incoming === undefined) return false;
    this.last = this.incoming;
    this.incoming = undefined;
    if (this.decoder.state !== 'configured' || (this.waitingForKey && packet.kind === 'delta')) return true;
    if (this.decoder.decodeQueueSize >= MAX_DECODE_QUEUE) return false;
    this.waitingForKey = false;
    this.decoder.decode(new EncodedVideoChunk({ type: packet.kind, timestamp: this.last, data: packet.bytes }));
    return true;
  }

  private draw(frame: VideoFrame): void {
    try {
      if (this.decoder.state === 'closed') return;
      const width = frame.displayWidth;
      const height = frame.displayHeight;
      if (width > MAX_DISPLAY_EDGE || height > MAX_DISPLAY_EDGE) {
        this.signal(false);
        return;
      }
      if (this.canvas.width !== width) this.canvas.width = width;
      if (this.canvas.height !== height) this.canvas.height = height;
      this.context.drawImage(frame, 0, 0, width, height);
      this.signal(true);
    } finally {
      frame.close();
    }
  }
}
