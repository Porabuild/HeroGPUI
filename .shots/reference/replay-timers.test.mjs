import { test } from "node:test";
import assert from "node:assert/strict";
import { installReplayTimers } from "./replay-timers.mjs";

function setup(setTime) {
  const live = [];
  const host = {
    setTimeout(fn, ms) { return live.push(ms); },
    setInterval: setInterval,
    clearTimeout(id) { live.push(-id); },
    clearInterval,
  };
  return { host, live, advance: installReplayTimers(host, setTime) };
}

test("a short press never auto-repeats while screenshots are being saved", async () => {
  const { host, advance, live } = setup();
  const boot = host.setTimeout(() => {}, 500);
  await advance(0);
  host.clearTimeout(boot);
  host.setTimeout(() => {}, 0);
  assert.deepEqual(live, [500, -boot, 0]);
  let steps = 1;
  const id = host.setTimeout(() => steps++, 400);
  await advance(80);
  assert.equal(steps, 1);
  host.clearInterval(id);
  await advance(500);
  assert.equal(steps, 1);
  assert.equal(live.length, 3);
});

test("a held stepper repeats from its first 400 ms deadline", async () => {
  const { host, advance } = setup();
  const steps = [];
  await advance(120);
  host.setTimeout(function (amount) {
    assert.equal(this, host);
    steps.push(amount);
    const interval = host.setInterval(() => steps.push(amount), 60);
    host.setTimeout(() => host.clearTimeout(interval), 115);
  }, 400, 1);
  assert.equal(await advance(519.999), 0);
  assert.equal(await advance(520), 1);
  assert.equal(await advance(580), 1);
  assert.equal(await advance(640), 1);
  assert.deepEqual(steps, [1, 1]);
  await assert.rejects(advance(120), /Invalid replay time/);
});

test("nested repeat deadlines do not drift to presentation frames", async () => {
  const times = [];
  let clock = 0;
  const { host, advance } = setup((now) => (clock = now));
  await advance(0);
  function repeat() {
    times.push(clock);
    host.setTimeout(repeat, 60);
  }
  host.setTimeout(repeat, 400);
  for (let i = 1; i <= 42; i++) await advance((i * 1000) / 60);
  assert.deepEqual(times, [400, 460, 520, 580, 640, 700]);
  assert.equal(clock, 700);
});

test("executor continuations schedule from the alarm time", async () => {
  let clock = 0;
  const { host, advance } = setup((now) => (clock = now));
  const times = [];
  await advance(0);
  host.setTimeout(() => {
    queueMicrotask(() => queueMicrotask(() => {
      times.push(clock);
      host.setTimeout(() => times.push(clock), 60);
    }));
  }, 60);
  await advance(67);
  await advance(125);
  assert.deepEqual(times, [60, 120]);
});

test("zero-delay executor wakeups inherit the original alarm deadline", async () => {
  let clock = 0;
  const { host, advance } = setup((now) => (clock = now));
  const times = [];
  await advance(0);
  host.setTimeout(() => {
    host.setTimeout(() => host.setTimeout(() => {
      times.push(clock);
      host.setTimeout(() => times.push(clock), 60);
    }, 0), 0);
  }, 60);
  await advance(67);
  await advance(125);
  assert.deepEqual(times, [60, 120]);
});
