import { Emulator, QuirkProfile } from "./wasm/chip8_web";
import { memory } from "./wasm/chip8_web_bg.wasm";
import roms from "./roms";
import { applyTheme, getSavedTheme, saveTheme, themeNames } from "./theme";

const KEYS: Record<string, number> = {
  KeyX: 0,
  Digit1: 1,
  Digit2: 2,
  Digit3: 3,
  KeyQ: 4,
  KeyW: 5,
  KeyE: 6,
  KeyA: 7,
  KeyS: 8,
  KeyD: 9,
  KeyZ: 0xa,
  KeyC: 0xb,
  Digit4: 0xc,
  KeyR: 0xd,
  KeyF: 0xe,
  KeyV: 0xf,
};

const DISPLAY_WIDTH = 64;
const DISPLAY_HEIGHT = 32;
const KEY_COUNT = 16;
const STEPS_PER_FRAME = 20;
const FRAME_MS = 1000 / 60;

const chip8 = new Emulator();
const canvas = document.querySelector<HTMLCanvasElement>("#screen")!;
const ctx = canvas.getContext("2d")!;
const img = ctx.createImageData(DISPLAY_WIDTH, DISPLAY_HEIGHT);

const dialog = document.querySelector<HTMLDialogElement>("#rom-dialog")!;
const catalog = document.querySelector<HTMLDivElement>("#rom-catalog")!;
const error = document.querySelector<HTMLParagraphElement>("#rom-error")!;
const fileInput = document.querySelector<HTMLInputElement>("#rom")!;
const profile = document.querySelector<HTMLSelectElement>("#quirks")!;
const themeSelect = document.querySelector<HTMLSelectElement>("#theme")!;
const openRomButton = document.querySelector<HTMLButtonElement>("#open-rom")!;
const closeRomButton = document.querySelector<HTMLButtonElement>("#close-rom")!;
const restartButton = document.querySelector<HTMLButtonElement>("#restart")!;
const stopButton = document.querySelector<HTMLButtonElement>("#stop")!;

function errorMessage(reason: unknown) {
  return reason instanceof Error ? reason.message : String(reason);
}

// Keyboard input

function releaseKeys() {
  for (let key = 0; key < KEY_COUNT; key++) chip8.set_key(key, false);
}

function handleKeyDown(event: KeyboardEvent) {
  const key = KEYS[event.code];
  if (
    key !== undefined &&
    running &&
    !dialog.open &&
    !event.ctrlKey &&
    !event.altKey &&
    !event.metaKey
  ) {
    event.preventDefault();
    chip8.set_key(key, true);
  }
}

function handleKeyUp(event: KeyboardEvent) {
  const key = KEYS[event.code];
  if (key !== undefined) chip8.set_key(key, false);
}

addEventListener("keydown", handleKeyDown);
addEventListener("keyup", handleKeyUp);
addEventListener("blur", releaseKeys);

// Emulator rendering

const probe = document.createElement("canvas");
probe.width = probe.height = 1;
const probeCtx = probe.getContext("2d", { willReadFrequently: true })!;

function cssColorToRGB(value: string) {
  probeCtx.clearRect(0, 0, 1, 1);
  probeCtx.fillStyle = "#000"; // reset, since invalid values are ignored by fillStyle
  probeCtx.fillStyle = value;
  probeCtx.fillRect(0, 0, 1, 1);
  const [r, g, b] = probeCtx.getImageData(0, 0, 1, 1).data;
  return [r, g, b];
}

function cssVar(name: string) {
  return getComputedStyle(document.documentElement)
    .getPropertyValue(name)
    .trim();
}

let palette = { on: [255, 255, 255], off: [0, 0, 0] };

function refreshColors() {
  palette.on = cssColorToRGB(cssVar("--main-color"));
  palette.off = cssColorToRGB(cssVar("--secondary-color"));
}

let lastFrameTime = 0;
let accumulatedTime = 0;
let running = false;
let animationFrame: number | null = null;
let hasRom = false;

function drawDisplay() {
  const pixels = new Uint8Array(
    memory.buffer,
    chip8.display_ptr(),
    DISPLAY_WIDTH * DISPLAY_HEIGHT,
  );

  const { on, off } = palette;
  for (let i = 0; i < pixels.length; i++) {
    const [r, g, b] = pixels[i] ? on : off;
    img.data.set([r, g, b, 255], i * 4);
  }
  ctx.putImageData(img, 0, 0);
}

