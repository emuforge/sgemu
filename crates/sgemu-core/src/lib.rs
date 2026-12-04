//! The SG-1000 and SC-3000 as a library.
//!
//! Every mode of the one binary (standalone, `--core`, the C API and libretro)
//! uses it through emuforge's own interface, and so do the lab and the tests.
//! The core has no window, sound device, gamepad, clock or file dialog: a mode
//! gives it input and shows what it makes. The same settings, game and input
//! give the same output on every machine.
//!
//! It is our own implementation from public documentation and tests (`ATTRIBUTION.md`). The chips
//! are crates that know no console: `chip-z80`, `chip-tms9918` and `chip-sn76489`.
#![forbid(unsafe_code)]

pub mod bus;
pub mod cartridge;
pub mod input;

use chip_sn76489::{DIVIDER, Kind, Psg};
use chip_tms9918::{LINE, Picture, Vdp};
use chip_z80::Cpu;
use forge_state::{StateIo, Stateful};

pub use cartridge::{Board, Cartridge, Error};
pub use chip_tms9918::{Video, palette};

use crate::bus::{Bus, VDP_CLOCKS};

/// Which machine it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Machine {
    /// The SG-1000 (and SG-1000 II): 1 KB of RAM.
    #[default]
    Sg1000,
    /// The SC-3000: 2 KB of RAM. Its keyboard is not there yet.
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
    /// Whether pause was held in the last frame: the button makes an edge on `/NMI`.
    pause_held: bool,
}

impl Console {
    /// Samples of sound a second, for each side.
    pub const SOUND_RATE: f64 = CRYSTAL / VDP_CLOCKS as f64 / DIVIDER as f64;

    /// Turns the console on with a game's file.
    ///
    /// # Errors
    /// The file is no cartridge of this console.
    pub fn load(file: &[u8], settings: &Settings) -> Result<Self, Error> {
        let cartridge = Cartridge::load(file)?;
        let vdp = Vdp::new(settings.video);
        let bus = Bus::new(cartridge, settings.machine, vdp, Psg::new(Kind::Ti), settings.ram_fill);
        Ok(Self { cpu: Cpu::new(), bus, settings: *settings, pause_held: false })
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

    /// Runs until the next picture is finished, at the start of V-blank. The buttons of both pads
    /// are as in [`input::button`]. The sound is what is made from now until then.
    pub fn run_frame(&mut self, held: [u16; 2]) {
        self.bus.psg.clear();
        self.bus.pads.set(held);
        // The pause button is on `/NMI`: SMS Power!'s "Pause Button" page says so for the Master
        // System, and SG-1000 games have their pause code at $0066 (what games do).
        let pause = self.bus.pads.pause();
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
    /// the SC-3000's reset key is on `/NMI` (MacDonald, section 5): this is for a front end.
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
