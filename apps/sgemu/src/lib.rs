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
    Button, Console, Core, Emulator, Input, Opens, PLAYERS, Setting, Start, Values,
};
#[cfg(feature = "overscan")]
use forge_extra_overscan::OverscanPreset;
#[cfg(feature = "keypad")]
use forge_keypad::{
    KEY_DELETE, KEY_ENTER, KEY_RUN, KEY_SPACE, KeypadConfig, KeypadOverlay, Opacity,
    SC3000_KEYBOARD, TriggerMode,
};
use sgemu_core::input::button as pad;
use sgemu_core::keyboard;
use sgemu_core::{Board, Cartridge, Console as Sg, Machine, Settings, Video, palette};

const fn button(name: &'static str, pad: &'static str) -> Button {
    Button { name, pad }
}

/// By position, as on the console's own controller: button 1 on the left, 2 on the right. The
/// console's pause button is the gamepad's start. On SC-3000, Select opens the virtual keyboard.
static BUTTONS: &[Button] = &[
    button("1", "south"),
    button("2", "east"),
    button("pause", "start"),
    button("up", "up"),
    button("down", "down"),
    button("left", "left"),
    button("right", "right"),
    #[cfg(feature = "keypad")]
    button("keyboard", "select"),
];

/// What each of the first 7 buttons is for the core, in the same order.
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

const fn setting(
    name: &'static str,
    label: &'static str,
    values: Values,
    default: i32,
    at_reset: bool,
    on_controls: bool,
) -> Setting {
    Setting { name, label, values, default, at_reset, on_controls, excludes: "", per_game: false }
}

/// Flat settings list ordered from most-used player options to advanced hardware options.
static SETTINGS: &[Setting] = &[
    setting("machine", "Machine", Values::Choice(&["Auto", "SG-1000", "SC-3000"]), 0, true, false),
    setting("region", "Region", Values::Choice(&["NTSC", "PAL"]), 0, true, false),
    #[cfg(feature = "palettes")]
    setting(
        "palette",
        "Palette",
        Values::Choice(&["Standard TMS9918", "Vibrant", "Warm CRT"]),
        0,
        false,
        false,
    ),
    #[cfg(feature = "overscan")]
    setting(
        "overscan",
        "Overscan",
        Values::Choice(forge_extra_overscan::STANDARD_CHOICES),
        0,
        false,
        false,
    ),
    #[cfg(feature = "no_sprite_limit")]
    setting("no_sprite_limit", "Remove sprite limit", Values::Toggle, 0, false, false),
    #[cfg(feature = "keypad")]
    setting(
        "keypad_opacity",
        "SC-3000 keyboard opacity",
        Values::Choice(&forge_keypad::OPACITY_CHOICES),
        0,
        false,
        true,
    ),
    setting(
        "mapper",
        "Mapper",
        Values::Choice(&[
            "Auto",
            "SG-1000",
            "The Castle (8 KB)",
            "Taiwanese RAM A",
            "Taiwanese RAM B",
            "Sega BASIC",
        ]),
        0,
        true,
        false,
    ),
];

/// Looks up the index of a setting in [`SETTINGS`] by its key name.
fn setting_index(name: &str) -> Option<usize> {
    SETTINGS.iter().position(|s| s.name == name)
}

/// Reads a setting's current integer value from `settings`, falling back to its default.
fn setting_value(settings: &[i32], name: &str) -> i32 {
    setting_index(name)
        .map(|i| settings.get(i).copied().unwrap_or(SETTINGS[i].default))
        .unwrap_or(0)
}

