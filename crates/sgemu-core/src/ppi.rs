//! The SC-3000's 8255 PPI: three ports of 8 bits, A, B and C, and the control register that says
//! which of them are inputs.
//!
//! How the chip works is from Intel's 8255A data sheet: the control word's bit 7 chooses a mode
//! word (the directions, and the modes of groups A and B) or the setting or clearing of one bit of
//! port C. Reset makes every port an input. A mode word clears the output latches. In mode 0,
//! what is written to a port is latched, and an output port drives its latch onto its pins.
//!
//! What the SC-3000 has on the pins, and what it reads back, is from Charles MacDonald, "Sega
//! SC-3000H hardware notes" (2004), section 5: port C writes the latch, the control register reads
//! $FF, and port C reads the latch of its output bits. Modes 1 and 2, where port C becomes the
//! handshake lines of ports A and B, are not emulated: their directions are kept and the ports
//! work as in mode 0. MacDonald says that software writes $92 (mode 0) and nothing on the SC-3000
//! uses the handshake lines in what he describes.

use forge_state::{StateIo, Stateful};

/// The four registers, by address lines A1 and A0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Register {
    /// Port A.
    A,
    /// Port B.
    B,
    /// Port C.
    C,
    /// The control register.
    Control,
}

impl Register {
    /// The register that a port's two lowest address lines choose.
    #[must_use]
    pub fn of(port: u8) -> Self {
        [Self::A, Self::B, Self::C, Self::Control][usize::from(port & 3)]
    }
}

/// What the outside drives on each port's pins, as levels: for the bits that are inputs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pins {
    /// Port A's pins.
    pub a: u8,
    /// Port B's pins.
    pub b: u8,
    /// Port C's pins.
    pub c: u8,
}

/// The 8255: its control word and its three output latches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ppi {
    /// The last mode word.
    control: u8,
    /// The output latches of ports A, B and C.
    latch: [u8; 3],
}

impl Default for Ppi {
    /// Reset: every port an input (the data sheet), as the mode word $9B says, and the latches
    /// clear.
    fn default() -> Self {
        Self { control: 0x9B, latch: [0; 3] }
    }
}

impl Ppi {
    /// Which bits of port C are outputs: bit 3 of the mode word makes its upper four inputs, and
    /// bit 0 its lower four.
    #[must_use]
    pub fn c_outputs(&self) -> u8 {
        let upper = if self.control & 0x08 == 0 { 0xF0 } else { 0 };
        let lower = if self.control & 0x01 == 0 { 0x0F } else { 0 };
        upper | lower
    }

    fn a_is_input(&self) -> bool {
        self.control & 0x10 != 0
    }

    fn b_is_input(&self) -> bool {
        self.control & 0x02 != 0
    }

    /// Port C's latch, which drives its output bits.
    #[must_use]
    pub fn c_latch(&self) -> u8 {
        self.latch[2]
    }

    /// A read. An input reads its pins. An output reads its latch, as it drives its pins with it
    /// (guess for ports A and B: MacDonald says so of port C only).
    #[must_use]
    pub fn read(&self, register: Register, pins: Pins) -> u8 {
        match register {
            Register::A if self.a_is_input() => pins.a,
            Register::A => self.latch[0],
            Register::B if self.b_is_input() => pins.b,
            Register::B => self.latch[1],
            Register::C => {
                let out = self.c_outputs();
                self.latch[2] & out | pins.c & !out
            }
            // "The PPI control register cannot be read, and always returns $FF" (section 5).
            Register::Control => 0xFF,
        }
    }

    /// A write.
    pub fn write(&mut self, register: Register, value: u8) {
        match register {
            Register::A => self.latch[0] = value,
            Register::B => self.latch[1] = value,
            Register::C => self.latch[2] = value,
            Register::Control if value & 0x80 != 0 => {
                self.control = value;
                self.latch = [0; 3];
            }
            Register::Control => {
                let bit = 1 << (value >> 1 & 7);
                if value & 1 != 0 {
                    self.latch[2] |= bit;
                } else {
                    self.latch[2] &= !bit;
                }
            }
        }
    }
}

