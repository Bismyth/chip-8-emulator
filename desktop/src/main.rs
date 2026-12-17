use anyhow::{Result, anyhow};
use minifb::{Key, Scale, Window, WindowOptions};
use std::fs;

use chip8_core::{Chip8, HEIGHT, Quirks, WIDTH};

mod input;
use input::poll_keys;

const INSTRUCTIONS_PER_FRAME: usize = 10;

fn main() -> Result<()> {
    let mut chip8 = Chip8::new(Quirks::MODERN);
    let loaded = fs::read("roms/slipperyslope.ch8")?;

    chip8.load_rom(&loaded).map_err(|e| anyhow!(e))?;

    let mut buffer: Vec<u32> = vec![0; WIDTH * HEIGHT];

    let mut window = Window::new(
        "Chip8 Emulator",
        WIDTH,
        HEIGHT,
        WindowOptions {
            scale: Scale::X16, // upscale so it isn't tiny
            ..WindowOptions::default()
        },
    )?;

    window.set_target_fps(60);

    while window.is_open() && !window.is_key_down(Key::Escape) {
        poll_keys(&window, &mut chip8.keys);

        for _ in 0..INSTRUCTIONS_PER_FRAME {
            if let Some((opcode, pc)) = chip8.step() {
                eprintln!("unknown opcode {opcode:#06x} at pc: {pc:#05x}");
            }
        }
        chip8.tick_timers();

        for (pixel, &on) in buffer.iter_mut().zip(chip8.display.iter()) {
            *pixel = if on { 0x00FFFFFF } else { 0 };
        }
        window.update_with_buffer(&buffer, WIDTH, HEIGHT)?;
    }

    Ok(())
}
