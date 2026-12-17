use super::Chip8;

impl Chip8 {
    pub(super) fn alu(&mut self, x: usize, y: usize, op: u16) {
        match op {
            0x0 => self.v[x] = self.v[y],
            0x1 => {
                self.v[x] |= self.v[y];
                if self.quirks.reset_vf {
                    self.v[0xF] = 0
                }
            }
            0x2 => {
                self.v[x] &= self.v[y];
                if self.quirks.reset_vf {
                    self.v[0xF] = 0
                }
            }
            0x3 => {
                self.v[x] ^= self.v[y];
                if self.quirks.reset_vf {
                    self.v[0xF] = 0
                }
            }
            0x4 => {
                let (sum, wrapped) = self.v[x].overflowing_add(self.v[y]);
                self.v[x] = sum;
                self.v[0xF] = wrapped as u8;
            }
            0x5 => {
                let (difference, wrapped) = self.v[x].overflowing_sub(self.v[y]);
                self.v[x] = difference;
                self.v[0xF] = !wrapped as u8;
            }
            0x7 => {
                let (difference, wrapped) = self.v[y].overflowing_sub(self.v[x]);
                self.v[x] = difference;
                self.v[0xF] = !wrapped as u8;
            }
            0x6 => {
                if self.quirks.shift_uses_vy {
                    self.v[x] = self.v[y]
                }
                let flag = self.v[x] & 1;
                self.v[x] >>= 1;
                self.v[0xF] = flag;
            }
            0xE => {
                if self.quirks.shift_uses_vy {
                    self.v[x] = self.v[y]
                }
                let flag = (self.v[x] >> 7) & 1;
                self.v[x] <<= 1;
                self.v[0xF] = flag;
            }
            _ => {}
        }
    }
}
