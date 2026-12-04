//! The controllers: two pads on the joypad ports, and the console's pause button.
//!
//! **The bits** rest on two documents that agree: row 7 of the SC-3000's keyboard matrix
//! (Charles MacDonald, "Sega SC-3000H hardware notes", 2004, section 5), where the two joysticks
//! are read as port A bits 0 to 7 (1 up, down, left, right, TL, TR, 2 up, down) and port B bits 0
//! to 3 (2 left, right, TL, TR), and SMS Power!'s "Peripheral Ports" page, which gives the same
//! layout for ports $DC and $DD of the Master System, whose pads are the same. SMS Power!'s "I/O
//! port map (SG-1000)" puts joypad 1 on even and joypad 2 on odd ports from $C0 to $FF. All are
//! low while pressed ("Joypad" page).

/// The buttons of one pad, as bits of the `u16` that [`crate::Console::run_frame`] takes.
pub mod button {
    /// Up.
    pub const UP: u16 = 1 << 0;
    /// Down.
    pub const DOWN: u16 = 1 << 1;
    /// Left.
    pub const LEFT: u16 = 1 << 2;
    /// Right.
    pub const RIGHT: u16 = 1 << 3;
    /// Button 1 (TL), on the left.
    pub const ONE: u16 = 1 << 4;
    /// Button 2 (TR), on the right.
    pub const TWO: u16 = 1 << 5;
    /// The console's pause button. Only player 1's counts.
    pub const PAUSE: u16 = 1 << 6;
    /// All of them.
    pub const ALL: u16 = (1 << 7) - 1;
}

/// What the two pads hold now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pads {
    held: [u16; 2],
}

impl Pads {
    /// The buttons now held.
    pub fn set(&mut self, held: [u16; 2]) {
        self.held = held;
    }

    /// Pause on player 1's pad.
    #[must_use]
    pub fn pause(&self) -> bool {
        self.held[0] & button::PAUSE != 0
    }

    /// The even port: pad 1, and pad 2's up and down.
    #[must_use]
    pub fn even(&self) -> u8 {
        let [one, two] = self.held;
        !((one & 0x3F) as u8 | ((two & 0x03) as u8) << 6)
    }

    /// The odd port: pad 2's left, right, 1 and 2. Bits 4 to 7 have nothing on them in what was
    /// read, and read 1 (guess: the pull-ups that the SC-3000's PPI port B has, section 5).
    #[must_use]
    pub fn odd(&self) -> u8 {
        !((self.held[1] >> 2 & 0x0F) as u8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_held_reads_all_ones() {
        let pads = Pads::default();
        assert_eq!((pads.even(), pads.odd()), (0xFF, 0xFF));
    }

    #[test]
    fn each_button_is_its_own_bit_low() {
        let mut pads = Pads::default();
        pads.set([button::UP | button::TWO, button::DOWN | button::TWO]);
        assert_eq!(pads.even(), !(0x01 | 0x20 | 0x80));
        assert_eq!(pads.odd(), !0x08);
    }
}
