const invoke = window.__TAURI__.core.invoke;
const listen = window.__TAURI__.event.listen;
const openDialog = window.__TAURI__.dialog?.open;

const archiveInput = document.querySelector("#archive-path");
const outputInput = document.querySelector("#output-path");
const archivePicker = document.querySelector("#archive-picker");
const detectButton = document.querySelector("#detect-button");
const form = document.querySelector("#extract-form");
const formatList = document.querySelector("#format-list");
const archiveKind = document.querySelector("#archive-kind");
const statusMessage = document.querySelector("#status-message");
const openedList = document.querySelector("#opened-list");

function setStatus(message, tone = "neutral") {
  statusMessage.textContent = message;
  statusMessage.dataset.tone = tone;
}

function setArchivePath(path) {
  archiveInput.value = path;
  inspectCurrentArchive();
}

function renderOpened(paths) {
  for (const path of paths) {
    const item = document.createElement("li");
    const button = document.createElement("button");
    button.type = "button";
    button.textContent = path;
    button.addEventListener("click", () => setArchivePath(path));
    item.append(button);
    openedList.prepend(item);
  }
}

async function inspectCurrentArchive() {
  const path = archiveInput.value.trim();

  if (!path) {
    archiveKind.textContent = "No archive selected";
    outputInput.value = "";
    return;
  }

  const info = await invoke("inspect_archive", { path });
  archiveKind.textContent = info.supported ? info.kind : "Unsupported";

  if (!outputInput.value.trim()) {
    outputInput.value = info.default_output;
  }
}

archiveInput.addEventListener("change", inspectCurrentArchive);
detectButton.addEventListener("click", inspectCurrentArchive);

archivePicker.addEventListener("click", async () => {
  if (!openDialog) {
    setStatus("Native file picker is unavailable. Paste the archive path instead.", "warn");
    return;
  }

  try {
    const selected = await openDialog({
      title: "Choose archive",
      multiple: false,
      directory: false,
      filters: [
        {
          name: "Archives",
          extensions: [
            "zip",
            "tar",
            "gz",
            "tgz",
            "bz2",
            "tbz2",
            "xz",
            "txz",
            "zst",
            "tzst",
          ],
        },
      ],
    });

    if (!selected) {
      return;
    }

    const path = Array.isArray(selected) ? selected[0] : selected;
    if (path) {
      setArchivePath(path);
      setStatus("");
    }
  } catch (error) {
    setStatus(String(error), "error");
  }
});

form.addEventListener("submit", async (event) => {
  event.preventDefault();

  const path = archiveInput.value.trim();
  const output = outputInput.value.trim();

  if (!path) {
    setStatus("Choose an archive first.", "warn");
    return;
  }

  setStatus("Extracting...");

  try {
    const result = await invoke("extract_to", {
      path,
      output: output || null,
    });

    setStatus(`Extracted to ${result.output}`, "success");
  } catch (error) {
    setStatus(error, "error");
  }
});

async function boot() {
  const formats = await invoke("supported_formats");
  formatList.textContent = formats.join("  ");

  const opened = await invoke("take_opened_archives");
  renderOpened(opened);
  if (opened[0]) {
    setArchivePath(opened[0]);
  }

  await listen("archives-opened", (event) => {
    const paths = event.payload || [];
    renderOpened(paths);
    if (paths[0]) {
      setArchivePath(paths[0]);
    }
  });
}

boot().catch((error) => {
  setStatus(String(error), "error");
});