function renderFrame(time: number) {
  accumulatedTime += time - lastFrameTime;
  lastFrameTime = time;

  while (accumulatedTime >= FRAME_MS) {
    chip8.frame(STEPS_PER_FRAME);
    accumulatedTime -= FRAME_MS;
  }

  drawDisplay();
  animationFrame = requestAnimationFrame(renderFrame);
}

function startEmulator() {
  if (running) return;

  running = true;
  accumulatedTime = 0;
  animationFrame = requestAnimationFrame((time) => {
    lastFrameTime = time;
    renderFrame(time);
  });
}

function stopEmulator() {
  running = false;
  if (animationFrame !== null) cancelAnimationFrame(animationFrame);
  animationFrame = null;
  accumulatedTime = 0;
  releaseKeys();
  chip8.reset();
  drawDisplay();
}

// ROM loading

let loadSequence = 0;

async function loadRom(read: () => Promise<ArrayBuffer>) {
  const sequence = ++loadSequence;
  error.textContent = "";

  try {
    const bytes = await read();
    if (sequence !== loadSequence) return;
    chip8.load_rom(new Uint8Array(bytes));
    hasRom = true;
  } catch (reason) {
    if (sequence === loadSequence) {
      error.textContent = `Could not load ROM: ${errorMessage(reason)}`;
    }
    return;
  }

  closeDialog();
  startEmulator();
}

async function loadCatalog() {
  catalog.textContent = "Loading catalog...";

  try {
    catalog.replaceChildren();

    for (const entry of roms) {
      const button = document.createElement("button");
      button.type = "button";
      button.textContent = entry.name;
      button.addEventListener("click", () => {
        void loadRom(async () => {
          const romResponse = await fetch(new URL(entry.path, document.URL));
          if (!romResponse.ok) throw new Error(`HTTP ${romResponse.status}`);
          return romResponse.arrayBuffer();
        });
      });
      catalog.append(button);
    }
  } catch (reason) {
    catalog.textContent = `Could not load catalog: ${errorMessage(reason)}`;
  }
}

// Dialog and file controls

openRomButton.addEventListener("click", () => {
  releaseKeys();
  error.textContent = "";
  dialog.showModal();
  void loadCatalog();
});

function closeDialog() {
  if (!dialog.open || dialog.classList.contains("closing")) return;

  if (getComputedStyle(dialog).animationName === "none") {
    dialog.close();
    return;
  }

  dialog.classList.add("closing");
  dialog.addEventListener(
    "animationend",
    (event) => {
      if (event.target !== dialog) return;
      dialog.classList.remove("closing");
      dialog.close();
    },
    { once: true },
  );
}

closeRomButton.addEventListener("click", closeDialog);

// Escape would close the dialog instantly, so route it through the fade
dialog.addEventListener("cancel", (event) => {
  event.preventDefault();
  closeDialog();
});

// Clicks on the ::backdrop are dispatched to the dialog itself, so compare against its bounds
dialog.addEventListener("click", (event) => {
  const rect = dialog.getBoundingClientRect();
  const inside =
    event.clientX >= rect.left &&
    event.clientX <= rect.right &&
    event.clientY >= rect.top &&
    event.clientY <= rect.bottom;
  if (!inside) closeDialog();
});

restartButton.addEventListener("click", () => {
  chip8.reset();
  if (hasRom) startEmulator();
});

stopButton.addEventListener("click", () => {
  loadSequence++;
  stopEmulator();
});

dialog.addEventListener("close", () => {
  loadSequence++;
});

profile.addEventListener("change", () => {
  chip8.set_quirk_profile(
    profile.value === "cosmac" ? QuirkProfile.Cosmac : QuirkProfile.Modern,
  );
});

fileInput.addEventListener("change", () => {
  const file = fileInput.files?.[0];
  fileInput.value = "";
  if (file) void loadRom(() => file.arrayBuffer());
});

function setTheme(theme: (typeof themeNames)[number]) {
  applyTheme(theme);
  refreshColors();
  drawDisplay(); // repaint the current frame immediately
}

for (const name of themeNames) {
  const label = name
    .split("-")
    .map((word) => word[0].toUpperCase() + word.slice(1))
    .join(" ");
  themeSelect.add(new Option(label, name));
}

themeSelect.addEventListener("change", () => {
  const selectedTheme =
    themeNames.find((name) => name === themeSelect.value) ?? "classic";
  themeSelect.value = selectedTheme;
  setTheme(selectedTheme);
  saveTheme(selectedTheme);
});

const savedTheme = getSavedTheme();
themeSelect.value = savedTheme;
setTheme(savedTheme);
