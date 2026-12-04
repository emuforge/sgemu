//! What the Z80 sees: memory, the ports, and the `/INT` line.
//!
//! Every access comes with the Z80 cycle it is in, and the chip that it reaches is caught up to
//! that cycle first (`docs/architecture.md`, "Time"). The VDP counts three of its input clocks for
//! each Z80 cycle, and the sound chip one: the Z80 runs on the VDP's CPUCLK output, a third of its
//! 10.738635 MHz crystal, and the sound chip on the same clock (MacDonald, "Sega SC-3000H hardware
//! notes", 2004, section 2).

use forge_sn76489::Psg;
use forge_state::{StateIo, Stateful};
use forge_tms9918::Vdp;

use crate::Machine;
use crate::cartridge::Cartridge;
use crate::input::Pads;
use crate::keyboard::Matrix;
use crate::ppi::{Pins, Ppi, Register};

/// VDP input clocks in a Z80 cycle.
pub const VDP_CLOCKS: u64 = 3;

/// What nothing answers with. The SC-3000 gives the byte that was on the bus in the Z80's last
/// refresh cycle (MacDonald, section 4). Which byte that is depends on what drives the bus then,
/// so this is a guess for now: the pull-up's $FF.
const OPEN_BUS: u8 = 0xFF;

/// Which of the SC-3000's devices answer at a port: the PPI where A5 is low, the VDP where A6 is,
/// and the sound chip where A7 is (MacDonald, section 4, his table of the eight ranges of 32).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Answers {
    /// The PPI.
    pub ppi: bool,
    /// The VDP.
    pub vdp: bool,
    /// The sound chip.
    pub psg: bool,
}

impl Answers {
    /// Who answers at `port` on the SC-3000.
    #[must_use]
    pub const fn sc3000(port: u8) -> Self {
        Self { ppi: port & 0x20 == 0, vdp: port & 0x40 == 0, psg: port & 0x80 == 0 }
    }
}

/// The console without its CPU.
#[derive(Clone, Debug)]
pub struct Bus {
    pub(crate) cartridge: Cartridge,
    /// The console's own RAM: 1 KB on the SG-1000 (SMS Power!'s "Memory Map" page), 2 KB on the
    /// SC-3000 (MacDonald, section 2), seen again through $C000 to $FFFF.
    pub(crate) ram: [u8; 0x800],
    ram_mask: usize,
    pub(crate) vdp: Vdp,
    pub(crate) psg: Psg,
    pub(crate) pads: Pads,
    machine: Machine,
    /// The SC-3000's PPI, for its keyboard and joysticks. The SG-1000 has none.
    pub(crate) ppi: Ppi,
    /// The SC-3000's keys and joysticks as they are held now: input, and not state.
    pub(crate) matrix: Matrix,
}

impl Bus {
    /// The console's parts at power on.
    pub fn new(cartridge: Cartridge, machine: Machine, vdp: Vdp, psg: Psg, ram_fill: u8) -> Self {
        let ram_mask = match machine {
            Machine::Sg1000 => 0x3FF,
            Machine::Sc3000 => 0x7FF,
        };
        Self {
            cartridge,
            ram: [ram_fill; 0x800],
            ram_mask,
            vdp,
            psg,
            pads: Pads::default(),
            machine,
            ppi: Ppi::default(),
            matrix: Matrix::default(),
        }
    }

    /// What the SC-3000's PPI reads on its pins.
    ///
    /// Port C's bits 0 to 2 choose the row through a 74LS145 (MacDonald, section 5). While they
    /// are inputs, nothing drives them, and a TTL input that is left open reads high (guess), so
    /// row 7, the joysticks, is chosen then: games that never write to the PPI read their
    /// joysticks this way. The bits of port C that are inputs read 1 (guess).
    ///
    /// The row's columns 0 to 7 are port A, and 8 to 11 port B's bits 0 to 3, all low while held.
    /// Port B's bits 7, 6 and 5 read 0, 1 and 1 with nothing on the cassette and printer ports
    /// (section 5). Bit 4 is `/CONT` from pin B11 of the cartridge, pulled up as bits 0 to 6 are
    /// (section 5); that no cartridge here pulls it low is a guess.
    fn pins(&self) -> Pins {
        let c = 0xFF;
        let row = self.ppi.read(Register::C, Pins { a: 0xFF, b: 0xFF, c }) & 7;
        let columns = self.matrix.columns(usize::from(row));
        let a = !(columns as u8);
        let b = 0b0111_0000 | !(columns >> 8) as u8 & 0x0F;
        Pins { a, b, c }
    }