impl Stateful for Ppi {
    fn state(&mut self, io: &mut StateIo) {
        self.control.state(io);
        self.latch.state(io);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PINS: Pins = Pins { a: 0x12, b: 0x34, c: 0x56 };

    #[test]
    fn after_reset_every_port_reads_its_pins() {
        let ppi = Ppi::default();
        assert_eq!(ppi.read(Register::A, PINS), 0x12);
        assert_eq!(ppi.read(Register::B, PINS), 0x34);
        assert_eq!(ppi.read(Register::C, PINS), 0x56);
        assert_eq!(ppi.c_outputs(), 0);
    }

    #[test]
    fn the_control_register_reads_ff() {
        let mut ppi = Ppi::default();
        ppi.write(Register::Control, 0x92);
        assert_eq!(ppi.read(Register::Control, PINS), 0xFF);
    }

    #[test]
    fn with_92_a_and_b_are_inputs_and_c_reads_what_was_written() {
        let mut ppi = Ppi::default();
        ppi.write(Register::Control, 0x92);
        ppi.write(Register::A, 0xAA);
        ppi.write(Register::C, 0x07);
        assert_eq!(ppi.read(Register::A, PINS), 0x12);
        assert_eq!(ppi.read(Register::C, PINS), 0x07);
        assert_eq!(ppi.c_outputs(), 0xFF);
    }

    #[test]
    fn each_half_of_port_c_has_its_own_direction() {
        let mut ppi = Ppi::default();
        // Upper half input, lower half output.
        ppi.write(Register::Control, 0x98);
        ppi.write(Register::C, 0xA3);
        assert_eq!(ppi.read(Register::C, PINS), 0x53);
        assert_eq!(ppi.c_outputs(), 0x0F);
        ppi.write(Register::Control, 0x91);
        ppi.write(Register::C, 0xA3);
        assert_eq!(ppi.read(Register::C, PINS), 0xA6);
    }

    #[test]
    fn a_mode_word_clears_the_latches() {
        let mut ppi = Ppi::default();
        ppi.write(Register::Control, 0x80);
        ppi.write(Register::A, 0x77);
        ppi.write(Register::C, 0x07);
        ppi.write(Register::Control, 0x80);
        assert_eq!((ppi.read(Register::A, PINS), ppi.read(Register::C, PINS)), (0, 0));
    }

    #[test]
    fn bit_set_and_reset_change_one_bit_of_port_c() {
        let mut ppi = Ppi::default();
        ppi.write(Register::Control, 0x92);
        ppi.write(Register::Control, 0x05); // Set bit 2.
        ppi.write(Register::Control, 0x03); // Set bit 1.
        assert_eq!(ppi.c_latch(), 0x06);
        ppi.write(Register::Control, 0x04); // Clear bit 2.
        assert_eq!(ppi.c_latch(), 0x02);
        assert_eq!(ppi.c_outputs(), 0xFF, "the directions are unchanged");
    }

    #[test]
    fn an_output_port_reads_its_latch() {
        let mut ppi = Ppi::default();
        ppi.write(Register::Control, 0x80);
        ppi.write(Register::A, 0x5A);
        ppi.write(Register::B, 0xA5);
        assert_eq!((ppi.read(Register::A, PINS), ppi.read(Register::B, PINS)), (0x5A, 0xA5));
    }

    #[test]
    fn the_two_lowest_address_lines_choose_the_register() {
        assert_eq!(Register::of(0xDC), Register::A);
        assert_eq!(Register::of(0xDD), Register::B);
        assert_eq!(Register::of(0xDE), Register::C);
        assert_eq!(Register::of(0xDF), Register::Control);
    }

    /// When this fails, what is in the bus's state changed: give its section (`SGBS`) a new
    /// version, and still read the one before.
    #[test]
    fn the_layout_of_its_state_is_the_one_of_the_bus_s_version_2() {
        let mut io = StateIo::probe();
        Ppi::default().state(&mut io);
        assert_eq!(io.shape_hash(), 14603521686391822741, "{}", io.shape());
    }
}
