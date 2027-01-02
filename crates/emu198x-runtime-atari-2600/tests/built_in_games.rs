//! ROMs that hold a game for each time the console is switched on: Atari's
//! 32-in-1 cartridge, and the 1991 Junior with 128 games built in (#412).
//!
//! These ROMs can only be known by their CRC, and the dumps can't be committed,
//! so the first test makes images of its own with the CRCs of the 32-in-1 and
//! of set 3 of the Junior.

use std::{collections::HashSet, env, fs, path::PathBuf};

use emu198x_runtime_atari_2600::{Atari2600Runtime, Model};
use emu198x_shell::{FamilyRuntime, FirmwareSet, MachineCore, ResetKind};

/// `games` programs of `size` bytes, and then `crc_fix` near the end of the
/// first, which gives the whole image the CRC of a real one. Each stores its own number at `$80` and then makes
/// fields for ever.
fn programs(games: u8, size: usize, crc_fix: [u8; 4]) -> Vec<u8> {
    let mut rom = Vec::with_capacity(65536);
    for game in 0..games {
        let mut bank = vec![0xEA; size];
        #[rustfmt::skip]
        let program = [
            0xA9, game,       // LDA #game
            0x85, 0x80,       // STA $80
            0xA9, 0x02,       // LDA #2
            0x85, 0x00,       // STA VSYNC
            0x85, 0x02,       // STA WSYNC
            0x85, 0x02,       // STA WSYNC
            0x85, 0x02,       // STA WSYNC
            0xA9, 0x00,       // LDA #0
            0x85, 0x00,       // STA VSYNC
            0xA2, 0x00,       // LDX #0
            0x85, 0x02,       // STA WSYNC
            0xCA,             // DEX
            0xD0, 0xFB,       // BNE to the last STA WSYNC
            0x4C, 0x04, 0xF0, // JMP $F004
        ];
        bank[..program.len()].copy_from_slice(&program);
        bank[size - 4..size - 2].copy_from_slice(&[0x00, 0xF0]);
        rom.extend(bank);
    }
    let unused = size - 0x100;
    rom[unused..unused + 4].copy_from_slice(&crc_fix);
    rom
}

/// An image with the CRC of the Junior's set 3.
fn sixteen_programs() -> Vec<u8> {
    programs(16, 4096, [0xA5, 0x89, 0x37, 0x9E])
}

/// An image with the CRC of the 32-in-1 cartridge.
fn thirty_two_programs() -> Vec<u8> {
    programs(32, 2048, [0x2E, 0xC3, 0xD6, 0xE2])
}

/// Run to the game's first pictures, and say which game it is.
fn running_game(runtime: &mut Atari2600Runtime) -> u8 {
    let machine = runtime.machine_mut().expect("machine");
    for _ in 0..3 {
        assert!(machine.run_native_frame().1, "no video field");
    }
    machine.peek(0x80)
}

#[test]
fn switching_off_and_on_steps_through_the_games() {
    for (model, rom, games) in Model::ALL.into_iter().flat_map(|model| {
        [
            (model, sixteen_programs(), 16),
            (model, thirty_two_programs(), 32),
        ]
    }) {
        let mut runtime = Atari2600Runtime::new(model, rom).expect("ROM");
        for game in (0..games).chain([0, 1]) {
            assert_eq!(running_game(&mut runtime), game);

            // A save and a change of console both keep the game.
            let save = runtime.snapshot().expect("save");
            let mut restored = Atari2600Runtime::blank(model);
            restored.restore(&save).expect("load");
            assert_eq!(running_game(&mut restored), game);
            for target in Model::ALL {
                let mut other = restored
                    .replacement(target, &FirmwareSet::new())
                    .expect("other console");
                assert_eq!(running_game(&mut other), game);
            }

            runtime.reset(ResetKind::Hard);
        }
    }
}

#[test]
#[ignore = "FIXTURE: set EMU198X_ATARI_2600_128_IN_1_FIXTURES to a directory with set1.a26 to set4.a26"]
fn every_built_in_game_makes_a_picture() {
    let root = PathBuf::from(
        env::var_os("EMU198X_ATARI_2600_128_IN_1_FIXTURES").expect("set the fixture directory"),
    );
    for set in 1..=4 {
        let rom = fs::read(root.join(format!("set{set}.a26"))).expect("read the dump");
        every_game_makes_a_picture(&rom, 4096, &format!("set {set}"));
    }
}

#[test]
#[ignore = "FIXTURE: set EMU198X_ATARI_2600_32_IN_1_FIXTURE to the CX26163 dump"]
fn every_game_of_the_32_in_1_makes_a_picture() {
    let path = env::var_os("EMU198X_ATARI_2600_32_IN_1_FIXTURE").expect("set the fixture");
    let rom = fs::read(path).expect("read the dump");
    every_game_makes_a_picture(&rom, 2048, "32-in-1");
}

/// Switch a PAL console on once for each `size` bytes of `rom`, and look at
/// what comes up.
fn every_game_makes_a_picture(rom: &[u8], size: usize, name: &str) {
    let mut runtime = Atari2600Runtime::new(Model::Vcs2600Pal, rom.to_vec()).expect("ROM");
    for (game, program) in rom.chunks(size).enumerate() {
        let machine = runtime.machine_mut().expect("machine");
        let mapped: Vec<u8> = (0x1000..0x2000).map(|addr| machine.peek(addr)).collect();
        for half in mapped.chunks(size) {
            assert_eq!(half, program, "{name} game {}", game + 1);
        }
        let fields = (0..120).filter(|_| machine.run_native_frame().1).count();
        assert!(fields > 100, "{name} game {}: {fields} fields", game + 1);
        let colours: HashSet<u32> = machine.framebuffer().iter().copied().collect();
        assert!(colours.len() > 1, "{name} game {} is blank", game + 1);
        runtime.reset(ResetKind::Hard);
    }
}
