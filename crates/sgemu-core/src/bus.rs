//! What the Z80 sees: memory, the ports, and the `/INT` line.
//!
//! Every access comes with the Z80 cycle it is in, and the chip that it reaches is caught up to
//! that cycle first (`docs/architecture.md`, "Time"). The VDP counts three of its input clocks for
//! each Z80 cycle, and the sound chip one: the Z80 runs on the VDP's CPUCLK output, a third of its
//! 10.738635 MHz crystal, and the sound chip on the same clock (MacDonald, "Sega SC-3000H hardware
//! notes", 2004, section 2).

use chip_sn76489::Psg;
use chip_tms9918::Vdp;
use forge_state::{StateIo, Stateful};

use crate::Machine;
use crate::cartridge::Cartridge;
use crate::input::Pads;

/// VDP input clocks in a Z80 cycle.
pub const VDP_CLOCKS: u64 = 3;

/// What nothing answers with. The SC-3000 gives the byte that was on the bus in the Z80's last
/// refresh cycle (MacDonald, section 4). Which byte that is depends on what drives the bus then,
/// so this is a guess for now: the pull-up's $FF.
const OPEN_BUS: u8 = 0xFF;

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
}

impl Bus {
    /// The console's parts at power on.
    pub fn new(cartridge: Cartridge, machine: Machine, vdp: Vdp, psg: Psg, ram_fill: u8) -> Self {
        let ram_mask = match machine {
            Machine::Sg1000 => 0x3FF,
            Machine::Sc3000 => 0x7FF,
        };
        Self { cartridge, ram: [ram_fill; 0x800], ram_mask, vdp, psg, pads: Pads::default() }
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

impl chip_z80::Bus for Bus {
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

    /// The ports are told apart by A7 and A6, and the VDP's two by A0 (SMS Power!'s "I/O port map
    /// (SG-1000)": $40 to $7F the sound chip, $80 to $BF the VDP, $C0 to $FF the pads).
    fn input(&mut self, port: u16, at: u64) -> u8 {
        let port = port as u8;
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
        match port >> 6 {
            // `/WAIT` is the sound chip's READY (MacDonald, section 7, where he says that he
            // thinks so). READY is low for 32 clocks from the write (`Psg::write`). The Z80 drives
            // `/IORQ` low early in T2 and samples `/WAIT` in its automatic wait state, then once in
            // each wait state that it adds (Zilog's manual, input/output cycles). So the samples
            // fall 1.5, 2.5, ... clocks after the write, and those from 2.5 to 31.5 add a wait
            // state each: two fewer than READY's clocks. That READY starts with `/IORQ` is a guess.
            1 => self.psg.write(value, at).saturating_sub(2),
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
        io.section(*b"SGBS", 1, |io, _| {
            self.ram.state(io);
            self.cartridge.ram.state(io);
            self.vdp.state(io);
            self.psg.state(io);
        });
    }
}
