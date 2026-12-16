use super::{Chip8, HEIGHT, RAM_MASK, WIDTH, font};

impl Chip8 {
    pub(super) fn skip_if(&mut self, cond: bool) {
        if cond {
            self.pc = (self.pc + 2) & RAM_MASK
        }
    }

    pub(super) fn execute(&mut self, opcode: u16) {
        let nibbles = (
            (opcode & 0xF000) >> 12,
            (opcode & 0x0F00) >> 8,
            (opcode & 0x00F0) >> 4,
            (opcode & 0x00F),
        );

        let x = nibbles.1 as usize;
        let y = nibbles.2 as usize;
        let n = nibbles.3 as usize;
        let nn = (opcode & 0x00FF) as u8;
        let nnn = (opcode & 0x0FFF) as usize;

        match nibbles {
            (0x0, 0x0, 0xE, 0x0) => self.display = [false; WIDTH * HEIGHT],
            (0x0, 0x0, 0xE, 0xE) => {
                self.sp = self.sp.wrapping_sub(1) & 0xF;
                self.pc = self.stack[self.sp];
            }
            (0x1, _, _, _) => self.pc = nnn,
            (0x2, _, _, _) => {
                self.stack[self.sp] = self.pc;
                self.sp = (self.sp + 1) & 0xF;
                self.pc = nnn
            }
            (0x3, _, _, _) => self.skip_if(self.v[x] == nn),
            (0x4, _, _, _) => self.skip_if(self.v[x] != nn),
            (0x5, _, _, 0x0) => self.skip_if(self.v[x] == self.v[y]),
            (0x9, _, _, 0x0) => self.skip_if(self.v[x] != self.v[y]),
            (0x6, _, _, _) => self.v[x] = nn,
            (0x7, _, _, _) => self.v[x] = self.v[x].wrapping_add(nn),
            (0x8, _, _, _) => self.alu(x, y, nibbles.3),
            (0xA, _, _, _) => self.i = nnn,
            (0xB, _, _, _) => {
                let base = if self.quirks.jump_uses_vx {
                    self.v[x] as usize
                } else {
                    0
                };
                self.pc = (nnn + base) & RAM_MASK
            }
            (0xC, _, _, _) => {
                let b: u8 = rand::random();
                self.v[x] = b & nn;
            }
            (0xD, _, _, _) => {
                if self.quirks.display_wait && !self.vblank {
                    self.stall()
                } else {
                    self.vblank = false;
                    self.draw_sprite(x, y, n);
                }
            }
            (0xE, _, 0x9, 0xE) if self.keys[(self.v[x] & 0xF) as usize] => self.pc += 2,
            (0xE, _, 0xA, 0x1) if !self.keys[(self.v[x] & 0xF) as usize] => self.pc += 2,
            (0xF, _, 0x0, 0x7) => self.v[x] = self.delay_timer,
            (0xF, _, 0x1, 0x5) => self.delay_timer = self.v[x],
            (0xF, _, 0x1, 0x8) => self.sound_timer = self.v[x],
            (0xF, _, 0x1, 0xE) => self.i = (self.i + self.v[x] as usize) & RAM_MASK,
            (0xF, _, 0x0, 0xA) => match self.keys.iter().position(|&k| k) {
                Some(k) => self.v[x] = k as u8,
                None => self.stall(),
            },
            (0xF, _, 0x2, 0x9) => self.i = font::get_char(self.v[x] & 0xF),
            (0xF, _, 0x3, 0x3) => {
                let value = self.v[x];
                self.write(self.i, value / 100);
                self.write(self.i + 1, (value / 10) % 10);
                self.write(self.i + 2, value % 10);
            }
            (0xF, _, 0x5, 0x5) => {
                for p in 0..=x {
                    self.write(self.i + p, self.v[p]);
                }
                if self.quirks.load_store_incr_i {
                    self.i += x + 1;
                }
            }
            (0xF, _, 0x6, 0x5) => {
                for p in 0..=x {
                    self.v[p] = self.read(self.i + p);
                }
                if self.quirks.load_store_incr_i {
                    self.i += x + 1
                }
            }
            _ => eprintln!(
                "unknown opcode {opcode:#06x} at pc: {:#05x}",
                self.pc.wrapping_sub(2) & RAM_MASK
            ),
        }
    }
}
