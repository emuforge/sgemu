//! Runs ZEXDOC and ZEXALL for the Master System (<https://github.com/maxim-zhao/zexall-sms>,
//! release v0.21, GPL-2.0) on an SG-1000, to their end. Their README says that they print in the
//! TMS9918's text mode where there is no Master System VDP, "so this should work on an SG-1000".
//!
//! They are not in the repository (`docs/development.md`, "Test programs", says how to fetch them).
//! `SEGA8_TESTS` is the folder that has them as `zexall-sms/0.21/zexdoc.sms` and `zexall.sms`.
//! Without it these tests say "Not run" and pass, and so they do in a debug build, where they would
//! take hours. Both together take about a minute in release:
//!
//! ```sh
//! SEGA8_TESTS=~/emuforge/sega8-bench/tests \
//!   cargo test --release -p sgemu-core --test zexall -- --nocapture
//! ```
//!
//! Each is a 64 KB file, of which the program uses the first 32 KB (its source's memory map); the
//! SG-1000's slot has 48 KB,
//! so the test loads those. Besides the screen, the programs print to the SDSC debug console:
//! characters to port $FD, and commands to $FC, the last of which is "suspend emulation" ($01) when
//! they are done (SMS Power!'s "SDSC Debug Console" page, and the programs' `sdsc.inc`). The
//! SG-1000 has nothing on those ports. The test runs the Z80 on sgemu's own bus, and only listens
//! to those two ports on the way: the bus still sees every access.
//!
//! Each test's line ends in "OK", or shows its CRC and the one recorded on a Master System. ZEXDOC
//! leaves out flags 3 and 5, ZEXALL checks them too.

use std::path::PathBuf;

use forge_sn76489::{Kind, Psg};
use forge_tms9918::Vdp;
use forge_z80::Cpu;
use sgemu_core::bus::Bus;
use sgemu_core::{Cartridge, Machine, Video};

/// Where the release is, if `SEGA8_TESTS` names a folder that has it.
fn release() -> Option<PathBuf> {
    let folder = PathBuf::from(std::env::var_os("SEGA8_TESTS")?).join("zexall-sms/0.21");
    folder.is_dir().then_some(folder)
}

/// Z80 cycles that a run may take before it counts as stuck, about 2.8 hours of an SG-1000. ZEXDOC
/// takes about 74 minutes and ZEXALL 88.
const LIMIT: u64 = 3_579_545 * 3600 * 28 / 10;

/// How many tests with a CRC each program has.
const TESTS: usize = 79;

/// sgemu's bus, with the SDSC debug console listening on ports $FC and $FD.
struct Listening {
    bus: Bus,
    text: String,
    done: bool,
}

impl forge_z80::Bus for Listening {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        self.bus.read(address, at)
    }
    fn write(&mut self, address: u16, value: u8, at: u64) {
        self.bus.write(address, value, at);
    }
    fn input(&mut self, port: u16, at: u64) -> u8 {
        self.bus.input(port, at)
    }
    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        match (port as u8, value) {
            (0xFD, _) => self.text.push(char::from(value)),
            (0xFC, 0x01) => self.done = true,
            _ => {}
        }
        self.bus.output(port, value, at)
    }
    fn int(&mut self, at: u64) -> bool {
        self.bus.int(at)
    }
    fn next_interrupt(&mut self, at: u64) -> u64 {
        self.bus.next_interrupt(at)
    }
}

/// Runs one program to its end and gives what it printed to the debug console.
fn run(name: &str, sha1: &str) -> Option<String> {
    if cfg!(debug_assertions) {
        println!("Not run: {name} takes too long in a debug build; run it with --release");
        return None;
    }
    let Some(folder) = release() else {
        println!("Not run: SEGA8_TESTS has no zexall-sms/0.21 (docs/development.md)");
        return None;
    };
    let file = std::fs::read(folder.join(name)).expect("the program can be read");
    assert_eq!(
        sha1_smol::Sha1::from(&file).digest().to_string(),
        sha1,
        "{name} is release v0.21's"
    );
    let cartridge = Cartridge::load(&file[..0xC000]).expect("its first 48 KB load");
    let bus = Bus::new(cartridge, Machine::Sg1000, Vdp::new(Video::Ntsc), Psg::new(Kind::Ti), 0);
    let mut machine = Listening { bus, text: String::new(), done: false };
    let mut cpu = Cpu::new();
    while !machine.done {
        assert!(cpu.cycles() < LIMIT, "{name} did not end:\n{}", machine.text);
        let until = cpu.cycles() + 3_579_545;
        cpu.run(&mut machine, until);
    }
    let seconds = cpu.cycles() / 3_579_545;
    println!("{name}: done after {} minutes of an SG-1000\n{}", seconds / 60, machine.text);
    Some(machine.text)
}

/// The tests whose CRC was not the recorded one, and how many tests there were.
fn failures(text: &str) -> (Vec<String>, usize) {
    let lines: Vec<&str> = text.lines().collect();
    let mut failed = Vec::new();
    let mut tests = 0;
    for (at, line) in lines.iter().enumerate() {
        if line.trim_end().ends_with(" OK") {
            tests += 1;
        } else if line.starts_with(" CRC ") {
            tests += 1;
            failed.push(format!("{}:{line}", lines[at - 1]));
        }
    }
    (failed, tests)
}

/// Checks the text of a finished run.
fn check(name: &str, text: &str) {
    assert!(text.contains("* TMS9918 Text Mode"), "{name} found the TMS9918:\n{text}");
    assert!(text.contains("Tests complete"), "{name} ended:\n{text}");
    let (failed, tests) = failures(text);
    assert_eq!(tests, TESTS, "{name} ran all its tests:\n{text}");
    assert!(
        failed.is_empty(),
        "{name}: {} of {tests} failed:\n{}",
        failed.len(),
        failed.join("\n")
    );
    // The counts of each flag after $1FFF runs of `SCF` and `CCF` (the README of v0.20): on a Z80
    // whose flags there are stable, each is 0 or $1FFF.
    let counts = text.split("SCF/CCF tests:").nth(1).expect("the counts are shown");
    let counts: Vec<&str> = counts.split_whitespace().take(24).collect();
    assert!(
        counts.iter().all(|&count| count == "0000" || count == "1fff"),
        "{name}: the flags after SCF and CCF are always the same: {counts:?}"
    );
}

#[test]
fn zexdoc_finds_every_crc_that_a_master_system_gives_on_an_sg_1000() {
    if let Some(text) = run("zexdoc.sms", "23e895db089b03d11ea7b448e3f61c4b427279b1") {
        check("zexdoc", &text);
    }
}

#[test]
fn zexall_finds_every_crc_that_a_master_system_gives_with_flags_3_and_5_on_an_sg_1000() {
    if let Some(text) = run("zexall.sms", "3cdb58bfe62d5374fd8d7cd3df35c2b4f806924c") {
        check("zexall", &text);
    }
}
