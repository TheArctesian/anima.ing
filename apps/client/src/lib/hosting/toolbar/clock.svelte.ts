/** A clock in milliseconds since the epoch, against which a toolbar says the age of the last read of its list. */
export class Clock {
  now = $state(0);

  constructor(private readonly read: () => number = Date.now) {
    this.now = read();
  }

  tick(): void {
    this.now = this.read();
  }
}
