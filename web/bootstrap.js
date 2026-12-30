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

  function formatForName(name) {
    if (/\.json$/i.test(name)) return "json";
    if (/\.xml$/i.test(name)) return "xml";
    if (/\.(yaml|yml)$/i.test(name)) return "yaml";
    return null;
  }

  function mimeForFormat(format) {
    return {
      json: "application/json",
      xml: "application/xml",
      yaml: "application/yaml",
    }[format] || "application/octet-stream";
  }

  async function saveWithHandle(handle, bytes, token, name, format) {
    const writable = await handle.createWritable();
    await writable.write(bytes);
    await writable.close();
    return { token, name, format, outcome: "verified" };
  }

  async function saveWithPicker(
    showPicker,
    encodings,
    suggestedName,
    nextToken,
    retainHandle = () => {},
  ) {
    const name = formatForName(suggestedName)
      ? suggestedName
      : `${suggestedName.replace(/\.[^.\\/]+$/, "")}.json`;
    const handle = await showPicker({
      suggestedName: name,
      types: [
        { description: "JSON WBS file", accept: { "application/json": [".json"] } },
        { description: "XML WBS file", accept: { "application/xml": [".xml"] } },
        {
          description: "YAML WBS file",
          accept: { "application/yaml": [".yaml", ".yml"] },
        },
      ],
      excludeAcceptAllOption: true,
    });
    const format = formatForName(handle.name);
    if (format === null) throw new Error(`Unsupported save name: ${handle.name}`);
    const token = nextToken();
    const result = await saveWithHandle(handle, encodings[format], token, handle.name, format);
    retainHandle(token, handle);
    return result;
  }

  function handoffBlob(environment, bytes, filename, format) {
    return handoffDownload(environment, bytes, filename, mimeForFormat(format));
  }

  function handoffMarkdown(environment, bytes, filename) {
    return handoffDownload(environment, bytes, filename, "text/markdown;charset=utf-8");
  }

  function handoffDownload(environment, bytes, filename, mimeType) {
    const blob = new environment.Blob([bytes], { type: mimeType });
    const url = environment.URL.createObjectURL(blob);
    const link = environment.document.createElement("a");
    link.href = url;
    link.download = filename;
    if (environment.document.body) environment.document.body.appendChild(link);
    link.click();
    if (link.remove) link.remove();
    environment.setTimeout(() => environment.URL.revokeObjectURL(url), 0);
    return { outcome: "handed-off" };
  }

  function fileSystemAccessAvailable(host) {
    return typeof host.showSaveFilePicker === "function";
  }

  function openLink(host, url) {
    let opened;
    try {
      opened = host.open("about:blank", "_blank");
      if (!opened) return "The browser blocked the new window.";
      opened.opener = null;
      if (opened.opener !== null) {
        opened.close();
        return "The browser could not isolate the new window.";
      }
      opened.location.replace(url);
      return "";
    } catch (error) {
      if (opened) opened.close();
      return `The browser could not open the link: ${error}`;
    }
  }

  function readClipboard(host, callback) {
    try {
      if (!host.navigator.clipboard || !host.navigator.clipboard.readText) {
        callback(null);
        return;
      }
      host.navigator.clipboard.readText().then(callback, () => callback(null));
    } catch (_) {
      callback(null);
    }
  }

  if (typeof module !== "undefined" && module.exports) {
    module.exports = {
      createController,
      suppressCanvasContextMenu,
      selectNative,
      selectWorkbook,
      handoffBlob,
      handoffMarkdown,
      saveWithHandle,
      saveWithPicker,
      fileSystemAccessAvailable,
      openLink,
      readClipboard,
    };
  }

  if (typeof window === "undefined") return;

  window.wbsOpenLink = url => openLink(window, url);
  window.wbsReadClipboard = callback => readClipboard(window, callback);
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
  const writableHandles = new Map();
  let nextWritableHandle = 0;
  function reportSaveFailure(error, onCancel, onError) {
    if (error && error.name === "AbortError") onCancel();
    else onError(error && error.message ? error.message : "The file could not be saved.");
  }
  window.wbsSupportsFileSystemAccess = () => fileSystemAccessAvailable(window);
  window.wbsSaveNativeFile = (token, bytes, name, format, onVerified, onCancel, onError) => {
    const handle = writableHandles.get(token);
    if (!handle) {
      onError("The previous browser file handle is no longer available. Use Save As.");
      return;
    }
    saveWithHandle(handle, bytes, token, name, format)
      .then(result => onVerified(result.token, result.name, result.format))
      .catch(error => reportSaveFailure(error, onCancel, onError));
  };
  window.wbsSaveNativeFileAs = (
    json,
    xml,
    yaml,
    suggestedName,
    onVerified,
    onCancel,
    onError,
  ) => {
    saveWithPicker(
      options => window.showSaveFilePicker(options),
      { json, xml, yaml },
      suggestedName,
      () => `wbs-file-${++nextWritableHandle}`,
      (token, handle) => writableHandles.set(token, handle),
    )
      .then(result => onVerified(result.token, result.name, result.format))
      .catch(error => reportSaveFailure(error, onCancel, onError));
  };
  window.wbsHandoffNativeFile = (bytes, name, format, onHandedOff, onError) => {
    try {
      handoffBlob(window, bytes, name, format);
      onHandedOff();
    } catch (error) {
      onError(error && error.message ? error.message : "The download could not be started.");
    }
  };
  window.wbsDownloadMarkdown = (bytes, name) => {
    try {
      handoffMarkdown(window, bytes, name);
      return true;
    } catch (error) {
      console.error("WBS Builder: Markdown download could not be started.", error);
      return false;
    }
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
