//! The SG-1000 and SC-3000 as a library.
//!
//! Every mode of the one binary (standalone, `--core`, the C API and libretro)
//! uses it through emuforge's own interface, and so do the lab and the tests.
//! The core has no window, sound device, gamepad, clock or file dialog: a mode
//! gives it input and shows what it makes. The same settings, game and input
//! give the same output on every machine.
//!
//! It is our own implementation from public documentation and tests (`ATTRIBUTION.md`). The chips
//! are crates that know no console: `forge-z80`, `forge-tms9918` and `forge-sn76489`.
#![forbid(unsafe_code)]

pub mod bus;
pub mod cartridge;
pub mod input;
pub mod keyboard;
pub mod lab;
pub mod ppi;

use forge_sn76489::{DIVIDER, Kind, Psg};
use forge_state::{StateIo, Stateful};
use forge_tms9918::{LINE, Picture, Vdp};
use forge_z80::Cpu;

pub use cartridge::{Board, Cartridge, Error};
pub use forge_tms9918::{Video, palette};

use crate::bus::{Bus, VDP_CLOCKS};

/// Which machine it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Machine {
    /// The SG-1000 (and SG-1000 II): 1 KB of RAM.
    #[default]
    Sg1000,
    /// The SC-3000: 2 KB of RAM, and its keyboard and joysticks on an 8255 PPI
    /// ([`keyboard`], [`ppi`]).
    Sc3000,
}

/// What has to be the same for two runs to be the same.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    /// Which machine.
    pub machine: Machine,
    /// NTSC (TMS9918A) or PAL (TMS9929A).
    pub video: Video,
    /// What every byte of RAM holds when the console is turned on. No document says (guess: 0).
    pub ram_fill: u8,
}

/// The crystal that drives everything, in Hz (MacDonald, "Sega SC-3000H hardware notes", 2004,
/// section 2). The PAL machine he describes has the same one.
pub const CRYSTAL: f64 = 10_738_635.0;

/// A console that is on, with a game.
///
/// The same game, settings and buttons always give the same pictures and sound.
#[derive(Clone, Debug)]
pub struct Console {
    cpu: Cpu,
    bus: Bus,
    settings: Settings,
    /// Whether `/NMI` was held in the last frame: the pause button or the RESET key makes an edge
    /// on it.
    pause_held: bool,
    /// The SC-3000's keys held now, a bit for each of [`keyboard::KEYS`]: input, and not state.
    keys: u64,
}

impl Console {
    /// Samples of sound a second, for each side.
    pub const SOUND_RATE: f64 = CRYSTAL / VDP_CLOCKS as f64 / DIVIDER as f64;

    /// Turns the console on with a game's file.
    ///
    /// # Errors
    /// The file is no cartridge of this console.
    pub fn load(file: &[u8], settings: &Settings) -> Result<Self, Error> {
        Ok(Self::with_cartridge(Cartridge::load(file)?, settings))
    }

    /// Turns the console on with a cartridge that is loaded already, such as one on a board that
    /// the table does not give it ([`Cartridge::load_as`]).
    #[must_use]
    pub fn with_cartridge(cartridge: Cartridge, settings: &Settings) -> Self {
        let vdp = Vdp::new(settings.video);
        let bus = Bus::new(cartridge, settings.machine, vdp, Psg::new(Kind::Ti), settings.ram_fill);
        Self { cpu: Cpu::new(), bus, settings: *settings, pause_held: false, keys: 0 }
    }

    /// The cartridge.
    #[must_use]
    pub fn cartridge(&self) -> &Cartridge {
        &self.bus.cartridge
    }

    /// The settings it was turned on with.
    #[must_use]
    pub fn settings(&self) -> Settings {
        self.settings
    }

    /// The SC-3000's keys that are held from the next frame on, a bit for each of
    /// [`keyboard::KEYS`]. The SG-1000 has no keyboard, and they change nothing there.
    pub fn set_keys(&mut self, held: u64) {
        self.keys = held;
    }

    /// Runs until the next picture is finished, at the start of V-blank. The buttons of both pads
    /// are as in [`input::button`]. The sound is what is made from now until then.
    pub fn run_frame(&mut self, held: [u16; 2]) {
        self.bus.psg.clear();
        self.bus.pads.set(held);
        let sc3000 = self.settings.machine == Machine::Sc3000;
        let keys = if sc3000 { self.keys } else { 0 };
        self.bus.matrix = keyboard::Matrix::new(keys, held);
        // The pause button is on `/NMI`: SMS Power!'s "Pause Button" page says so for the Master
        // System, and SG-1000 games have their pause code at $0066 (what games do). The SC-3000
        // has no pause button, and its RESET key is on `/NMI` (MacDonald, section 5): the pause
        // button stands for it there too. That a press makes the edge, and a release none, is a
        // guess: MacDonald (section 7) does not know which level the key's line has.
        let pause = self.bus.pads.pause() || keys & keyboard::RESET != 0;
        if pause && !self.pause_held {
            self.cpu.nmi();
        }
        self.pause_held = pause;
        let until = self.bus.vdp.frame_end().div_ceil(VDP_CLOCKS);
        self.cpu.run(&mut self.bus, until);
        let now = self.cpu.cycles();
        self.bus.vdp.run_to(now * VDP_CLOCKS);
        self.bus.psg.run_to(now);
    }

