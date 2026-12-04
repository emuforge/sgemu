//! The sgemu compatibility lab: forge's lab of stepped consoles, with what it needs to know of the
//! SG-1000 and SC-3000. See `README.md`.
#![forbid(unsafe_code)]

mod watch;

use std::path::Path;
use std::process::ExitCode;

use forge_app::files;
use forge_sweep::{Buttons, Lab, Machine, NotStarted, Picture};
use serde_json::{Value, json};
use sgemu_core::input::button;
use sgemu_core::{Console as Sg, Machine as Model, Settings, palette};

use watch::{Core, Watched};

/// The ends of the names of games' files: the SG-1000's, and the SC-3000's.
const GAMES: &[&str] = &["sg", "sc"];

static LAB: Lab = Lab {
    emulator: "sgemu",
    system: "sg1000",
    commit: env!("LAB_COMMIT"),
    games: include_str!("../games.tsv"),
    kinds: GAMES,
    identify,
    start,
};

/// A game's data, and the machine that its file is for: a `.sc` file, or a `.zip` with one in it,
/// is the SC-3000's (with 2 KB of RAM), and anything else the SG-1000's. As the sets of games name
/// them.
fn read(path: &Path) -> Result<(Vec<u8>, Model), String> {
    let zip = path.extension().is_some_and(|end| end.eq_ignore_ascii_case("zip"));
    if zip {
        if let Ok(data) = files::read_game(path, &["sc"]) {
            return Ok((data, Model::Sc3000));
        }
        return files::read_game(path, &["sg"]).map(|data| (data, Model::Sg1000));
    }
    let sc = path.extension().is_some_and(|end| end.eq_ignore_ascii_case("sc"));
    let data = files::read_game(path, GAMES)?;
    Ok((data, if sc { Model::Sc3000 } else { Model::Sg1000 }))
}

fn identify(path: &Path) -> Result<String, String> {
    Ok(sgemu_core::lab::identify(&read(path)?.0))
}

fn start(path: &Path) -> Result<Box<dyn Machine>, NotStarted> {
    let (game, machine) = read(path).map_err(|_| NotStarted::File)?;
    let settings = Settings { machine, ..Settings::default() };
    let console = Sg::load(&game, &settings).map_err(|e| NotStarted::Game(e.to_string()))?;
    Ok(Box::new(Watched::new(Console { console, colours: palette() })))
}

struct Console {
    console: Sg,
    colours: [[u8; 3]; 16],
}

/// Which buttons of the pad those are. Start is the console's pause button, as on the app's
/// gamepad: it has no other. Button 1 goes on in most games, and 2 is the other one.
fn held(held: Buttons) -> u16 {
    let Buttons { start, yes, no, right, left, up, down } = held;
    [
        (start, button::PAUSE),
        (yes, button::ONE),
        (no, button::TWO),
        (right, button::RIGHT),
        (left, button::LEFT),
        (up, button::UP),
        (down, button::DOWN),
    ]
    .into_iter()
    .fold(0, |all, (on, bit)| if on { all | bit } else { all })
}

impl Machine for Console {
    fn rate(&self) -> f64 {
        self.console.frame_rate()
    }

    fn run_frame(&mut self, buttons: Buttons) -> Result<(), String> {
        self.console.run_frame([held(buttons), 0]);
        Ok(())
    }

    fn picture(&self) -> Picture {
        let picture = self.console.picture();
        Picture {
            width: picture.width,
            height: picture.height,
            rgb: picture
                .pixels
                .iter()
                .take(picture.width * picture.height)
                .flat_map(|&colour| self.colours[usize::from(colour & 0x0F)])
                .collect(),
        }
    }

    fn save_state(&mut self) -> Vec<u8> {
        self.console.save_state()
    }

    fn load_state(&mut self, state: &[u8]) -> Result<(), String> {
        self.console.load_state(state)
    }
}

impl Core for Console {
    fn sha1(&self) -> String {
        self.console.cartridge().sha1().to_owned()
    }

    /// The machine, the board that the core's table gave, and the writes to the slot that nothing
    /// on the board took, for each 8 KB from $0000 (`Cartridge::unanswered_writes`). They count the
    /// runs that measure the controls too.
    fn board(&self) -> Value {
        let cartridge = self.console.cartridge();
        json!({
            "machine": format!("{:?}", self.console.settings().machine),
            "board": format!("{:?}", cartridge.board()),
            "unanswered_writes": cartridge.unanswered_writes(),
        })
    }
}

/// Whether a board is worth a look: something wrote to the slot where nothing took it.
fn notable(board: &Value) -> bool {
    board["unanswered_writes"].as_array().is_some_and(|w| w.iter().any(|n| n.as_u64() != Some(0)))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    watch::note_folder(&args);
    match args.first().map(String::as_str) {
        Some("steady") => watch::steady(&LAB, &args[1..]),
        Some("boards") => watch::boards(&LAB, &args[1..], notable),
        Some("help" | "--help" | "-h") | None => {
            let code = forge_sweep::main(&LAB);
            println!("{}", EXTRA);
            code
        }
        _ => forge_sweep::main(&LAB),
    }
}