/// Vibrant TMS9918A RGB palette preset.
#[cfg(feature = "palettes")]
const PALETTE_VIBRANT: [[u8; 4]; 16] = [
    [0x00, 0x00, 0x00, 0xFF],
    [0x00, 0x00, 0x00, 0xFF],
    [0x21, 0xC8, 0x42, 0xFF],
    [0x5E, 0xDC, 0x78, 0xFF],
    [0x54, 0x55, 0xED, 0xFF],
    [0x7D, 0x76, 0xFC, 0xFF],
    [0xD4, 0x52, 0x4D, 0xFF],
    [0x42, 0xEB, 0xF5, 0xFF],
    [0xFC, 0x55, 0x54, 0xFF],
    [0xFF, 0x79, 0x78, 0xFF],
    [0xD4, 0xC1, 0x54, 0xFF],
    [0xE6, 0xCE, 0x80, 0xFF],
    [0x21, 0xB0, 0x3B, 0xFF],
    [0xC9, 0x5B, 0xBA, 0xFF],
    [0xCC, 0xCC, 0xCC, 0xFF],
    [0xFF, 0xFF, 0xFF, 0xFF],
];

/// Warm CRT phosphor TMS9918A palette preset.
#[cfg(feature = "palettes")]
const PALETTE_WARM_CRT: [[u8; 4]; 16] = [
    [0x00, 0x00, 0x00, 0xFF],
    [0x08, 0x07, 0x06, 0xFF],
    [0x3E, 0xB8, 0x49, 0xFF],
    [0x74, 0xD0, 0x7D, 0xFF],
    [0x59, 0x55, 0xD4, 0xFF],
    [0x80, 0x76, 0xE8, 0xFF],
    [0xB9, 0x5E, 0x51, 0xFF],
    [0x65, 0xD4, 0xDE, 0xFF],
    [0xDB, 0x65, 0x59, 0xFF],
    [0xF0, 0x89, 0x7A, 0xFF],
    [0xCC, 0xC0, 0x5E, 0xFF],
    [0xDE, 0xD0, 0x87, 0xFF],
    [0x3A, 0xA2, 0x41, 0xFF],
    [0xB7, 0x66, 0xAF, 0xFF],
    [0xC6, 0xC1, 0xB6, 0xFF],
    [0xF5, 0xF0, 0xE6, 0xFF],
];

/// Returns the 16-entry RGBA palette for the given preset index (`0` = Standard TMS9918).
fn resolve_palette(index: i32) -> [[u8; 4]; 16] {
    #[cfg(feature = "palettes")]
    match index {
        1 => return PALETTE_VIBRANT,
        2 => return PALETTE_WARM_CRT,
        _ => {}
    }
    let _ = index;
    palette().map(|[r, g, b]| [r, g, b, 0xFF])
}

/// Maps a [`SC3000_KEYBOARD`] virtual key code to its [`sgemu_core::keyboard`] bitmask.
#[cfg(feature = "keypad")]
fn sc3000_code_to_key_bit(code: u16) -> u64 {
    match code {
        KEY_SPACE => keyboard::bit("SPACE").unwrap_or(0),
        KEY_DELETE => keyboard::bit("INS DEL").unwrap_or(0),
        KEY_ENTER => keyboard::bit("CR").unwrap_or(0),
        KEY_RUN => keyboard::bit("BREAK").unwrap_or(0),
        c if (b'0' as u16..=b'9' as u16).contains(&c)
            || (b'A' as u16..=b'Z' as u16).contains(&c) =>
        {
            let byte = [c as u8];
            std::str::from_utf8(&byte).ok().and_then(keyboard::bit).unwrap_or(0)
        }
        _ => 0,
    }
}

