//! Runs the core without a window, for developers: to time it, and to see its pictures. It only
//! reads games (`docs/development.md`).
#![forbid(unsafe_code)]

use std::path::Path;
use std::process::ExitCode;
use std::time::Instant;

use forge_app::files;
use sgemu_core::input::button;
use sgemu_core::{Console, Machine, Settings, Video, palette};

const USAGE: &str = "\
usage: sgemu-dev COMMAND GAME [options]

  run      runs the frames, and says how long they took and what the last picture's hash is
  shot     pictures after the frames --at (with commas), to --out-N.ppm

  --frames N      N frames (default 600)
  --at A,B,...    `shot`: after which frames
  --out PREFIX    `shot`: where the pictures go (default: shot)
  --plays         buttons: pause and 1 at first, then mostly right, with 1 and 2 now and then
  --pal           the PAL machine
  --sc3000        the SC-3000

It ends with status 3 when the core refuses the game.
";

/// What goes through title screens, and then moves about.
fn plays(frame: usize) -> u16 {
    let at = frame % 240;
    if frame < 1200 {
        return if (120..128).contains(&at) { button::ONE } else { 0 };
    }
    let mut held = 0;
    if at < 170 {
        held |= button::RIGHT;
    }
    if (180..200).contains(&at) {
        held |= button::UP;
    }
    if frame % 37 < 4 {
        held |= button::ONE;
    }
    if frame % 53 < 12 {
        held |= button::TWO;
    }
    held
}

/// FNV-1a over the picture's colour numbers.
fn hash(data: &[u8]) -> u64 {
    data.iter()
        .fold(0xCBF2_9CE4_8422_2325, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01B3))
}

fn write_ppm(console: &Console, path: &Path) -> Result<(), String> {
    let picture = console.picture();
    let colours = palette();
    let mut out = format!("P6\n{} {}\n255\n", picture.width, picture.height).into_bytes();
    for &colour in picture.pixels {
        out.extend_from_slice(&colours[usize::from(colour & 0x0F)]);
    }
    std::fs::write(path, out).map_err(|e| format!("{}: {e}", path.display()))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (Some(command), Some(game)) = (args.first(), args.get(1)) else {
        eprint!("{USAGE}");
        return ExitCode::from(2);
    };
    let value = |name: &str| args.iter().position(|a| a == name).and_then(|at| args.get(at + 1));
    let has = |name: &str| args.iter().any(|a| a == name);
    let frames: usize = value("--frames").and_then(|v| v.parse().ok()).unwrap_or(600);
    let at: Vec<usize> = value("--at")
        .map(|v| v.split(',').filter_map(|n| n.parse().ok()).collect())
        .unwrap_or_default();
    let out = value("--out").map_or("shot", String::as_str);
    let settings = Settings {
        machine: if has("--sc3000") { Machine::Sc3000 } else { Machine::Sg1000 },
        video: if has("--pal") { Video::Pal } else { Video::Ntsc },
        ..Settings::default()
    };
    let file = match files::read_game(Path::new(game), &["sg", "sc"]) {
        Ok(file) => file,
        Err(why) => {
            eprintln!("{why}");
            return ExitCode::from(1);
        }
    };
    let mut console = match Console::load(&file, &settings) {
        Ok(console) => console,
        Err(why) => {
            eprintln!("{why}");
            return ExitCode::from(3);
        }
    };
    let last = if command == "shot" { at.iter().copied().max().unwrap_or(frames) } else { frames };
    let start = Instant::now();
    for frame in 1..=last {
        let held = if has("--plays") { plays(frame) } else { 0 };
        console.run_frame([held, 0]);
        if command == "shot"
            && at.contains(&frame)
            && let Err(why) = write_ppm(&console, Path::new(&format!("{out}-{frame}.ppm")))
        {
            eprintln!("{why}");
            return ExitCode::from(1);
        }
    }
    let seconds = start.elapsed().as_secs_f64();
    println!(
        "{{\"frames\": {last}, \"seconds\": {seconds:.4}, \"fps\": {:.0}, \"picture\": \"{:016x}\", \"board\": \"{:?}\", \"unanswered\": {:?}}}",
        last as f64 / seconds,
        hash(console.picture().pixels),
        console.cartridge().board(),
        console.cartridge().unanswered_writes(),
    );
    ExitCode::SUCCESS
}
