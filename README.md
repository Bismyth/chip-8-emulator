# CHIP-8 Emulator

A CHIP-8 emulator written in Rust, with a 64×32 display and modern CHIP-8
quirks.

## Run

```sh
cargo run
```

The emulator currently loads that ROM path on startup. Press `Esc` to quit.

## Web

To build and run the web app locally, install Node.js 24, Rust with the
`wasm32-unknown-unknown` target, and `wasm-pack`, then run:

```sh
cd web/app
npm ci
npm run wasm
npm run dev
```

## Controls

The CHIP-8 keypad maps to the keyboard as follows:

```text
1 2 3 C    1 2 3 4
4 5 6 D    Q W E R
7 8 9 E    A S D F
A 0 B F    Z X C V
```
