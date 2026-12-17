use chip8_core::{Chip8, Quirks};

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Emulator {
    chip8: Chip8,
}

#[wasm_bindgen]
pub enum QuirkProfile {
    Modern,
    Cosmac,
}

#[wasm_bindgen(inline_js = r#"
export function warnUnknownOpcode(opcode, pc) {
    console.warn("Unknown opcode and PC:", opcode, pc);
}
"#)]
unsafe extern "C" {
    #[wasm_bindgen(js_name = warnUnknownOpcode)]
    fn warn_unknown_opcode(opcode: u16, pc: usize);
}

#[wasm_bindgen]
impl Emulator {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Emulator {
        Emulator {
            chip8: Chip8::new(Quirks::MODERN),
        }
    }

    pub fn reset(&mut self) {
        self.chip8.reset();
    }

    pub fn load_rom(&mut self, rom: &[u8]) -> Result<(), JsError> {
        self.chip8.load_rom(rom).map_err(JsError::new)?;
        self.chip8.reset();
        Ok(())
    }

    pub fn set_quirk_profile(&mut self, profile: QuirkProfile) {
        self.chip8.set_quirks(match profile {
            QuirkProfile::Modern => Quirks::MODERN,
            QuirkProfile::Cosmac => Quirks::COSMAC,
        });
    }

    pub fn set_key(&mut self, k: usize, down: bool) {
        if k < 16 {
            self.chip8.keys[k] = down;
        }
    }

    /// One 60Hz frame: N instructions, then tick timers.
    pub fn frame(&mut self, steps: usize) {
        for _ in 0..steps {
            if let Some((opcode, pc)) = self.chip8.step() {
                warn_unknown_opcode(opcode, pc);
            }
        }
        self.chip8.tick_timers();
    }

    pub fn display_ptr(&self) -> usize {
        self.chip8.display.as_ptr() as usize
    }
}

impl Default for Emulator {
    fn default() -> Self {
        Self::new()
    }
}
