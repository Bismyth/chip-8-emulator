import { Emulator } from "./wasm/chip8_web";
import { memory } from "./wasm/chip8_web_bg.wasm";

const KEYS: Record<string, number> = {
  KeyX: 0, Digit1: 1, Digit2: 2, Digit3: 3,
  KeyQ: 4, KeyW: 5, KeyE: 6, KeyA: 7,
  KeyS: 8, KeyD: 9, KeyZ: 0xa, KeyC: 0xb,
  Digit4: 0xc, KeyR: 0xd, KeyF: 0xe, KeyV: 0xf,
};

const STEPS_PER_FRAME = 10;
const FRAME_MS = 1000 / 60;

const chip8 = new Emulator();
const canvas = document.querySelector<HTMLCanvasElement>("#screen")!;
const ctx = canvas.getContext("2d")!;
const img = ctx.createImageData(64, 32);

addEventListener("keydown", (e) => {
  e.preventDefault();
  const k = KEYS[e.code];
  if (k !== undefined) chip8.set_key(k, true);
});
addEventListener("keyup", (e) => {
  e.preventDefault();
  const k = KEYS[e.code];
  if (k !== undefined) chip8.set_key(k, false);
});

let last = 0;
let acc = 0;
let running = false;

function loop(t: number) {
  acc += t - last;
  last = t;
  while (acc >= FRAME_MS) {
    chip8.frame(STEPS_PER_FRAME);
    acc -= FRAME_MS;
  }

  const pixels = new Uint8Array(memory.buffer, chip8.display_ptr(), 64*32);

  for (let i = 0; i < pixels.length; i++) {
    const v = pixels[i] ? 255 : 0;
    img.data.set([v, v, v, 255], i * 4);
  }
  ctx.putImageData(img, 0, 0);
  requestAnimationFrame(loop);
}

document.querySelector<HTMLInputElement>("#rom")!.addEventListener("change", async (e) => {
  const file = (e.target as HTMLInputElement).files?.[0];
  if (!file) return;
  chip8.load_rom(new Uint8Array(await file.arrayBuffer()));
  if (!running) {
    running = true;
    requestAnimationFrame((t) => { last = t; loop(t); });
  }
});