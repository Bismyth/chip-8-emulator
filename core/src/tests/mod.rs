use super::{Chip8, Quirks};

#[test]
fn jump_uses_the_profile_register() {
    for (quirks, expected) in [(Quirks::MODERN, 0x126), (Quirks::COSMAC, 0x124)] {
        let mut chip8 = Chip8::new(quirks);
        chip8.v[0] = 1;
        chip8.v[1] = 3;
        chip8.execute(0xB123);
        assert_eq!(chip8.pc, expected);
    }
}

#[test]
fn changing_quirks_restarts_the_loaded_rom() {
    let mut chip8 = Chip8::new(Quirks::MODERN);
    chip8
        .load_rom(&[0x61, 0x03, 0x62, 0x08, 0x81, 0x26])
        .unwrap();
    chip8.step();
    chip8.set_quirks(Quirks::COSMAC);
    chip8.step();
    chip8.step();
    chip8.step();
    assert_eq!(chip8.v[1], 4);
}
