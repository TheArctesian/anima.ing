/* One guarded read: a generation counter drops late replies and lock clears them. */
window.AnimaReading = {
  /*
   * value is undefined before the first answer and null when the read failed.
   * keepOnFailure keeps the last good value and sets failed instead of null.
   * supersede lets a new refresh replace one in flight; otherwise it waits.
   * changed runs when an answer settles, and also on start when notifyStart is set,
   * unless equal says the new value matches the old one.
   */
  create({call, op, args, accept = value => value, keepOnFailure = false, supersede = false,
    notifyStart = false, equal, changed = () => {}}) {
    let value;
    let loading = false;
    let failed = false;
    let observedAt = null;
    let generation = 0;
    let running;

    function clear() {
      generation++;
      value = observedAt = undefined;
      loading = failed = false;
    }

    /** A read that is under way is the answer to a second refresh, unless supersede is set. */
    function refresh() {
      if (!loading || supersede) running = read();
      return running;
    }

    async function read() {
      const request = ++generation;
      loading = true;
      if (notifyStart) changed();
      let next;
      let ok = true;
      try {
        next = accept(await call(op, args));
      } catch {
        ok = false;
      }
      if (request !== generation) return;
      loading = false;
      failed = !ok;
      const previous = value;
      if (ok) {
        value = next;
        observedAt = new Date();
      } else if (!keepOnFailure || value === undefined) {
        value = keepOnFailure ? undefined : null;
      }
      if (equal?.(previous, value)) return;
      changed();
    }

    return {
      clear, refresh,
      get value() { return value; },
      get loading() { return loading; },
      get failed() { return failed; },
      get observedAt() { return observedAt; },
      get generation() { return generation; },
    };
  },
};