    /// The SC-3000's reads. The PPI answers where A5 is low, the VDP where A6 is, and the sound
    /// chip, which has nothing to read, where A7 is (MacDonald, section 4, his table of the eight
    /// ranges). Where the PPI and the VDP both answer, he saw the PPI's byte with "a few bits
    /// corrupted", as the VDP drives the bus too: here the two bytes are ANDed (guess: a low
    /// level wins a fight on the bus), and the VDP takes the read as its own. Where nothing
    /// answers, he saw the byte of the Z80's last refresh cycle, which the bus is not told here:
    /// [`OPEN_BUS`] stands for it.
    fn input_sc3000(&mut self, port: u8, at: u64) -> u8 {
        let answers = Answers::sc3000(port);
        let vdp = answers.vdp.then(|| {
            if port & 1 == 0 {
                self.vdp.read_data(at * VDP_CLOCKS)
            } else {
                self.vdp.read_status(at * VDP_CLOCKS)
            }
        });
        let ppi = answers.ppi.then(|| self.ppi.read(Register::of(port), self.pins()));
        match (ppi, vdp) {
            (Some(ppi), Some(vdp)) => ppi & vdp,
            (Some(only), None) | (None, Some(only)) => only,
            (None, None) => OPEN_BUS,
        }
    }

    /// The SC-3000's writes go to every device that answers there, as for reads (MacDonald,
    /// section 4: "data written goes to all devices that are enabled").
    fn output_sc3000(&mut self, port: u8, value: u8, at: u64) -> u32 {
        let answers = Answers::sc3000(port);
        if answers.ppi {
            self.ppi.write(Register::of(port), value);
        }
        if answers.vdp {
            if port & 1 == 0 {
                self.vdp.write_data(value, at * VDP_CLOCKS);
            } else {
                self.vdp.write_control(value, at * VDP_CLOCKS);
            }
        }
        if answers.psg { self.psg_write(value, at) } else { 0 }
    }

    /// `/WAIT` is the sound chip's READY (MacDonald, section 7, where he says that he thinks so).
    /// READY is low for 32 clocks from the write (`Psg::write`). The Z80 drives `/IORQ` low early
    /// in T2 and samples `/WAIT` in its automatic wait state, then once in each wait state that it
    /// adds (Zilog's manual, input/output cycles). So the samples fall 1.5, 2.5, ... clocks after
    /// the write, and those from 2.5 to 31.5 add a wait state each: two fewer than READY's clocks.
    /// That READY starts with `/IORQ` is a guess.
    fn psg_write(&mut self, value: u8, at: u64) -> u32 {
        self.psg.write(value, at).saturating_sub(2)
    }

    fn memory(&self, address: u16) -> u8 {
        if let Some(value) = self.cartridge.read(address) {
            return value;
        }
        if address >= 0xC000 && self.cartridge.console_ram() {
            return self.ram[usize::from(address) & self.ram_mask];
        }
        // An address with nothing on it: MacDonald (section 3) saw its high byte.
        (address >> 8) as u8
    }
}

