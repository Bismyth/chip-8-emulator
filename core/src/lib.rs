mod alu;
mod draw;
mod execute;
mod font;
mod quirks;

pub use quirks::Quirks;

#[cfg(test)]
mod tests;

const START_ADDR: usize = 0x200;
const RAM_SIZE: usize = 4096;
pub const WIDTH: usize = 64;
pub const HEIGHT: usize = 32;

const RAM_MASK: usize = RAM_SIZE - 1;

pub struct Chip8 {
    ram: [u8; RAM_SIZE],
    rom: Vec<u8>,
    v: [u8; 16],
    i: usize,
    pc: usize,
    stack: [usize; 16],
    sp: usize,
    pub keys: [bool; 16],
    pub display: [bool; WIDTH * HEIGHT],
    delay_timer: u8,
    sound_timer: u8,
    vblank: bool,
    quirks: Quirks,
    rng: u32,
}

fn load_ram() -> [u8; 4096] {
    let mut ram = [0; RAM_SIZE];
    font::load(&mut ram);
    ram
}

impl Chip8 {
    pub fn new(q: Quirks) -> Self {
        Self {
            ram: load_ram(),
            rom: Vec::new(),
            v: [0; 16],
            i: 0,
            pc: START_ADDR,
            stack: [0; 16],
            sp: 0,
            keys: [false; 16],
            display: [false; WIDTH * HEIGHT],
            delay_timer: 0,
            sound_timer: 0,
            vblank: false,
            quirks: q,
            rng: 0x9E3779B9,
        }
    }

    fn read(&self, addr: usize) -> u8 {
        self.ram[addr & RAM_MASK]
    }

    fn write(&mut self, addr: usize, val: u8) {
        self.ram[addr & RAM_MASK] = val;
    }

    pub fn load_rom(&mut self, rom: &[u8]) -> Result<(), &'static str> {
        if rom.len() + START_ADDR > RAM_SIZE {
            return Err("ROM too large");
        }
        self.ram[START_ADDR..START_ADDR + rom.len()].copy_from_slice(rom);

        self.rom = rom.to_vec();

        Ok(())
    }

    pub fn reset(&mut self) {
        let rom = std::mem::take(&mut self.rom);
        *self = Self::new(self.quirks);
        self.ram[START_ADDR..START_ADDR + rom.len()].copy_from_slice(&rom);
        self.rom = rom;
    }

    pub fn set_quirks(&mut self, quirks: Quirks) {
        self.quirks = quirks;
        self.reset();
    }

    fn stall(&mut self) {
        self.pc = self.pc.wrapping_sub(2) & RAM_MASK
    }

    pub fn tick_timers(&mut self) {
        self.delay_timer = self.delay_timer.saturating_sub(1);
        self.sound_timer = self.sound_timer.saturating_sub(1);
        self.vblank = true;
    }

    pub fn step(&mut self) -> Option<(u16, usize)> {
        let hi = self.read(self.pc) as u16;
        let lo = self.read(self.pc + 1) as u16;
        self.pc = (self.pc + 2) & RAM_MASK;
        self.execute((hi << 8) | lo)
    }

    fn rnd(&mut self) -> u8 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        self.rng as u8
    }
}
