//! What the games see in a jack with paddles, and in one without (#3184).

use emu198x_runtime_atari_2600::{Atari2600Runtime, Model};
use emu198x_shell::{
    FamilyRuntime, FirmwareSet, HostIo, InputEvent, MachineCore, NullAudioSink, NullFrameSink,
    NullTraceSink, ResetKind,
};

/// A cartridge that does what *Astroblast* does at power-on: it empties the
/// capacitors, gives them two fields to charge, and keeps what it saw. It puts
/// INPT0-3 at `$81-$84` and then makes fields for ever.
fn paddle_finder() -> Vec<u8> {
    let mut rom = vec![0xEA; 4096];
    #[rustfmt::skip]
    let program = [
        0xA9, 0x80, 0x85, 0x01,       // LDA #$80 : STA VBLANK
        0xA9, 0x00, 0x85, 0x01,       // LDA #0 : STA VBLANK
        0xA0, 0x00, 0xA2, 0x00,       // LDY #0 : LDX #0
        0x85, 0x02, 0xCA, 0xD0, 0xFB, // STA WSYNC : DEX : BNE
        0x88, 0xC0, 0xFD, 0xD0, 0xF6, // DEY : CPY #$FD : BNE to the STA WSYNC
        0xA2, 0x03,                   // LDX #3
        0xB5, 0x08, 0x95, 0x81,       // LDA INPT0,X : STA $81,X
        0xCA, 0x10, 0xF9,             // DEX : BPL
        0xA9, 0x02, 0x85, 0x00,       // LDA #2 : STA VSYNC
        0x85, 0x02, 0x85, 0x02,       // STA WSYNC : STA WSYNC
        0xA9, 0x00, 0x85, 0x00,       // LDA #0 : STA VSYNC
        0xA2, 0x00,                   // LDX #0
        0x85, 0x02, 0xCA, 0xD0, 0xFB, // STA WSYNC : DEX : BNE
        0x4C, 0x1E, 0x10,             // JMP to the LDA #2
    ];
    rom[..program.len()].copy_from_slice(&program);
    rom[0x0FFC..0x0FFE].copy_from_slice(&[0x00, 0x10]);
    rom
}

fn run(runtime: &mut Atari2600Runtime, events: &[InputEvent]) {
    for frame in 0..8 {
        runtime
            .run_frame(&mut HostIo {
                input_events: if frame == 0 { events } else { &[] },
                frame_sink: &mut NullFrameSink,
                audio_sink: &mut NullAudioSink,
                trace_sink: &mut NullTraceSink,
            })
            .expect("frame");
    }
}

/// Whether the cartridge found a charged paddle on each line at power-on.
fn found(runtime: &Atari2600Runtime) -> [bool; 4] {
    let machine = runtime.machine().expect("machine");
    [0x81, 0x82, 0x83, 0x84].map(|at| machine.peek(at) & 0x80 != 0)
}

/// Whether each line has charged by now, whatever the cartridge saw.
fn charged(runtime: &Atari2600Runtime) -> [bool; 4] {
    let tia = runtime.machine().expect("machine").tia();
    [8, 9, 10, 11].map(|inpt| tia.read(inpt) & 0x80 != 0)
}

fn axis(port: u8, name: &'static str) -> InputEvent {
    InputEvent::Axis {
        port,
        name: name.into(),
        value: 0,
    }
}

#[test]
fn paddles_are_plugged_in_until_a_host_says_otherwise() {
    for model in Model::ALL {
        let mut runtime = Atari2600Runtime::new(model, paddle_finder()).expect("runtime");
        run(&mut runtime, &[]);
        assert_eq!(found(&runtime), [true; 4]);
    }
}

#[test]
fn an_unplugged_jack_stays_unplugged_through_resets_and_cartridges() {
    for model in Model::ALL {
        // Before there is a cartridge, as the app does it.
        let mut runtime = Atari2600Runtime::blank(model);
        runtime.set_paddles_fitted(1, false);
        runtime.insert_cartridge(paddle_finder()).expect("cart");
        let right_only = [false, false, true, true];
        run(&mut runtime, &[]);
        assert_eq!(found(&runtime), right_only);

        runtime.reset(ResetKind::Hard);
        run(&mut runtime, &[]);
        assert_eq!(found(&runtime), right_only, "after a reset");

        for target in Model::ALL {
            let mut other = runtime
                .replacement(target, &FirmwareSet::new())
                .expect("other console");
            run(&mut other, &[]);
            assert_eq!(found(&other), right_only, "on another console");
        }

        runtime.set_paddles_fitted(1, true);
        runtime.set_paddles_fitted(2, false);
        runtime.reset(ResetKind::Hard);
        run(&mut runtime, &[]);
        assert_eq!(found(&runtime), [true, true, false, false]);
    }
}