impl forge_z80::Bus for Bus {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.memory(address)
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if address >= 0xC000 && self.cartridge.console_ram() {
            self.ram[usize::from(address) & self.ram_mask] = value;
        } else {
            self.cartridge.write(address, value);
        }
    }

    /// The SG-1000's ports are told apart by A7 and A6, and the VDP's two by A0 (SMS Power!'s "I/O
    /// port map (SG-1000)": $40 to $7F the sound chip, $80 to $BF the VDP, $C0 to $FF the pads).
    /// The SC-3000's are in [`Bus::input_sc3000`].
    fn input(&mut self, port: u16, at: u64) -> u8 {
        let port = port as u8;
        if self.machine == Machine::Sc3000 {
            return self.input_sc3000(port, at);
        }
        match port >> 6 {
            2 if port & 1 == 0 => self.vdp.read_data(at * VDP_CLOCKS),
            2 => self.vdp.read_status(at * VDP_CLOCKS),
            3 if port & 1 == 0 => self.pads.even(),
            3 => self.pads.odd(),
            // The sound chip has nothing to read (MacDonald, section 4).
            _ => OPEN_BUS,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        let port = port as u8;
        if self.machine == Machine::Sc3000 {
            return self.output_sc3000(port, value, at);
        }
        match port >> 6 {
            1 => self.psg_write(value, at),
            2 if port & 1 == 0 => {
                self.vdp.write_data(value, at * VDP_CLOCKS);
                0
            }
            2 => {
                self.vdp.write_control(value, at * VDP_CLOCKS);
                0
            }
            _ => 0,
        }
    }

    /// The VDP's `/INT` is the Z80's: games turn on interrupt mode 1 and answer the VDP's frame
    /// interrupt at $0038 (what games do). What the bus holds in the acknowledge cycle is
    /// "random" (MacDonald, section 7), so mode 0 and 2 are left at the default $FF (guess).
    fn int(&mut self, at: u64) -> bool {
        self.vdp.int(at * VDP_CLOCKS)
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        let next = self.vdp.next_int(at * VDP_CLOCKS);
        if next == u64::MAX { next } else { next.div_ceil(VDP_CLOCKS) }
    }
}

