//! The ROMs of the 1991 Atari 2600 Junior with 128 games built in (#412).
//!
//! These ROMs can only be known by their CRC, and the dumps can't be committed,
//! so the first test makes an image of its own with the CRC of set 3.

use std::{collections::HashSet, env, fs, path::PathBuf};

use emu198x_runtime_atari_2600::{Atari2600Runtime, Model};
use emu198x_shell::{FamilyRuntime, FirmwareSet, MachineCore, ResetKind};

/// Sixteen 4 KB programs. Each stores its own number at `$80` and then makes
/// fields for ever.
fn sixteen_programs() -> Vec<u8> {
    let mut rom = Vec::with_capacity(65536);
    for game in 0..16 {
        let mut bank = vec![0xEA; 4096];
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
        bank[0xFFC..0xFFE].copy_from_slice(&[0x00, 0xF0]);
        rom.extend(bank);
    }
    // Four unused bytes, worked out to give the whole image the CRC of set 3.
    rom[0xF00..0xF04].copy_from_slice(&[0xA5, 0x89, 0x37, 0x9E]);
    rom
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
fn switching_off_and_on_steps_through_the_built_in_games() {
    for model in Model::ALL {
        let mut runtime = Atari2600Runtime::new(model, sixteen_programs()).expect("console ROM");
        for game in (0..16).chain([0, 1]) {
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
        let mut runtime =
            Atari2600Runtime::new(Model::Vcs2600Pal, rom.clone()).expect("console ROM");
        for (game, program) in rom.as_chunks::<4096>().0.iter().enumerate() {
            let machine = runtime.machine_mut().expect("machine");
            let mapped: Vec<u8> = (0x1000..0x2000).map(|addr| machine.peek(addr)).collect();
            assert_eq!(mapped, program, "set {set} game {}", game + 1);
            let fields = (0..120).filter(|_| machine.run_native_frame().1).count();
            assert!(fields > 100, "set {set} game {}: {fields} fields", game + 1);
            let colours: HashSet<u32> = machine.framebuffer().iter().copied().collect();
            assert!(colours.len() > 1, "set {set} game {} is blank", game + 1);
            runtime.reset(ResetKind::Hard);
        }
    }
}
