// Serialized into each isolated target by replay.mjs. Leave boot and
// unrelated zero-delay tasks on the browser event loop.
export function installReplayTimers(host, setTime = () => {}) {
  let now = null;
  let delivering = false;
  let nextId = -1;
  const yieldTask = setTimeout;
  const timers = new Map();
  for (const kind of ["Timeout", "Interval"]) {
    const schedule = host["set" + kind].bind(host);
    const cancel = host["clear" + kind].bind(host);
    host["set" + kind] = (fn, delay, ...args) => {
      const wakeup = delivering && kind === "Timeout" && !(Number(delay) > 0);
      if (now === null || typeof fn !== "function" || (!wakeup && !(Number(delay) > 0))) {
        return schedule(fn, delay, ...args);
      }
      const id = nextId--;
      const ms = wakeup ? 0 : Math.max(1, Math.trunc(Number(delay)));
      timers.set(id, { fn, args, due: now + ms, repeat: kind === "Interval" ? ms : 0 });
      return id;
    };
    host["clear" + kind] = (id) => {
      if (!timers.delete(Number(id))) cancel(id);
    };
  }
  return async (ms) => {
    if (!Number.isFinite(ms) || ms < (now ?? 0)) throw Error("Invalid replay time");
    let fired = 0;
    // A callback may cancel another timer or schedule its next repeat
    // before the presentation tick. Run in deadline and registration order.
    while (timers.size) {
      let first;
      for (const [id, timer] of timers) {
        if (timer.due <= ms && (!first || timer.due < first.timer.due)) {
          first = { id, timer };
        }
      }
      if (!first) break;
      const { id, timer } = first;
      now = timer.due;
      setTime(now);
      if (timer.repeat) timer.due += timer.repeat;
      else timers.delete(id);
      if (++fired > 1000) throw Error("Replay timer queue did not settle");
      // GPUI's single-thread dispatcher resumes futures via zero-delay
      // tasks. Keep those wakeups and their microtasks at the alarm time.
      delivering = true;
      try {
        timer.fn.apply(host, timer.args);
        await new Promise((resolve) => yieldTask(resolve, 0));
      } finally {
        delivering = false;
      }
    }
    now = ms;
    setTime(now);
    return fired;
  };
}
