use minifb::{Key, Window};

const KEYMAP: [Key; 16] = [
    Key::X,    // 0
    Key::Key1, // 1
    Key::Key2, // 2
    Key::Key3, // 3
    Key::Q,    // 4
    Key::W,    // 5
    Key::E,    // 6
    Key::A,    // 7
    Key::S,    // 8
    Key::D,    // 9
    Key::Z,    // A
    Key::C,    // B
    Key::Key4, // C
    Key::R,    // D
    Key::F,    // E
    Key::V,    // F
];

pub fn poll_keys(window: &Window, keys: &mut [bool; 16]) {
    for (state, &key) in keys.iter_mut().zip(KEYMAP.iter()) {
        *state = window.is_key_down(key);
    }
}