#[test]
fn turning_a_paddle_plugs_its_pair_in() {
    let aim = |at| InputEvent::Aim { port: 2, at };
    for (event, expected) in [
        (axis(1, "x"), [true, true, false, false]),
        (axis(2, "y"), [false, false, true, true]),
        (aim(Some((0, 0))), [false, false, true, true]),
        (aim(None), [false; 4]),
        (axis(1, "throttle"), [false; 4]),
    ] {
        let mut runtime = Atari2600Runtime::new(Model::default(), paddle_finder()).expect("cart");
        runtime.set_paddles_fitted(1, false);
        runtime.set_paddles_fitted(2, false);
        run(&mut runtime, std::slice::from_ref(&event));
        assert_eq!(found(&runtime), expected, "{event:?}");
        runtime.reset(ResetKind::Hard);
        run(&mut runtime, &[]);
        assert_eq!(found(&runtime), expected, "{event:?} and a reset");
    }
}

#[test]
fn a_save_keeps_its_jacks_until_a_paddle_turns() {
    let model = Model::default();
    for saved_with in [false, true] {
        let mut runtime = Atari2600Runtime::blank(model);
        runtime.set_paddles_fitted(1, saved_with);
        runtime.set_paddles_fitted(2, saved_with);
        runtime.insert_cartridge(paddle_finder()).expect("cart");
        run(&mut runtime, &[]);
        let save = runtime.snapshot().expect("save");

        for plugged_now in [false, true] {
            let mut restored = Atari2600Runtime::blank(model);
            restored.set_paddles_fitted(1, plugged_now);
            restored.set_paddles_fitted(2, plugged_now);
            restored.restore(&save).expect("load");
            assert_eq!(restored.snapshot().expect("save again"), save);
            run(&mut restored, &[]);
            assert_eq!(charged(&restored), [saved_with; 4]);

            run(&mut restored, &[axis(1, "x")]);
            assert_eq!(
                charged(&restored),
                [true, true, saved_with, saved_with],
                "saved {saved_with}, plugged {plugged_now}"
            );

            // Switched off and on, it has the host's choice again, except for
            // the pair that was turned.
            restored.reset(ResetKind::Hard);
            run(&mut restored, &[]);
            assert_eq!(found(&restored), [true, true, plugged_now, plugged_now]);
        }
    }
}

#[test]
fn aiming_can_turn_a_jacks_second_paddle() {
    // Fully clockwise charges in 8 lines; where a paddle starts takes hundreds.
    fn turned(runtime: &mut Atari2600Runtime, port: u8) -> [bool; 4] {
        let at = Some((i16::MAX, 0));
        run(runtime, &[InputEvent::Aim { port, at }]);
        let machine = runtime.machine_mut().expect("machine");
        machine.poke(0x01, 0x80);
        machine.step_instruction();
        machine.poke(0x01, 0x00);
        let start = machine.master_clock();
        while machine.master_clock() < start + 40 * 228 {
            machine.step_instruction();
        }
        charged(runtime)
    }
    for (port, first) in [(1, 0), (2, 2)] {
        for second in [false, true] {
            let new = || Atari2600Runtime::new(Model::default(), paddle_finder()).expect("cart");
            let expected = [0, 1, 2, 3].map(|line| line == first + usize::from(second));
            let mut runtime = new();
            runtime.set_aim_paddle(port, second);
            assert_eq!(turned(&mut runtime, port), expected);

            // The choice goes with the player to another console.
            let mut other = runtime
                .replacement(Model::Vcs2600Pal, &FirmwareSet::new())
                .expect("other console");
            assert_eq!(turned(&mut other, port), expected);
            runtime.reset(ResetKind::Hard);
            assert_eq!(turned(&mut runtime, port), expected);

            // The other jack keeps its first paddle.
            let mut runtime = new();
            runtime.set_aim_paddle(port, second);
            let other_first = [0, 1, 2, 3].map(|line| line == 2 - first);
            assert_eq!(turned(&mut runtime, 3 - port), other_first);
        }
    }
}

#[test]
fn a_released_key_plugs_a_keypad_into_an_empty_jack() {
    let mut runtime = Atari2600Runtime::new(Model::default(), paddle_finder()).expect("cart");
    runtime.set_paddles_fitted(1, false);
    runtime.set_paddles_fitted(2, false);
    let release = InputEvent::Button {
        port: 1,
        name: "keypad1".into(),
        pressed: false,
    };
    run(&mut runtime, &[release]);
    // A keypad holds its lines high until a key is pressed.
    assert_eq!(found(&runtime), [true, true, false, false]);
}
