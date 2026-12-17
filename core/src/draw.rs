use super::{Chip8, HEIGHT, WIDTH};

impl Chip8 {
    pub(super) fn draw_sprite(&mut self, x: usize, y: usize, n: usize) {
        let xc = self.v[x] as usize % WIDTH;
        let yc = self.v[y] as usize % HEIGHT;

        self.v[0xF] = 0;

        for row in 0..n {
            let pos_y = if self.quirks.sprite_wrapping {
                (yc + row) % HEIGHT
            } else if yc + row < HEIGHT {
                yc + row
            } else {
                continue;
            };

            let byte = self.read(self.i + row);

            for bit in 0..8 {
                if byte & (0x80 >> bit) == 0 {
                    continue;
                }
                let pos_x = if self.quirks.sprite_wrapping {
                    (xc + bit) % WIDTH
                } else if (xc + bit) < WIDTH {
                    xc + bit
                } else {
                    continue;
                };

                let pos = pos_y * WIDTH + pos_x;
                let pixel = &mut self.display[pos];

                self.v[0xF] |= *pixel as u8;
                *pixel = !*pixel;
            }
        }
    }
}