impl Stateful for Bus {
    fn state(&mut self, io: &mut StateIo) {
        // Version 2 adds the PPI. A state of version 1 has the PPI as it is after reset.
        io.section(*b"SGBS", 2, |io, version| {
            self.ram.state(io);
            self.cartridge.ram.state(io);
            self.vdp.state(io);
            self.psg.state(io);
            if version >= 2 {
                self.ppi.state(io);
            } else {
                self.ppi = Ppi::default();
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use forge_sn76489::Kind;
    use forge_tms9918::Video;
    use forge_z80::Bus as _;

    use super::*;
    use crate::input::button;
    use crate::keyboard::{self, Matrix};

    fn bus(machine: Machine) -> Bus {
        let cartridge = Cartridge::load(&[0; 0x2000]).expect("a ROM");
        Bus::new(cartridge, machine, Vdp::new(Video::Ntsc), Psg::new(Kind::Ti), 0)
    }

    fn keys(names: &[&str]) -> u64 {
        names.iter().map(|name| keyboard::bit(name).expect("a key")).sum()
    }

    #[test]
    fn the_sc3000_s_ports_answer_as_in_macdonald_s_table() {
        // Section 4: for each range of 32 ports, the PPI, the VDP and the sound chip.
        let table = [
            (0x00, true, true, true),
            (0x20, false, true, true),
            (0x40, true, false, true),
            (0x60, false, false, true),
            (0x80, true, true, false),
            (0xA0, false, true, false),
            (0xC0, true, false, false),
            (0xE0, false, false, false),
        ];
        for (start, ppi, vdp, psg) in table {
            for port in start..=start + 0x1F {
                assert_eq!(Answers::sc3000(port), Answers { ppi, vdp, psg }, "port {port:02X}");
            }
        }
    }

    #[test]
    fn a_game_that_never_sets_up_the_ppi_reads_the_joysticks() {
        let mut bus = bus(Machine::Sc3000);
        bus.matrix = Matrix::new(0, [button::UP | button::TWO, button::RIGHT]);
        assert_eq!(bus.input(0xDC, 0), !(0x01 | 0x20));
        assert_eq!(bus.input(0xDD, 0), 0x70 | !0x02 & 0x0F);
    }

    #[test]
    fn port_c_chooses_the_row_that_ports_a_and_b_read() {
        let mut bus = bus(Machine::Sc3000);
        bus.matrix = Matrix::new(keys(&["K", "8", "SHIFT"]), [button::DOWN, 0]);
        bus.output(0xDF, 0x92, 0);
        bus.output(0xDE, 0x00, 0);
        assert_eq!((bus.input(0xDC, 0), bus.input(0xDD, 0)), (!0x40, 0x7E));
        bus.output(0xDE, 0x06, 0);
        assert_eq!((bus.input(0xDC, 0), bus.input(0xDD, 0)), (0xFF, 0x77));
        bus.output(0xDE, 0x07, 0);
        assert_eq!((bus.input(0xDC, 0), bus.input(0xDD, 0)), (!0x02, 0x7F));
        assert_eq!(bus.input(0xDE, 0), 0x07, "port C reads what was written");
        assert_eq!(bus.input(0xDF, 0), 0xFF, "the control register reads $FF");
    }

    #[test]
    fn nothing_held_reads_all_ones_but_port_b_s_bit_7() {
        let mut bus = bus(Machine::Sc3000);
        bus.output(0xDF, 0x92, 0);
        for row in 0..8 {
            bus.output(0xDE, row, 0);
            assert_eq!((bus.input(0xDC, 0), bus.input(0xDD, 0)), (0xFF, 0x7F), "row {row}");
        }
    }

    #[test]
    fn the_ppi_is_seen_in_every_range_where_a5_is_low() {
        let mut bus = bus(Machine::Sc3000);
        bus.matrix = Matrix::new(0, [button::LEFT, 0]);
        for port in [0x40, 0x44, 0x5C, 0xC0, 0xC4, 0xDC] {
            assert_eq!(bus.input(port, 0), !0x04, "port {port:02X}");
        }
        // A write to the sound chip's range $40 to $5F reaches the PPI too.
        bus.output(0x5F, 0x92, 0);
        bus.output(0x5E, 0x00, 0);
        assert_eq!(bus.input(0xDC, 0), 0xFF, "row 0 now");
        // $60 to $7F is the sound chip's alone.
        bus.output(0x7E, 0x07, 0);
        assert_eq!(bus.input(0xDE, 0), 0x00);
    }

    #[test]
    fn where_the_ppi_and_the_vdp_both_answer_their_bytes_are_anded() {
        let mut bus = bus(Machine::Sc3000);
        bus.matrix = Matrix::new(0, [button::UP | button::DOWN | button::ONE, 0]);
        for (both, vdp) in [(0x01, 0x21), (0x80, 0xA0), (0x9D, 0xBD), (0x1C, 0x3C)] {
            let mut alone = bus.clone();
            let ppi = alone.input(0xC0 | both & 0x1F, 0);
            let expected = ppi & alone.input(vdp, 0);
            assert_eq!(bus.input(both, 0), expected, "port {both:02X}");
        }
    }

    #[test]
    fn where_nothing_answers_the_sc3000_reads_the_open_bus() {
        let mut bus = bus(Machine::Sc3000);
        bus.matrix = Matrix::new(0, [button::ALL, button::ALL]);
        for port in [0x60, 0x7F, 0xE0, 0xFF] {
            assert_eq!(bus.input(port, 0), OPEN_BUS, "port {port:02X}");
        }
    }

    #[test]
    fn the_sg1000_has_no_ppi_and_no_keyboard() {
        let mut bus = bus(Machine::Sg1000);
        bus.matrix = Matrix::new(keys(&["1", "Q"]), [0; 2]);
        bus.pads.set([button::UP, 0]);
        bus.output(0xDF, 0x92, 0);
        bus.output(0xDE, 0x00, 0);
        assert_eq!((bus.input(0xDC, 0), bus.input(0xDD, 0)), (!0x01, 0xFF));
        assert_eq!(bus.ppi, Ppi::default());
    }

    #[test]
    fn the_ppi_is_in_the_state() {
        let mut bus = bus(Machine::Sc3000);
        bus.output(0xDF, 0x92, 0);
        bus.output(0xDE, 0x05, 0);
        let mut io = StateIo::save();
        bus.state(&mut io);
        let mut loaded = self::bus(Machine::Sc3000);
        let mut io = StateIo::load(io.into_bytes());
        loaded.state(&mut io);
        assert!(io.failed().is_none());
        assert_eq!(loaded.ppi, bus.ppi);
    }
}