    /// The last picture, as colour numbers for [`palette`].
    #[must_use]
    pub fn picture(&self) -> Picture<'_> {
        self.bus.vdp.picture()
    }

    /// The console's 2 KB of RAM, for tools that compare runs.
    #[must_use]
    pub fn ram(&self) -> &[u8] {
        &self.bus.ram
    }

    /// Mutable slice to the console's work RAM (1 KB on SG-1000, 2 KB on SC-3000).
    #[must_use]
    pub fn ram_mut(&mut self) -> &mut [u8] {
        let len = match self.settings.machine {
            Machine::Sg1000 => 0x400,
            Machine::Sc3000 => 0x800,
        };
        &mut self.bus.ram[..len]
    }

    /// The VDP's 16 KB of video RAM (for tools and optional overlays).
    #[must_use]
    pub fn vdp_vram(&self) -> &[u8; 0x4000] {
        self.bus.vdp.vram()
    }

    /// The VDP's 8 registers (for tools and optional overlays).
    #[must_use]
    pub fn vdp_registers(&self) -> [u8; 8] {
        self.bus.vdp.registers()
    }

    /// The sound of the last frame: left and right in turn.
    #[must_use]
    pub fn sound(&self) -> &[i16] {
        self.bus.psg.samples()
    }

    /// Frames a second: the crystal over a frame's input clocks.
    #[must_use]
    pub fn frame_rate(&self) -> f64 {
        CRYSTAL / (LINE * self.bus.vdp.lines()) as f64
    }

    /// The Z80's `/RESET`. The SG-1000 has no reset button (guess: as none is documented), and
    /// the SC-3000's RESET key is on `/NMI` ([`keyboard::RESET`]): this is for a front end.
    pub fn reset(&mut self) {
        self.cpu.reset();
    }

    /// The whole state.
    pub fn save_state(&mut self) -> Vec<u8> {
        let mut io = StateIo::save();
        self.state(&mut io);
        io.into_bytes()
    }

    /// Goes on from a state of the same game. One that cannot be used changes nothing.
    ///
    /// # Errors
    /// Why it cannot be used.
    pub fn load_state(&mut self, state: &[u8]) -> Result<(), String> {
        if forge_state::check(state)? != [*b"SGCO"] {
            return Err("this is not a state of this console".into());
        }
        let mut loaded = self.clone();
        let mut io = StateIo::load(state.to_vec());
        loaded.state(&mut io);
        if let Some(why) = io.failed() {
            return Err(why.to_owned());
        }
        *self = loaded;
        Ok(())
    }
}

impl Stateful for Console {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SGCO", 1, |io, _| {
            self.cpu.state(io);
            self.bus.state(io);
            self.pause_held.state(io);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A ROM that loops at $0000, and counts each `/NMI` in the first byte of RAM.
    fn counting() -> Vec<u8> {
        let mut rom = vec![0; 0x2000];
        rom[..2].copy_from_slice(&[0x18, 0xFE]); // JR $0000
        rom[0x66..0x6B].copy_from_slice(&[0x21, 0x00, 0xC0, 0x34, 0xED]); // LD HL,$C000; INC (HL)
        rom[0x6B] = 0x45; // RETN
        rom
    }

    fn console(machine: Machine) -> Console {
        let settings = Settings { machine, ..Settings::default() };
        Console::load(&counting(), &settings).expect("the ROM loads")
    }

    #[test]
    fn the_reset_key_makes_an_nmi_when_it_is_pressed() {
        let mut sc = console(Machine::Sc3000);
        let reset = keyboard::RESET;
        for (keys, count) in [(0, 0), (reset, 1), (reset, 1), (0, 1), (reset, 2)] {
            sc.set_keys(keys);
            sc.run_frame([0; 2]);
            assert_eq!(sc.bus.ram[0], count);
        }
    }

    #[test]
    fn the_sg1000_has_no_reset_key() {
        let mut sg = console(Machine::Sg1000);
        sg.set_keys(keyboard::RESET);
        sg.run_frame([0; 2]);
        assert_eq!(sg.bus.ram[0], 0);
        sg.run_frame([input::button::PAUSE, 0]);
        assert_eq!(sg.bus.ram[0], 1, "its pause button is on /NMI");
    }

    #[test]
    fn keys_reach_the_matrix_on_the_sc3000_only() {
        let held = keyboard::bit("A").expect("a key");
        let mut sc = console(Machine::Sc3000);
        sc.set_keys(held);
        sc.run_frame([0; 2]);
        assert_eq!(sc.bus.matrix.columns(0), 1 << 2);
        let mut sg = console(Machine::Sg1000);
        sg.set_keys(held);
        sg.run_frame([0; 2]);
        assert_eq!(sg.bus.matrix.columns(0), 0);
    }

    /// When this fails, what is in a state changed: give the section that changed (`SGCO`, or the
    /// bus's `SGBS`) a new version, and still read the one before. The chips' layouts are forge's,
    /// and are part of it.
    #[test]
    fn the_layout_of_a_state_is_sgco_1_with_sgbs_2() {
        for machine in [Machine::Sg1000, Machine::Sc3000] {
            let settings = Settings { machine, ..Settings::default() };
            let mut sg = Console::load(&counting(), &settings).expect("a cartridge");
            let mut io = StateIo::probe();
            sg.state(&mut io);
            assert_eq!(io.shape_hash(), 7049860747623440459, "{machine:?}: {}", io.shape());
        }
    }
}
