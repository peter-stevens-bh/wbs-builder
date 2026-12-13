const { test } = require("node:test");
const assert = require("node:assert/strict");
const { createController, suppressCanvasContextMenu } = require("./bootstrap.js");

test("the browser context menu is suppressed only on the app canvas", () => {
  for (const tagName of ["CANVAS", "BUTTON"]) {
    let prevented = false;
    suppressCanvasContextMenu({
      target: { tagName },
      preventDefault: () => { prevented = true; },
    });
    assert.equal(prevented, tagName === "CANVAS");
  }
});

function harness() {
  let deadline;
  const calls = { ready: 0, failed: [], logged: [], cleared: 0 };
  const controller = createController({
    showReady: () => { calls.ready++; },
    showFailure: (message) => calls.failed.push(message),
    log: (detail) => calls.logged.push(detail),
    setTimer: (callback, delay) => {
      assert.equal(delay, 15000);
      deadline = callback;
      return 1;
    },
    clearTimer: () => { calls.cleared++; },
  });
  return { controller, calls, expire: () => deadline() };
}

test("readiness removes loading once and cancels the startup watchdog", () => {
  const { controller, calls, expire } = harness();
  controller.ready();
  controller.ready();
  expire();
  assert.equal(calls.ready, 1);
  assert.equal(calls.cleared, 1);
  assert.deepEqual(calls.failed, []);
});

test("each startup failure is explicit, logged, terminal, and clears the deadline", () => {
  for (const reason of ["resource blocked", "unsupported capability", "initialization failed", "Rust panic"]) {
    const { controller, calls } = harness();
    controller.fail(reason);
    controller.ready();
    controller.fail("later error");
    assert.equal(calls.ready, 0);
    assert.equal(calls.failed.length, 1);
    assert.match(calls.failed[0], /reload/i);
    assert.deepEqual(calls.logged, [reason]);
    assert.equal(calls.cleared, 1);
  }
});

test("the watchdog reports failure and late readiness cannot hide it", () => {
  const { controller, calls, expire } = harness();
  expire();
  controller.ready();
  assert.equal(calls.ready, 0);
  assert.equal(calls.failed.length, 1);
  assert.match(calls.failed[0], /reload/i);
  assert.match(calls.logged[0], /15 seconds/);
});