/// Composites TMS9918A sprites #5..#32 on scanlines that exceed the hardware 4-sprite cap.
#[cfg(feature = "no_sprite_limit")]
fn overlay_extra_tms_sprites(
    rgba: &mut [u8],
    width: usize,
    height: usize,
    vram: &[u8; 0x4000],
    regs: [u8; 8],
    colours: &[[u8; 4]; 16],
) {
    // Display blanked or text mode (M1 set) has no sprites.
    if regs[1] & 0x40 == 0 || regs[1] & 0x10 != 0 || width != 256 || height != 192 {
        return;
    }
    let is_16k = regs[1] & 0x80 != 0;
    let read_vram = |addr: u16| -> u8 {
        let a = usize::from(addr & 0x3FFF);
        let cell = if is_16k {
            a
        } else {
            (a & 0x3F) | (((a >> 12) & 1) << 6) | (((a >> 6) & 0x3F) << 7) | (a & 0x2000)
        };
        vram[cell]
    };

    let sat_base = u16::from(regs[5] & 0x7F) << 7;
    let pat_base = u16::from(regs[6] & 0x07) << 11;
    let size16 = regs[1] & 0x02 != 0;
    let mag = regs[1] & 0x01 != 0;
    let mag_shift = u8::from(mag);
    let spr_height: u8 = (if size16 { 16 } else { 8 }) << mag_shift;
    let spr_width: i16 = (if size16 { 16 } else { 8 }) << mag_shift;

    for y in 0..height {
        let mut found = [(0u8, 0u8); 32];
        let mut count = 0usize;
        let line = y as u8;
        for i in 0..32u8 {
            let sy = read_vram(sat_base | (u16::from(i) << 2));
            if sy == 0xD0 {
                break;
            }
            let row = line.wrapping_sub(sy.wrapping_add(1));
            if row < spr_height {
                found[count] = (i, row);
                count += 1;
            }
        }
        if count <= 4 {
            continue;
        }

        // Track pixel positions already drawn by higher-priority sprites (including #1..#4).
        let mut occupied = [0u64; 4];
        for (idx, &(spr_num, row)) in found[..count].iter().enumerate() {
            let entry = sat_base | (u16::from(spr_num) << 2);
            let sx_raw = read_vram(entry | 1);
            let name = u16::from(read_vram(entry | 2));
            let tag = read_vram(entry | 3);
            let colour = usize::from(tag & 0x0F);
            let row_unmag = u16::from(row >> mag_shift);
            let bits = if size16 {
                let a = pat_base | ((name & 0xFC) << 3) | (row_unmag & 15);
                (u16::from(read_vram(a)) << 8) | u16::from(read_vram(a | 16))
            } else {
                u16::from(read_vram(pat_base | (name << 3) | (row_unmag & 7))) << 8
            };
            let start = i16::from(sx_raw) - if tag & 0x80 != 0 { 32 } else { 0 };
            for dot in 0..spr_width {
                let px = start + dot;
                let bit_shift = (dot >> mag_shift) as u32;
                if !(0..256).contains(&px) || (bits & (0x8000u16 >> bit_shift)) == 0 {
                    continue;
                }
                let x = px as usize;
                let word = x >> 6;
                let bit = 1u64 << (x & 63);
                if colour != 0 && occupied[word] & bit == 0 {
                    occupied[word] |= bit;
                    if idx >= 4 {
                        let off = (y * width + x) * 4;
                        rgba[off..off + 4].copy_from_slice(&colours[colour]);
                    }
                }
            }
        }
    }
}

