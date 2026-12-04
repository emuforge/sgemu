//! sgemu's standalone mode. The app is forge's: this says what the SG-1000 is, and joins its core
//! to it.
//!
//! It is a library so that Android, and a front end with several cores in it, can load it: the
//! desktop's `main` (`main.rs`) and Android's `android_main` both start forge-app with
//! [`EMULATOR`], and a front end takes the core as [`CORE`].
#![deny(unsafe_code)]

use forge_app::screen::Screen;
use forge_app::standalone::{Button, Console, Core, Emulator, Opens, PLAYERS, Setting, Values};
use sgemu_core::input::button as pad;
use sgemu_core::{Console as Sg, Machine, Settings, Video, palette};

const fn button(name: &'static str, pad: &'static str) -> Button {
    Button { name, pad }
}

/// By position, as on the console's own controller: button 1 on the left, 2 on the right. The
/// console's pause button is the gamepad's start.
static BUTTONS: [Button; 7] = [
    button("1", "south"),
    button("2", "east"),
    button("pause", "start"),
    button("up", "up"),
    button("down", "down"),
    button("left", "left"),
    button("right", "right"),
];

/// What each of them is for the core, in the same order.
const BITS: [u16; 7] = [pad::ONE, pad::TWO, pad::PAUSE, pad::UP, pad::DOWN, pad::LEFT, pad::RIGHT];

static SETTINGS: [Setting; 2] = [
    Setting {
        name: "machine",
        label: "Machine",
        values: Values::Choice(&["SG-1000", "SC-3000"]),
        default: 0,
        // It is which console it is.
        at_reset: true,
        on_controls: false,
        excludes: "",
    },
    Setting {
        name: "region",
        label: "Region",
        values: Values::Choice(&["NTSC", "PAL"]),
        default: 0,
        at_reset: true,
        on_controls: false,
        excludes: "",
    },
];

/// What forge-app runs.
pub static EMULATOR: Emulator = Emulator {
    name: "sgemu",
    version: env!("CARGO_PKG_VERSION"),
    commit: option_env!("EMUFORGE_BUILD_COMMIT"),
    files: &["sg", "sc"],
    buttons: &BUTTONS,
    settings: &SETTINGS,
    help: "\
Keys: arrows or W A S D, Z (1), X (2), Enter (pause)
Gamepad: D-pad or left stick, bottom button (1), right (2), start (pause)",
    load: |game, settings| Ok(Box::new(Game::load(game, settings)?)),
};

fn held_buttons(held: u16) -> u16 {
    BITS.iter()
        .enumerate()
        .fold(0, |all, (at, bit)| if held & 1 << at != 0 { all | bit } else { all })
}

struct Game {
    console: Sg,
    /// The game's file, which its id is made from.
    data: Vec<u8>,
    /// RGBA for each colour number.
    colours: [[u8; 4]; 16],
}

impl Game {
    fn load(game: &[u8], settings: &[i32]) -> Result<Self, String> {
        let machine = if settings[0] == 1 { Machine::Sc3000 } else { Machine::Sg1000 };
        let video = if settings[1] == 1 { Video::Pal } else { Video::Ntsc };
        let settings = Settings { machine, video, ..Settings::default() };
        let console = Sg::load(game, &settings).map_err(|e| e.to_string())?;
        let colours = palette().map(|[r, g, b]| [r, g, b, 0xFF]);
        Ok(Self { console, data: game.to_vec(), colours })
    }
}

impl Console for Game {
    fn data(&self) -> Vec<u8> {
        self.data.clone()
    }

    fn about(&self) -> (&'static str, String) {
        let region = match self.console.settings().video {
            Video::Ntsc => "NTSC",
            Video::Pal => "PAL",
        };
        ("Region", region.into())
    }

    fn run_frame(&mut self, held: [u16; PLAYERS]) {
        self.console.run_frame([held_buttons(held[0]), held_buttons(held[1])]);
    }

    fn present(&mut self, screen: &mut Screen<'_>) -> Result<(), String> {
        let picture = self.console.picture();
        // Each dot is written once, where the screen wants it.
        let into = screen.pixels(picture.width as u32, picture.height as u32);
        for (&colour, out) in picture.pixels.iter().zip(into.as_chunks_mut().0) {
            *out = self.colours[usize::from(colour & 0x0F)];
        }
        Ok(())
    }

    fn square(&self) -> f64 {
        let picture = self.console.picture();
        picture.width as f64 / picture.height as f64
    }

    fn sound(&self) -> &[i16] {
        self.console.sound()
    }

    fn sound_rate(&self) -> f64 {
        Sg::SOUND_RATE
    }

    fn frame_rate(&self) -> f64 {
        self.console.frame_rate()
    }

    fn set(&mut self, _setting: usize, _value: i32) {}

    fn save_state(&mut self) -> Vec<u8> {
        self.console.save_state()
    }

    fn load_state(&mut self, state: &[u8]) -> Result<(), String> {
        self.console.load_state(state)
    }

    fn battery(&self) -> Option<&[u8]> {
        None
    }
}

/// The core as a front end takes it: a game is a file that is read whole.
pub static CORE: Core = Core { emulator: &EMULATOR, opens: Opens::Files };

/// What the desktop knows the app by: its id, its icon and its desktop entry (forge-app's
/// `desktop`). A front end can show the icon too.
pub const DESKTOP: forge_app::desktop::App = forge_app::desktop::App {
    id: "sgemu",
    icon: Some(include_bytes!("../../../packaging/linux/sgemu.png")),
    entry: Some(include_str!("../../../packaging/linux/sgemu.desktop")),
};

/// Does all that the desktop app does.
#[cfg(not(target_os = "android"))]
pub fn main() -> std::process::ExitCode {
    forge_app::desktop::set(DESKTOP);
    forge_app::standalone::main(&EMULATOR)
}

/// Where Android starts the app (forge-app's NativeActivity). A front end with several cores in
/// one library has its own, and turns this one off (the `activity` feature).
#[cfg(all(target_os = "android", feature = "activity"))]
#[allow(unsafe_code, reason = "the activity finds the app by this name")]
#[unsafe(no_mangle)]
fn android_main(app: forge_app::standalone::AndroidApp) {
    forge_app::standalone::android_main(&EMULATOR, app);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_button_is_its_own_on_the_controller() {
        let all = (0..BUTTONS.len()).fold(0, |all, at| {
            let bit = held_buttons(1 << at);
            assert!(bit.is_power_of_two() && all & bit == 0, "{}", BUTTONS[at].name);
            all | bit
        });
        assert_eq!((all, held_buttons(0xFFFF)), (pad::ALL, pad::ALL));
    }
}
