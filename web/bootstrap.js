(function () {
  "use strict";

  function createController({ showReady, showFailure, log, setTimer, clearTimer }) {
    let status = "loading";
    let timer = setTimer(() => {
      if (status === "loading") fail("Startup did not complete within 15 seconds.");
    }, 15000);

    function cancel() {
      if (timer !== null) {
        clearTimer(timer);
        timer = null;
      }
    }

    function fail(detail) {
      if (status === "failed") return;
      status = "failed";
      cancel();
      log(detail);
      showFailure("WBS Builder could not start or continue. Reload to try again. " +
        "Use an up-to-date supported browser with graphics acceleration enabled.");
    }

    return {
      ready() {
        if (status !== "loading") return;
        status = "ready";
        cancel();
        showReady();
      },
      fail,
    };
  }

  function suppressCanvasContextMenu(event) {
    if (event.target && event.target.tagName === "CANVAS") event.preventDefault();
  }

  function selectWorkbook(input, createReader, onBytes, onError) {
    let settled = false;
    function finish(callback, value) {
      if (settled) return;
      settled = true;
      input.onchange = null;
      input.oncancel = null;
      callback(value);
    }

    input.value = "";
    input.oncancel = () => finish(onError, "No workbook was selected.");
    input.onchange = () => {
      const file = input.files && input.files[0];
      if (!file) {
        finish(onError, "No workbook was selected.");
        return;
      }
      if (!/\.(xls|xlsx)$/i.test(file.name)) {
        finish(onError, "Unsupported file. Select an .xls or .xlsx workbook.");
        return;
      }
      try {
        const reader = createReader();
        reader.onload = () => finish(onBytes, new Uint8Array(reader.result));
        reader.onerror = () => finish(onError, "The selected file could not be read.");
        reader.onabort = () => finish(onError, "The selected file could not be read.");
        reader.readAsArrayBuffer(file);
      } catch (error) {
        finish(onError, `The selected file could not be read: ${error}`);
      }
    };
    try {
      input.click();
    } catch (error) {
      finish(onError, `The workbook picker could not be opened: ${error}`);
    }
  }

  function selectNative(input, createReader, onBytes, onCancel, onError) {
    let settled = false;
    function finish(callback, ...values) {
      if (settled) return;
      settled = true;
      input.onchange = null;
      input.oncancel = null;
      callback(...values);
    }

    input.value = "";
    input.oncancel = () => finish(onCancel);
    input.onchange = () => {
      const file = input.files && input.files[0];
      if (!file) {
        finish(onCancel);
        return;
      }
      if (!/\.(json|xml|yaml|yml)$/i.test(file.name)) {
        finish(onError, "Unsupported file. Select a .json, .xml, .yaml, or .yml WBS file.");
        return;
      }
      try {
        const reader = createReader();
        reader.onload = () => finish(onBytes, new Uint8Array(reader.result), file.name);
        reader.onerror = () => finish(onError, "The selected file could not be read.");
        reader.onabort = () => finish(onError, "The selected file could not be read.");
        reader.readAsArrayBuffer(file);
      } catch (error) {
        finish(onError, `The selected file could not be read: ${error}`);
      }
    };
    try {
      input.click();
    } catch (error) {
      finish(onError, `The Open picker could not be opened: ${error}`);
    }
  }

  if (typeof module !== "undefined" && module.exports) {
    module.exports = { createController, suppressCanvasContextMenu, selectNative, selectWorkbook };
  }

  if (typeof window === "undefined") return;

  window.addEventListener("contextmenu", suppressCanvasContextMenu);

  window.wbsSelectFile = (onBytes, onError) => {
    selectWorkbook(document.getElementById("wbs-file-input"), () => new FileReader(), onBytes, onError);
  };
  window.wbsSelectNativeFile = (onBytes, onCancel, onError) => {
    selectNative(
      document.getElementById("wbs-native-file-input"),
      () => new FileReader(),
      onBytes,
      onCancel,
      onError,
    );
  };

  const status = document.getElementById("boot-status");
  const detail = document.getElementById("boot-detail");
  const controller = createController({
    showReady: () => { status.hidden = true; },
    showFailure: (message) => {
      document.getElementById("boot-title").textContent = "Unable to open WBS Builder";
      detail.textContent = message;
      status.hidden = false;
      status.setAttribute("role", "alert");
    },
    log: (reason) => console.error("WBS Builder:", reason),
    setTimer: (callback, delay) => window.setTimeout(callback, delay),
    clearTimer: (timer) => window.clearTimeout(timer),
  });

  // Iced delivers the frame message after its synchronous presentation turn.
  window.wbsReady = () => window.requestAnimationFrame(() => controller.ready());
  window.wbsFailed = (reason) => controller.fail(reason);
  window.addEventListener("error", (event) => {
    controller.fail(event.error || event.message || "An application resource failed to load.");
  }, true);
  window.addEventListener("unhandledrejection", (event) => controller.fail(event.reason));
  if (typeof WebAssembly === "undefined") {
    controller.fail("This browser does not support WebAssembly.");
  }
})();