/// What this lab has besides forge's commands.
const EXTRA: &str = "  sgemu-lab steady GAME... [--seconds N]
      whether each game runs the same twice from power on, and from a state
      saved halfway (20 s unless given)
  sgemu-lab boards [--out DIR] [--all]
      what the runs found of their boards (core.json): the SHA-1, the run,
      its outcome, the machine, the board and the writes to the slot that
      nothing took, for each 8 KB from $0000; without --all, only runs with
      such writes";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_of_games_is_as_it_should_be() {
        forge_sweep::games::check(LAB.games).unwrap();
    }

    #[test]
    fn each_button_is_its_own() {
        let press = |change: fn(&mut Buttons)| {
            let mut buttons = Buttons::default();
            change(&mut buttons);
            held(buttons)
        };
        let all = [
            press(|b| b.start = true),
            press(|b| b.yes = true),
            press(|b| b.no = true),
            press(|b| b.right = true),
            press(|b| b.left = true),
            press(|b| b.up = true),
            press(|b| b.down = true),
        ];
        assert_eq!(all.map(u16::count_ones), [1; 7]);
        assert_eq!(all.into_iter().fold(0, |all, bit| all | bit).count_ones(), 7);
        assert_eq!(held(Buttons::default()), 0);
    }

    /// A folder of this test's own.
    fn folder(test: &str) -> std::path::PathBuf {
        let folder = std::env::temp_dir().join(format!("sgemu-lab-{test}-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    /// A game of our own: it counts in RAM, and writes it to $8000 too, where a ROM has nothing.
    /// `ld hl,$c000; loop: inc (hl); ld a,(hl); ld ($8000),a; jr loop`
    const COUNTS: &[u8] = &[0x21, 0x00, 0xC0, 0x34, 0x7E, 0x32, 0x00, 0x80, 0x18, 0xF9];

    #[test]
    fn a_game_is_known_by_its_data_and_a_sc_file_is_the_sc3000s() {
        let folder = folder("known");
        let (sg, sc) = (folder.join("made.sg"), folder.join("made.sc"));
        std::fs::write(&sg, COUNTS).unwrap();
        std::fs::write(&sc, COUNTS).unwrap();
        assert_eq!(identify(&sg), Ok(files::game_id(COUNTS)));
        assert_eq!(identify(&sg), identify(&sc));
        assert_eq!(read(&sg).unwrap().1, Model::Sg1000);
        assert_eq!(read(&sc).unwrap().1, Model::Sc3000);
        assert!(start(&folder.join("none.sg")).is_err());
        std::fs::write(&sg, []).unwrap();
        assert!(matches!(start(&sg), Err(NotStarted::Game(_))));
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn a_game_runs_and_goes_on_the_same_from_its_state() {
        let folder = folder("runs");
        let game = folder.join("made.sg");
        std::fs::write(&game, COUNTS).unwrap();
        let mut console = start(&game).unwrap_or_else(|_| panic!("it does not start"));
        assert!((59.0..61.0).contains(&console.rate()));
        console.run_frame(Buttons { start: true, ..Buttons::default() }).unwrap();
        let picture = console.picture();
        assert_eq!(picture.rgb.len(), picture.width * picture.height * 3);
        let state = console.save_state();
        console.run_frame(Buttons::default()).unwrap();
        let after = console.save_state();
        assert!(after != state);
        console.load_state(&state).unwrap();
        assert!(console.save_state() == state);
        console.run_frame(Buttons::default()).unwrap();
        assert!(console.save_state() == after);
        assert!(console.load_state(&state[..4]).is_err());
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn writes_to_a_rom_are_counted_as_unanswered() {
        let mut console = Console {
            console: Sg::load(COUNTS, &Settings::default()).unwrap(),
            colours: palette(),
        };
        console.run_frame(Buttons::default()).unwrap();
        let board = console.board();
        assert_eq!(board["board"], "Rom");
        assert!(notable(&board));
        assert!(board["unanswered_writes"][4].as_u64().unwrap() > 1000);
        assert_eq!(console.sha1(), files::game_id(COUNTS));
    }

    #[test]
    fn steady_finds_a_game_of_our_own_the_same_each_time() {
        let folder = folder("steady");
        let game = folder.join("made.sg");
        std::fs::write(&game, COUNTS).unwrap();
        let found =
            watch::steady(&LAB, &[game.display().to_string(), "--seconds".into(), "4".into()]);
        assert_eq!(found, ExitCode::SUCCESS);
        let _ = std::fs::remove_dir_all(folder);
    }
}
