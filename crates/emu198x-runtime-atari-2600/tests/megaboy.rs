//! Dynacom's MegaBoy, the one cartridge with F0 banking (#412).
//!
//! It is known by its CRC and the dump can't be committed, so the first test
//! makes an image of its own with the same CRC.

use std::{collections::HashSet, env, fs};

use emu198x_runtime_atari_2600::{Atari2600Runtime, Model};
use emu198x_shell::{FamilyRuntime, FirmwareSet, MachineCore, ResetKind};

/// Sixteen banks with the same program in each, and the loop MegaBoy uses to
/// reach the bank in A: step until the bank's own number is the one it wants.
/// The program goes to bank 7 and then to bank 2, and keeps the number that it
/// finds in each, at `$80` and `$81`.
fn bank_finder() -> Vec<u8> {
    let mut rom = Vec::with_capacity(65536);
    for number in 0..16 {
        let mut bank = vec![0xEA; 4096];
        #[rustfmt::skip]
        let program = [
            0xA2, 0xFF, 0x9A,       // LDX #$FF : TXS
            0xA9, 0x07,             // LDA #7
            0x20, 0xE0, 0xFF,       // JSR $FFE0
            0xAD, 0xEC, 0xFF,       // LDA $FFEC
            0x85, 0x80,             // STA $80
            0xA9, 0x02,             // LDA #2
            0x20, 0xE0, 0xFF,       // JSR $FFE0
            0xAD, 0xEC, 0xFF,       // LDA $FFEC
            0x85, 0x81,             // STA $81
            0xA9, 0x02, 0x85, 0x00, // LDA #2 : STA VSYNC
            0x85, 0x02, 0x85, 0x02, // STA WSYNC : STA WSYNC
            0x85, 0x02,             // STA WSYNC
            0xA9, 0x00, 0x85, 0x00, // LDA #0 : STA VSYNC
            0xA2, 0x00,             // LDX #0
            0x85, 0x02, 0xCA,       // STA WSYNC : DEX
            0xD0, 0xFB,             // BNE to the last STA WSYNC
            0x4C, 0x17, 0xF0,       // JMP $F017
        ];
        bank[..program.len()].copy_from_slice(&program);
        #[rustfmt::skip]
        let go_to_bank = [
            0xCD, 0xEC, 0xFF,       // $FFE0: CMP $FFEC
            0xF0, 0x06,             // BEQ to the RTS
            0x8D, 0xF0, 0xFF,       // STA $FFF0
            0x4C, 0xE0, 0xFF,       // JMP $FFE0
            0x60,                   // RTS
            number,                 // $FFEC
        ];
        bank[0xFE0..0xFED].copy_from_slice(&go_to_bank);
        bank[0xFFC..0xFFE].copy_from_slice(&[0x00, 0xF0]);
        rom.extend(bank);
    }
    // Four unused bytes, worked out to give the whole image MegaBoy's CRC.
    rom[0xF00..0xF04].copy_from_slice(&[0x25, 0xDE, 0x69, 0x27]);
    rom
}

/// Run to the first pictures, and say which banks the program reached.
fn banks_reached(runtime: &mut Atari2600Runtime) -> [u8; 2] {
    let machine = runtime.machine_mut().expect("machine");
    for _ in 0..3 {
        assert!(machine.run_native_frame().1, "no video field");
    }
    [0x80, 0x81].map(|addr| machine.peek(addr))
}

#[test]
fn a_program_reaches_the_banks_it_asks_for() {
    for model in Model::ALL {
        let mut runtime = Atari2600Runtime::new(model, bank_finder()).expect("cartridge");
        let start = runtime.machine().expect("machine");
        assert_eq!(start.peek(0x1FEC), 0, "starts in the first bank");
        assert_eq!(banks_reached(&mut runtime), [7, 2]);

        let save = runtime.snapshot().expect("save");
        let mut restored = Atari2600Runtime::blank(model);
        restored.restore(&save).expect("load");
        assert_eq!(restored.machine().expect("machine").peek(0x1FEC), 2);

        // A reset or another console starts again in the first bank.
        for target in Model::ALL {
            let mut other = restored
                .replacement(target, &FirmwareSet::new())
                .expect("other console");
            assert_eq!(other.machine().expect("machine").peek(0x1FEC), 0);
            assert_eq!(banks_reached(&mut other), [7, 2]);
        }
        restored.reset(ResetKind::Hard);
        assert_eq!(restored.machine().expect("machine").peek(0x1FEC), 0);
        assert_eq!(banks_reached(&mut restored), [7, 2]);
    }
}

#[test]
#[ignore = "FIXTURE: set EMU198X_ATARI_2600_MEGABOY_FIXTURE to the dump"]
fn megaboy_makes_a_picture() {
    let path = env::var_os("EMU198X_ATARI_2600_MEGABOY_FIXTURE").expect("set the fixture");
    let rom = fs::read(path).expect("read the dump");
    let mut runtime = Atari2600Runtime::new(Model::Vcs2600Ntsc, rom).expect("cartridge");
    let machine = runtime.machine_mut().expect("machine");
    // It sets itself up for half a second before its first field.
    for _ in 0..60 {
        machine.run_native_frame();
    }
    let fields = (0..60).filter(|_| machine.run_native_frame().1).count();
    assert_eq!(fields, 60, "missing fields");
    let colours: HashSet<u32> = machine.framebuffer().iter().copied().collect();
    assert!(colours.len() > 1, "the picture is blank");
}
