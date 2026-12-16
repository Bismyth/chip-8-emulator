use super::{Chip8, HEIGHT, WIDTH};

impl Chip8 {
    pub(super) fn draw_sprite(&mut self, x: usize, y: usize, n: usize) {
        let xc = self.v[x] as usize % WIDTH;
        let yc = self.v[y] as usize % HEIGHT;

        self.v[0xF] = 0;

        for row in 0..n.min(HEIGHT - yc) {
            let byte = self.read(self.i + row);

            for bit in 0..8.min(WIDTH - xc) {
                if byte & (0x80 >> bit) == 0 {
                    continue;
                }

                let pos = (yc + row) * WIDTH + xc + bit;
                let pixel = &mut self.display[pos];

                self.v[0xF] |= *pixel as u8;
                *pixel = !*pixel;
            }
        }
    }
}
