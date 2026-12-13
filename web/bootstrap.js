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

  if (typeof module !== "undefined" && module.exports) {
    module.exports = { createController, suppressCanvasContextMenu };
  }

  if (typeof window === "undefined") return;

  window.addEventListener("contextmenu", suppressCanvasContextMenu);

  window.wbsSelectFile = (onBytes, onError) => {
    const input = document.getElementById("wbs-file-input");
    input.value = "";
    input.onchange = () => {
      const file = input.files && input.files[0];
      if (!file) {
        onError("No workbook was selected.");
        return;
      }
      if (!/\.(xls|xlsx)$/i.test(file.name)) {
        onError("Unsupported file. Select an .xls or .xlsx workbook.");
        return;
      }
      const reader = new FileReader();
      reader.onload = () => onBytes(new Uint8Array(reader.result));
      reader.onerror = () => onError("The selected file could not be read.");
      reader.readAsArrayBuffer(file);
    };
    input.click();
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
