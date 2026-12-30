/** What the session on screen shows outside its pane: the toast stack is not inside the session panes, so it reads it here. */
export class OnScreen<Shown extends object> {
  current: Shown | undefined = $state.raw();

  /** The function it returns takes `shown` off, unless a different session is on screen by then. */
  readonly show = (shown: Shown): (() => void) => {
    this.current = shown;
    return () => {
      if (this.current === shown) this.current = undefined;
    };
  };
}
