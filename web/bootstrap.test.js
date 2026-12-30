const { test } = require("node:test");
const assert = require("node:assert/strict");
const {
  createController,
  suppressCanvasContextMenu,
  selectNative,
  selectWorkbook,
  handoffBlob,
  handoffMarkdown,
  saveWithHandle,
  saveWithPicker,
  openLink,
  readClipboard,
} = require("./bootstrap.js");

test("clipboard read returns text and reports unavailable or denied access", async () => {
  for (const [clipboard, expected] of [
    [{ readText: () => Promise.resolve("https://example.com/") }, "https://example.com/"],
    [{ readText: () => Promise.reject(new Error("denied")) }, null],
    [undefined, null],
    [{ readText() { throw new Error("unavailable"); } }, null],
  ]) {
    const result = await new Promise(resolve => readClipboard({ navigator: { clipboard } }, resolve));
    assert.equal(result, expected);
  }
});

test("open link isolates the window before navigating and reports browser failures", () => {
  let destination;
  const popup = {
    opener: {},
    location: { replace(url) { assert.equal(popup.opener, null); destination = url; } },
    close() {},
  };
  assert.equal(openLink({ open: () => popup }, "https://example.com"), "");
  assert.equal(destination, "https://example.com");
  assert.match(openLink({ open: () => null }, "https://example.com"), /blocked/);
  assert.match(openLink({ open() { throw new Error("denied"); } }, "https://example.com"), /denied/);
  let closed = false;
  const blocked = {
    set opener(_) {},
    get opener() { return {}; },
    close() { closed = true; },
  };
  assert.match(openLink({ open: () => blocked }, "https://example.com"), /isolate/);
  assert.equal(closed, true);
});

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

test("FSA writes verify only after close and retain the writable handle token", async () => {
  const events = [];
  const handle = { createWritable: async () => ({
    write: async bytes => events.push(["write", [...bytes]]),
    close: async () => events.push(["close"]),
  }) };

  const result = await saveWithHandle(
    handle,
    new Uint8Array([1, 2, 3]),
    "token-7",
    "plan.json",
    "json",
  );

  assert.deepEqual(events, [["write", [1, 2, 3]], ["close"]]);
  assert.deepEqual(result, {
    token: "token-7",
    name: "plan.json",
    format: "json",
    outcome: "verified",
  });
});

test("native picker bytes round trip through a verified browser handle save", async () => {
  const input = { value: "", files: [{ name: "roundtrip.json" }], click() {} };
  const source = new Uint8Array([1, 2, 3, 4]);
  const reader = { result: source.buffer, readAsArrayBuffer() {} };
  const selected = await new Promise((resolve, reject) => {
    selectNative(input, () => reader, (_bytes, name) => resolve({ bytes: _bytes, name }), reject, reject);
    input.onchange();
    reader.onload();
  });
  const writes = [];
  const handle = { createWritable: async () => ({
    write: async bytes => writes.push([...bytes]),
    close: async () => {},
  }) };

  const saved = await saveWithHandle(
    handle,
    selected.bytes,
    "roundtrip-token",
    selected.name,
    "json",
  );

  assert.deepEqual(writes, [[1, 2, 3, 4]]);
  assert.deepEqual(saved, {
    token: "roundtrip-token",
    name: "roundtrip.json",
    format: "json",
    outcome: "verified",
  });
});

test("FSA Save As chooses bytes by extension and classifies cancel and failure", async () => {
  const encodings = {
    json: new Uint8Array([1]),
    xml: new Uint8Array([2]),
    yaml: new Uint8Array([3]),
  };
  const handles = [];
  const createHandle = (name, fail = false) => ({
    name,
    async createWritable() {
      return {
        async write(bytes) {
          if (fail) throw new Error("permission denied");
          handles.push([...bytes]);
        },
        async close() {},
      };
    },
  });
  const shown = [];
  const selected = await saveWithPicker(
    options => {
      shown.push(options);
      return Promise.resolve(createHandle("picked.XML"));
    },
    encodings,
    "plan",
    () => "new-token",
  );
  assert.deepEqual(selected, {
    token: "new-token",
    name: "picked.XML",
    format: "xml",
    outcome: "verified",
  });
  assert.deepEqual(handles, [[2]]);
  assert.match(shown[0].suggestedName, /\.json$/);
  const yamlShown = [];
  await saveWithPicker(
    options => {
      yamlShown.push(options);
      return Promise.resolve(createHandle("picked.yml"));
    },
    encodings,
    "existing.xml",
    () => "yaml-token",
  );
  assert.equal(yamlShown[0].suggestedName, "existing.xml");

  const cancelled = await saveWithPicker(
    () => Promise.reject(Object.assign(new Error("cancel"), { name: "AbortError" })),
    encodings,
    "plan",
    () => "unused",
  ).catch(error => error);
  assert.equal(cancelled.name, "AbortError");

  await assert.rejects(
    saveWithPicker(
      () => Promise.resolve(createHandle("picked.json", true)),
      encodings,
      "plan",
      () => "token",
    ),
    /permission denied/,
  );
});

test("Blob handoff is explicit and leaves persistence verification unclaimed", () => {
  const events = [];
  const links = [];
  const environment = {
    Blob: class {
      constructor(parts, options) {
        events.push(["blob", [...parts[0]], options.type]);
      }
    },
    URL: {
      createObjectURL(blob) {
        events.push(["create", blob.constructor.name]);
        return "blob:test";
      },
      revokeObjectURL(url) {
        events.push(["revoke", url]);
      },
    },
    document: {
      createElement(tag) {
        assert.equal(tag, "a");
        const link = {
          click() { events.push(["click", this.download]); },
          remove() { events.push(["remove"]); },
        };
        links.push(link);
        return link;
      },
    },
    setTimeout(callback) {
      events.push(["timer"]);
      callback();
    },
  };

  const result = handoffBlob(
    environment,
    new Uint8Array([4, 5]),
    "plan.yaml",
    "yaml",
  );

  assert.equal(links[0].download, "plan.yaml");
  assert.deepEqual(result, { outcome: "handed-off" });
  assert(events.some(event => event[0] === "click"));
  assert(events.some(event => event[0] === "revoke"));
});

test("Markdown download uses Markdown MIME, the supplied name, and only reports handoff", () => {
  const events = [];
  const environment = {
    Blob: class {
      constructor(parts, options) {
        events.push(["blob", [...parts[0]], options.type]);
      }
    },
    URL: {
      createObjectURL: () => "blob:markdown",
      revokeObjectURL: url => events.push(["revoke", url]),
    },
    document: {
      createElement: () => ({
        click() { events.push(["click", this.download]); },
        remove() {},
      }),
    },
    setTimeout: callback => callback(),
  };
  const result = handoffMarkdown(environment, new Uint8Array([35, 32, 88]), "plan.md");

  assert.deepEqual(result, { outcome: "handed-off" });
  assert.deepEqual(events[0], [
    "blob",
    [35, 32, 88],
    "text/markdown;charset=utf-8",
  ]);
  assert(events.some(event => event[0] === "click" && event[1] === "plan.md"));
  assert(events.some(event => event[0] === "revoke"));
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
