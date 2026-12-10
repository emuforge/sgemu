//! sgemu's standalone mode. The app is forge's: this says what the SG-1000 is, and joins its core
//! to it.
//!
//! It is a library so that Android, and a front end with several cores in it, can load it: the
//! desktop's `main` (`main.rs`) and Android's `android_main` both start forge-app with
//! [`EMULATOR`], and a front end takes the core as [`CORE`].
#![deny(unsafe_code)]

use std::path::Path;

use forge_app::files;
use forge_app::screen::Screen;
use forge_app::standalone::{
    Button, Console, Core, Emulator, Opens, PLAYERS, Setting, Start, Values,
};
use sgemu_core::input::button as pad;
use sgemu_core::keyboard;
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

/// The SC-3000's keyboard on the player's, by the names of forge-app's keys and of the SC-3000's
/// ([`keyboard::KEYS`]). Letters, digits and the signs that a US keyboard has are where it has
/// them, and the others are near where the SC-3000 has them: `:` is `'`, `^` is `=`, `@` is the
/// key before 1 and the yen sign is the backslash. Both Shift keys are SHIFT and both Ctrl keys
/// CTRL, the left Alt is GRAPH and the right one FUNC. The keys above the arrows are the special
/// keys: Home is HOME CLR, End BREAK, Page Up π and Page Down ENG DIER'S, and Backspace, Delete
/// and Insert are INS DEL. RESET is the app's reset key (F9) and the pause button.
#[rustfmt::skip]
const LAYOUT: [(&str, &str); 67] = [
    ("KeyA", "A"), ("KeyB", "B"), ("KeyC", "C"), ("KeyD", "D"), ("KeyE", "E"), ("KeyF", "F"),
    ("KeyG", "G"), ("KeyH", "H"), ("KeyI", "I"), ("KeyJ", "J"), ("KeyK", "K"), ("KeyL", "L"),
    ("KeyM", "M"), ("KeyN", "N"), ("KeyO", "O"), ("KeyP", "P"), ("KeyQ", "Q"), ("KeyR", "R"),
    ("KeyS", "S"), ("KeyT", "T"), ("KeyU", "U"), ("KeyV", "V"), ("KeyW", "W"), ("KeyX", "X"),
    ("KeyY", "Y"), ("KeyZ", "Z"),
    ("Digit0", "0"), ("Digit1", "1"), ("Digit2", "2"), ("Digit3", "3"), ("Digit4", "4"),
    ("Digit5", "5"), ("Digit6", "6"), ("Digit7", "7"), ("Digit8", "8"), ("Digit9", "9"),
    ("Minus", "-"), ("Equal", "^"), ("Backslash", "YEN"), ("Backquote", "@"),
    ("BracketLeft", "["), ("BracketRight", "]"), ("Semicolon", ";"), ("Quote", ":"),
    ("Comma", ","), ("Period", "."), ("Slash", "/"),
    ("Space", "SPACE"), ("Enter", "CR"), ("NumpadEnter", "CR"),
    ("ShiftLeft", "SHIFT"), ("ShiftRight", "SHIFT"), ("ControlLeft", "CTRL"),
    ("ControlRight", "CTRL"), ("AltLeft", "GRAPH"), ("AltRight", "FUNC"),
    ("Home", "HOME CLR"), ("End", "BREAK"), ("PageUp", "PI"), ("PageDown", "ENG DIER'S"),
    ("Backspace", "INS DEL"), ("Delete", "INS DEL"), ("Insert", "INS DEL"),
    ("ArrowUp", "UP"), ("ArrowDown", "DOWN"), ("ArrowLeft", "LEFT"), ("ArrowRight", "RIGHT"),
];

/// The host's side of [`LAYOUT`], as forge-app asks for it.
static HOST_KEYS: [&str; LAYOUT.len()] = {
    let mut names = [""; LAYOUT.len()];
    let mut at = 0;
    while at < names.len() {
        names[at] = LAYOUT[at].0;
        at += 1;
    }
    names
};

static SETTINGS: [Setting; 2] = [
    Setting {
        name: "machine",
        label: "Machine",
        values: Values::Choice(&["Auto", "SG-1000", "SC-3000"]),
        default: 0,
        // It is which console it is.
        at_reset: true,
        on_controls: false,
        excludes: "",
        per_game: false,
    },
    Setting {
        name: "region",
        label: "Region",
        values: Values::Choice(&["NTSC", "PAL"]),
        default: 0,
        at_reset: true,
        on_controls: false,
        excludes: "",
        per_game: false,
    },
];

