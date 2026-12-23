const { test } = require("node:test");
const assert = require("node:assert/strict");
const {
  createController,
  suppressCanvasContextMenu,
  selectNative,
  selectWorkbook,
} = require("./bootstrap.js");

test("workbook picker reports cancellation and ignores late events", () => {
  const input = { value: "old", files: [], click() {} };
  const errors = [];
  selectWorkbook(input, () => { throw new Error("unexpected reader"); }, () => assert.fail(), error => errors.push(error));
  const change = input.onchange;
  input.oncancel();
  change();
  assert.deepEqual(errors, ["No workbook was selected."]);
  assert.equal(input.onchange, null);
  assert.equal(input.oncancel, null);
});

test("workbook picker reports read success and failure exactly once", () => {
  for (const outcome of ["success", "error", "abort"]) {
    const input = { value: "", files: [{ name: "work.xlsx" }], click() {} };
    const results = [];
    const reader = { result: new Uint8Array([1, 2]).buffer, readAsArrayBuffer() {} };
    selectWorkbook(input, () => reader, bytes => results.push([...bytes]), error => results.push(error));
    input.onchange();
    if (outcome !== "success") {
      reader[outcome === "error" ? "onerror" : "onabort"]();
      reader.onload();
      assert.deepEqual(results, ["The selected file could not be read."]);
    } else {
      reader.onload();
      reader.onerror();
      assert.deepEqual(results, [[1, 2]]);
    }
  }
});

test("workbook picker rejects unsupported files and picker failures", () => {
  const errors = [];
  const input = { value: "", files: [{ name: "notes.txt" }], click() {} };
  selectWorkbook(input, () => assert.fail(), () => assert.fail(), error => errors.push(error));
  input.onchange();
  assert.match(errors[0], /Unsupported file/);
  input.click = () => { throw new Error("blocked"); };
  selectWorkbook(input, () => assert.fail(), () => assert.fail(), error => errors.push(error));
  assert.match(errors[1], /could not be opened.*blocked/);
});

test("native picker accepts supported extensions and returns name with bytes", () => {
  for (const name of ["project.json", "project.XML", "project.YaMl", "PROJECT.YML"]) {
    const input = { value: "", files: [{ name }], click() {} };
    const reader = { result: new Uint8Array([1, 2]).buffer, readAsArrayBuffer() {} };
    const results = [];
    selectNative(
      input,
      () => reader,
      (bytes, selectedName) => results.push([[...bytes], selectedName]),
      () => assert.fail("unexpected cancellation"),
      error => assert.fail(error),
    );
    input.onchange();
    reader.onload();
    assert.deepEqual(results, [[[1, 2], name]]);
  }
});

test("native picker reports cancellation once and ignores later reader events", () => {
  const input = { value: "", files: [], click() {} };
  const results = [];
  selectNative(input, () => assert.fail(), () => assert.fail(), () => results.push("cancel"), error => results.push(error));
  const change = input.onchange;
  input.oncancel();
  change();
  assert.deepEqual(results, ["cancel"]);
  assert.equal(input.onchange, null);
  assert.equal(input.oncancel, null);
});

test("native picker rejects workbook files and isolates separate requests", () => {
  const input = { value: "", files: [{ name: "workbook.xlsx" }], click() {} };
  const first = [];
  selectNative(input, () => assert.fail(), () => assert.fail(), () => assert.fail(), error => first.push(error));
  input.onchange();
  assert.match(first[0], /Unsupported file/);

  const second = [];
  input.files = [];
  selectNative(input, () => assert.fail(), () => assert.fail(), () => second.push("cancel"), error => second.push(error));
  input.oncancel();
  assert.deepEqual(second, ["cancel"]);
});

test("late reader completion cannot call back into a later picker request", () => {
  const input = { value: "", files: [{ name: "work.xlsx" }], click() {} };
  const first = [];
  const second = [];
  const reader = { result: new Uint8Array([1]).buffer, readAsArrayBuffer() {} };
  selectWorkbook(input, () => reader, bytes => first.push(bytes), error => first.push(error));
  input.onchange();
  input.oncancel();
  selectWorkbook(input, () => assert.fail(), () => assert.fail(), error => second.push(error));
  reader.onload();
  assert.deepEqual(first, ["No workbook was selected."]);
  assert.deepEqual(second, []);
  input.oncancel();
  assert.deepEqual(second, ["No workbook was selected."]);
});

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
