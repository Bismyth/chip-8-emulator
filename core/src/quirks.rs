#[derive(Clone, Copy)]
pub struct Quirks {
    pub shift_uses_vy: bool,
    pub reset_vf: bool,
    pub display_wait: bool,
    pub load_store_incr_i: bool,
    pub jump_uses_vx: bool,
    pub sprite_wrapping: bool,
}

impl Quirks {
    pub const COSMAC: Self = Self {
        shift_uses_vy: true,
        reset_vf: true,
        display_wait: true,
        load_store_incr_i: true,
        jump_uses_vx: false,
        sprite_wrapping: false,
    };
    pub const MODERN: Self = Self {
        shift_uses_vy: false,
        reset_vf: false,
        display_wait: false,
        load_store_incr_i: false,
        jump_uses_vx: true,
        sprite_wrapping: true,
    };
}