/// What forge-app runs.
pub static EMULATOR: Emulator = Emulator {
    name: "sgemu",
    version: env!("CARGO_PKG_VERSION"),
    commit: option_env!("EMUFORGE_BUILD_COMMIT"),
    files: &["sc", "sg"],
    buttons: &BUTTONS,
    own_screen: false,
    settings: &SETTINGS,
    help: "\
Keys: arrows or W A S D, Z (1), X (2), Enter (pause)
Gamepad: D-pad or left stick, bottom button (1), right (2), start (pause)
SC-3000: your keyboard is its keyboard, and keys that are buttons of the controller
  press those too. : is ', ^ is =, @ is `, the yen sign is \\. Shift, Ctrl, left Alt
  (GRAPH), right Alt (FUNC). Home is HOME CLR, End BREAK, Page Up the pi key, Page Down
  ENG DIER'S, Backspace and Delete INS DEL. RESET is F9 and the pause button; Enter is
  only CR there.",
    load: Game::load_entry,
};

fn held_buttons(held: u16) -> u16 {
    BITS.iter()
        .enumerate()
        .fold(0, |all, (at, bit)| if held & 1 << at != 0 { all | bit } else { all })
}

struct Game {
    console: Sg,
    /// The SC-3000's key that each of [`LAYOUT`] is, as a bit of [`Sg::set_keys`].
    layout: [u64; LAYOUT.len()],
    /// The bits of [`LAYOUT`] that are CR.
    enter: u128,
    /// Whether Enter is held now. On the SC-3000 it is CR, and not the pause button.
    enter_held: bool,
    /// Whether the app pressed the reset key, for the next frame.
    reset: bool,
    /// The game's file, which its id is made from.
    data: Vec<u8>,
    /// RGBA for each colour number.
    colours: [[u8; 4]; 16],
}

/// A game's data, and whether its file says that it is the SC-3000's: a `.sc` file, or a `.zip` with
/// one in it. The cartridges do not say so themselves.
///
/// # Errors
/// The file cannot be read, or has no game in it.
pub fn read(path: &Path) -> Result<(Vec<u8>, bool), String> {
    let zip = path.extension().is_some_and(|end| end.eq_ignore_ascii_case("zip"));
    if zip {
        if let Ok(data) = files::read_game(path, &["sc"]) {
            return Ok((data, true));
        }
        return files::read_game(path, &["sg"]).map(|data| (data, false));
    }
    let sc = path.extension().is_some_and(|end| end.eq_ignore_ascii_case("sc"));
    files::read_game(path, &["sg", "sc"]).map(|data| (data, sc))
}

impl Game {
    /// Loads a game from bytes, using [`Start::game_name`] so "Auto" chooses the SC-3000 for `.sc`.
    fn load_entry(game: &[u8], start: &Start) -> Result<Box<dyn Console>, String> {
        let sc = start.game_name().is_some_and(|name| {
            Path::new(name).extension().is_some_and(|end| end.eq_ignore_ascii_case("sc"))
        });
        Ok(Box::new(Self::load(game, start, sc)?))
    }

    fn load(game: &[u8], settings: &[i32], sc: bool) -> Result<Self, String> {
        let machine = match settings[0] {
            1 => Machine::Sg1000,
            2 => Machine::Sc3000,
            _ if sc => Machine::Sc3000,
            _ => Machine::Sg1000,
        };
        let video = if settings[1] == 1 { Video::Pal } else { Video::Ntsc };
        let settings = Settings { machine, video, ..Settings::default() };
        let console = Sg::load(game, &settings).map_err(|e| e.to_string())?;
        let colours = palette().map(|[r, g, b]| [r, g, b, 0xFF]);
        let layout = LAYOUT.map(|(_, name)| keyboard::bit(name).expect("a key of the SC-3000"));
        let enter =
            (0..LAYOUT.len()).filter(|&at| LAYOUT[at].1 == "CR").fold(0, |all, at| all | 1 << at);
        Ok(Self {
            console,
            layout,
            enter,
            enter_held: false,
            reset: false,
            data: game.to_vec(),
            colours,
        })
    }

    fn sc3000(&self) -> bool {
        self.console.settings().machine == Machine::Sc3000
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

    fn keys(&self) -> &'static [&'static str] {
        if self.sc3000() { &HOST_KEYS } else { &[] }
    }

    fn set_keys(&mut self, held: u128) {
        let keys = (0..LAYOUT.len())
            .filter(|&at| held >> at & 1 != 0)
            .fold(0, |all, at| all | self.layout[at]);
        self.console.set_keys(keys);
        self.enter_held = held & self.enter != 0;
    }