/// What forge-app runs.
pub static EMULATOR: Emulator = Emulator {
    name: "sgemu",
    version: env!("CARGO_PKG_VERSION"),
    commit: option_env!("EMUFORGE_BUILD_COMMIT"),
    files: &["sc", "sg"],
    buttons: BUTTONS,
    own_screen: false,
    settings: SETTINGS,
    help: "\
Keys: arrows or W A S D, Z (1), X (2), Enter (pause)
Gamepad: D-pad or left stick, bottom button (1), right (2), start (pause),
         select (SC-3000 virtual keyboard)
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
    /// Host physical SC-3000 keys currently held (before merging virtual keypad).
    host_keys: u64,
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
    /// Scratch RGBA buffer allocated only when video overlays or cropping are active.
    video_buf: Vec<u8>,
    #[cfg(feature = "no_sprite_limit")]
    no_sprite_limit: bool,
    #[cfg(feature = "overscan")]
    overscan: OverscanPreset,
    #[cfg(feature = "overscan")]
    crop_buf: Vec<u8>,
    #[cfg(feature = "keypad")]
    keypad: KeypadOverlay,
    #[cfg(feature = "keypad")]
    keypad_opacity: Opacity,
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
        Ok(Box::new(Self::load(game, start.settings(), sc)?))
    }

    fn load(game: &[u8], settings: &[i32], sc: bool) -> Result<Self, String> {
        let machine = match setting_value(settings, "machine") {
            1 => Machine::Sg1000,
            2 => Machine::Sc3000,
            _ if sc => Machine::Sc3000,
            _ => Machine::Sg1000,
        };
        let video = if setting_value(settings, "region") == 1 { Video::Pal } else { Video::Ntsc };
        let core_settings = Settings { machine, video, ..Settings::default() };

        let cartridge = match setting_value(settings, "mapper") {
            1 => Cartridge::load_as(game, Board::Rom),
            2 => Cartridge::load_as(game, Board::RamAt8000 { size: 0x2000 }),
            3 => Cartridge::load_as(game, Board::TaiwaneseRamA),
            4 => Cartridge::load_as(game, Board::TaiwaneseRamB),
            5 => Cartridge::load_as(game, Board::Basic),
            _ => Cartridge::load(game),
        }
        .map_err(|e| e.to_string())?;

        let console = Sg::with_cartridge(cartridge, &core_settings);
        let colours = resolve_palette(0);
        let layout = LAYOUT.map(|(_, name)| keyboard::bit(name).expect("a key of the SC-3000"));
        let enter =
            (0..LAYOUT.len()).filter(|&at| LAYOUT[at].1 == "CR").fold(0, |all, at| all | 1 << at);

        #[cfg(feature = "keypad")]
        let keypad_cfg = KeypadConfig {
            up_bit: 3,
            down_bit: 4,
            left_bit: 5,
            right_bit: 6,
            trigger_bit: 7,
            confirm_bit: 0,
            trigger_mode: TriggerMode::Toggle,
            ..KeypadConfig::default()
        };

        let mut loaded = Self {
            console,
            layout,
            host_keys: 0,
            enter,
            enter_held: false,
            reset: false,
            data: game.to_vec(),
            colours,
            video_buf: Vec::new(),
            #[cfg(feature = "no_sprite_limit")]
            no_sprite_limit: false,
            #[cfg(feature = "overscan")]
            overscan: OverscanPreset::Off,
            #[cfg(feature = "overscan")]
            crop_buf: Vec::new(),
            #[cfg(feature = "keypad")]
            keypad: KeypadOverlay::new(keypad_cfg),
            #[cfg(feature = "keypad")]
            keypad_opacity: Opacity::Opaque,
        };

        for (idx, s) in SETTINGS.iter().enumerate() {
            if !s.at_reset {
                let value = settings.get(idx).copied().unwrap_or(s.default);
                loaded.set(idx, value);
            }
        }
        Ok(loaded)
    }

    fn sc3000(&self) -> bool {
        self.console.settings().machine == Machine::Sc3000
    }

    fn video_postprocess_active(&self) -> bool {
        #[cfg(feature = "no_sprite_limit")]
        if self.no_sprite_limit {
            return true;
        }
        #[cfg(feature = "overscan")]
        if !self.overscan.is_off() {
            return true;
        }
        #[cfg(feature = "keypad")]
        if self.sc3000() && self.keypad.is_active() {
            return true;
        }
        false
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
        self.host_keys = (0..LAYOUT.len())
            .filter(|&at| held >> at & 1 != 0)
            .fold(0, |all, at| all | self.layout[at]);
        self.console.set_keys(self.host_keys);
        self.enter_held = held & self.enter != 0;
    }

    fn step(&mut self, input: &[Input; PLAYERS]) -> Result<(), String> {
        #[cfg(feature = "keypad")]
        let mut raw_one = input[0].buttons;
        #[cfg(not(feature = "keypad"))]
        let raw_one = input[0].buttons;

        #[cfg(feature = "keypad")]
        if self.sc3000() {
            let (active, code) =
                self.keypad.update(raw_one, input[0].axes[0], input[0].axes[1], &SC3000_KEYBOARD);
            let virtual_key = code.map_or(0, sc3000_code_to_key_bit);
            self.console.set_keys(self.host_keys | virtual_key);
            if active {
                // Suppress D-pad and button 1 from joystick while navigating virtual keyboard.
                raw_one &= !((1 << 0) | (1 << 3) | (1 << 4) | (1 << 5) | (1 << 6));
            }
        }

        let mut one = held_buttons(raw_one as u16);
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
        self.console.run_frame([one, held_buttons(input[1].buttons as u16)]);
        Ok(())
    }

    /// The SC-3000's RESET key. The SG-1000 has no reset button.
    fn reset(&mut self) -> bool {
        self.reset = self.sc3000();
        self.reset
    }

    fn present(&mut self, screen: &mut Screen<'_>) -> Result<(), String> {
        if !self.video_postprocess_active() {
            let picture = self.console.picture();
            // Each dot is written once, where the screen wants it.
            let into = screen.pixels(picture.width as u32, picture.height as u32);
            for (&colour, out) in picture.pixels.iter().zip(into.as_chunks_mut::<4>().0) {
                *out = self.colours[usize::from(colour & 0x0F)];
            }
            return Ok(());
        }

        let (w, h) = {
            let picture = self.console.picture();
            let byte_len = picture.width * picture.height * 4;
            self.video_buf.resize(byte_len, 0);
            for (&colour, out) in picture.pixels.iter().zip(self.video_buf.as_chunks_mut::<4>().0) {
                *out = self.colours[usize::from(colour & 0x0F)];
            }
            (picture.width, picture.height)
        };

        #[cfg(feature = "no_sprite_limit")]
        if self.no_sprite_limit {
            overlay_extra_tms_sprites(
                &mut self.video_buf,
                w,
                h,
                self.console.vdp_vram(),
                self.console.vdp_registers(),
                &self.colours,
            );
        }

        #[cfg(feature = "overscan")]
        if !self.overscan.is_off() {
            let crop = self.overscan.crop_for_dimensions(w, h);
            if !crop.is_empty() {
                let (cw, ch) = forge_extra_overscan::crop_rgba(
                    &self.video_buf,
                    w,
                    h,
                    crop,
                    &mut self.crop_buf,
                );
                #[cfg(feature = "keypad")]
                if self.sc3000() && self.keypad.is_active() {
                    self.keypad.draw_rgba_with_title(
                        &mut self.crop_buf,
                        cw,
                        ch,
                        &SC3000_KEYBOARD,
                        "SC-3000",
                        true,
                        self.keypad_opacity,
                    );
                }
                let into = screen.pixels(cw as u32, ch as u32);
                into.copy_from_slice(&self.crop_buf);
                return Ok(());
            }
        }

        #[cfg(feature = "keypad")]
        if self.sc3000() && self.keypad.is_active() {
            self.keypad.draw_rgba_with_title(
                &mut self.video_buf,
                w,
                h,
                &SC3000_KEYBOARD,
                "SC-3000",
                true,
                self.keypad_opacity,
            );
        }

        let into = screen.pixels(w as u32, h as u32);
        into.copy_from_slice(&self.video_buf);
        Ok(())
    }

    fn square(&self) -> f64 {
        let picture = self.console.picture();
        #[cfg(feature = "overscan")]
        if !self.overscan.is_off() {
            let crop = self.overscan.crop_for_dimensions(picture.width, picture.height);
            if !crop.is_empty() {
                let clamped = forge_extra_overscan::clamp_crop(picture.width, picture.height, crop);
                let cw = picture.width - clamped.left - clamped.right;
                let ch = picture.height - clamped.top - clamped.bottom;
                return cw as f64 / ch as f64;
            }
        }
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

    fn set(&mut self, setting: usize, value: i32) {
        let Some(info) = SETTINGS.get(setting) else {
            return;
        };
        match info.name {
            #[cfg(feature = "palettes")]
            "palette" => {
                self.colours = resolve_palette(value);
            }
            #[cfg(feature = "overscan")]
            "overscan" => {
                self.overscan =
                    OverscanPreset::from_standard_index(usize::try_from(value).unwrap_or(0));
            }
            #[cfg(feature = "no_sprite_limit")]
            "no_sprite_limit" => {
                self.no_sprite_limit = value != 0;
            }
            #[cfg(feature = "keypad")]
            "keypad_opacity" => {
                self.keypad_opacity = Opacity::from_index(usize::try_from(value).unwrap_or(0));
            }
            _ => {
                let _ = value;
            }
        }
    }

    fn shows_setting(&self, setting: usize) -> bool {
        let Some(info) = SETTINGS.get(setting) else {
            return true;
        };
        match info.name {
            "keypad_opacity" => self.sc3000(),
            _ => true,
        }
    }

    fn save_state(&mut self) -> Vec<u8> {
        self.console.save_state()
    }

    fn load_state(&mut self, state: &[u8]) -> Result<(), String> {
        let res = self.console.load_state(state);
        #[cfg(feature = "keypad")]
        if res.is_ok() {
            self.keypad.reset();
        }
        res
    }

    fn battery(&self) -> Option<&[u8]> {
        None
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(self.console.ram_mut())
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
/// it has its own, and turns this one off (the `activity` feature).
#[cfg(all(target_os = "android", feature = "activity"))]
#[allow(unsafe_code, reason = "the activity finds the app by this name")]
#[unsafe(no_mangle)]
fn android_main(app: forge_app::standalone::AndroidApp) {
    forge_app::standalone::android_main(&EMULATOR, app);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn default_values() -> Vec<i32> {
        SETTINGS.iter().map(|s| s.default).collect()
    }

    #[test]
    fn each_button_is_its_own_on_the_controller() {
        let all = (0..BITS.len()).fold(0, |all, at| {
            let bit = held_buttons(1 << at);
            assert!(bit.is_power_of_two() && all & bit == 0, "{}", BUTTONS[at].name);
            all | bit
        });
        assert_eq!((all, held_buttons(0xFFFF)), (pad::ALL, pad::ALL));
    }

    fn sc3000() -> Game {
        let mut vals = default_values();
        vals[setting_index("machine").unwrap()] = 2;
        Game::load(&[0x76; 0x2000], &vals, false).expect("a ROM loads")
    }

    #[test]
    fn every_key_of_the_sc3000_but_reset_has_a_key_of_the_player_s() {
        let game = sc3000();
        let all = game.layout.iter().fold(0, |all, bit| all | bit);
        assert_eq!(all, !keyboard::RESET & ((1 << keyboard::KEYS.len()) - 1));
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
        let sg = Game::load(&[0x76; 0x2000], &default_values(), false).expect("a ROM loads");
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
        game.step(&[Input::default(); PLAYERS]).unwrap();
        assert!(!game.reset, "it is held for one frame");
        let mut sg = Game::load(&[0x76; 0x2000], &default_values(), false).expect("a ROM loads");
        assert!(!sg.reset(), "the SG-1000 has no reset button");
    }

    #[test]
    fn auto_is_the_sc_3000_for_a_sc_file_and_a_setting_wins() {
        let machine = |choice: i32, sc: bool| {
            let mut vals = default_values();
            vals[setting_index("machine").unwrap()] = choice;
            let game = Game::load(&[0x76; 0x2000], &vals, sc).expect("a ROM loads");
            game.console.settings().machine
        };
        assert_eq!(machine(0, true), Machine::Sc3000);
        assert_eq!(machine(0, false), Machine::Sg1000);
        assert_eq!(machine(1, true), Machine::Sg1000);
        assert_eq!(machine(2, false), Machine::Sc3000);
    }

    #[test]
    fn mapper_override_system_ram_and_sc3000_keypad_work() {
        let mut vals = default_values();
        vals[setting_index("mapper").unwrap()] = 3; // Taiwanese RAM A
        let mut sg = Game::load(&[0x76; 0x2000], &vals, false).expect("loads");
        assert_eq!(sg.console.cartridge().board(), Board::TaiwaneseRamA);
        assert_eq!(sg.system_ram().unwrap().len(), 0x400);
        assert!(!sg.video_postprocess_active());

        let mut sc = sc3000();
        assert_eq!(sc.system_ram().unwrap().len(), 0x800);
        #[cfg(feature = "keypad")]
        {
            assert!(sc.shows_setting(setting_index("keypad_opacity").unwrap()));
            assert!(!sg.shows_setting(setting_index("keypad_opacity").unwrap()));
            assert_eq!(sc3000_code_to_key_bit(b'A' as u16), keyboard::bit("A").unwrap());
            assert_eq!(sc3000_code_to_key_bit(KEY_ENTER), keyboard::bit("CR").unwrap());
        }
    }
}