    fn run_frame(&mut self, held: [u16; PLAYERS]) {
        let mut one = held_buttons(held[0]);
        if self.sc3000() {
            // Enter is the keyboard's CR there, and the pause button would be RESET too.
            if self.enter_held {
                one &= !pad::PAUSE;
            }
            // The reset key is held for one frame: a press is all that `/NMI` sees.
            if std::mem::take(&mut self.reset) {
                one |= pad::PAUSE;
            }
        }
        self.console.run_frame([one, held_buttons(held[1])]);
    }

    /// The SC-3000's RESET key. The SG-1000 has no reset button.
    fn reset(&mut self) -> bool {
        self.reset = self.sc3000();
        self.reset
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

/// The core as a front end takes it: a game is read whole, and its filename says whether it is `.sc`.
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

    fn sc3000() -> Game {
        // A ROM of `HALT`s.
        Game::load(&[0x76; 0x2000], &[2, 0], false).expect("a ROM loads")
    }

    #[test]
    fn every_key_of_the_sc3000_but_reset_has_a_key_of_the_player_s() {
        let game = sc3000();
        let all = game.layout.iter().fold(0, |all, bit| all | bit);
        assert_eq!(all, !keyboard::RESET & ((1 << keyboard::KEYS.len()) - 1));
        // forge-app stops at a name that it does not know. These are the names that it knows,
        // from `KEYS` in its `standalone/controls.rs` at the pinned commit.
        let known = "KeyA KeyB KeyC KeyD KeyE KeyF KeyG KeyH KeyI KeyJ KeyK KeyL KeyM KeyN KeyO KeyP \
            KeyQ KeyR KeyS KeyT KeyU KeyV KeyW KeyX KeyY KeyZ Digit0 Digit1 Digit2 Digit3 Digit4 \
            Digit5 Digit6 Digit7 Digit8 Digit9 ArrowUp ArrowDown ArrowLeft ArrowRight Enter \
            Backspace Space ShiftLeft ShiftRight ControlLeft ControlRight AltRight Comma Period \
            Slash Semicolon Quote BracketLeft BracketRight Minus Equal Numpad0 Numpad1 Numpad2 \
            Numpad3 Numpad4 Numpad5 Numpad6 Numpad7 Numpad8 Numpad9 NumpadEnter NumpadAdd \
            NumpadDecimal Backquote Backslash Insert Delete Home End PageUp PageDown AltLeft";
        let known: Vec<&str> = known.split_whitespace().collect();
        for name in HOST_KEYS {
            assert!(known.contains(&name), "forge-app knows {name}");
        }
        let mut names = HOST_KEYS.to_vec();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), LAYOUT.len(), "each key of the player's is there once");
    }

    #[test]
    fn only_the_sc3000_takes_keys() {
        let sg = Game::load(&[0x76; 0x2000], &[0, 0], false).expect("a ROM loads");
        assert!(sg.keys().is_empty());
        assert_eq!(sc3000().keys().len(), LAYOUT.len());
    }

    #[test]
    fn keys_go_to_the_sc3000_s_keys_by_name() {
        let mut game = sc3000();
        let at = |name: &str| HOST_KEYS.iter().position(|&n| n == name).unwrap();
        assert_eq!(game.layout[at("Quote")], keyboard::bit(":").unwrap());
        assert_eq!(game.layout[at("ShiftRight")], keyboard::bit("SHIFT").unwrap());
        assert_eq!(game.layout[at("Backquote")], keyboard::bit("@").unwrap());
        game.set_keys(1 << at("Quote") | 1 << at("ShiftRight"));
        assert!(!game.enter_held);
        game.set_keys(1 << at("NumpadEnter"));
        assert!(game.enter_held);
    }

    #[test]
    fn the_reset_button_is_the_sc3000_s_reset_key() {
        let mut game = sc3000();
        assert!(game.reset());
        game.run_frame([0; PLAYERS]);
        assert!(!game.reset, "it is held for one frame");
        let mut sg = Game::load(&[0x76; 0x2000], &[0, 0], false).expect("a ROM loads");
        assert!(!sg.reset(), "the SG-1000 has no reset button");
    }

    #[test]
    fn auto_is_the_sc_3000_for_a_sc_file_and_a_setting_wins() {
        let machine = |settings: &[i32], sc| {
            let game = Game::load(&[0x76; 0x2000], settings, sc).expect("a ROM loads");
            game.console.settings().machine
        };
        assert_eq!(machine(&[0, 0], true), Machine::Sc3000);
        assert_eq!(machine(&[0, 0], false), Machine::Sg1000);
        assert_eq!(machine(&[1, 0], true), Machine::Sg1000);
        assert_eq!(machine(&[2, 0], false), Machine::Sc3000);
    }
}
