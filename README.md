# atari-2600

The Atari 2600 family: shared 2600 wiring, the NTSC and PAL consoles, and the headless runtime.

| Crate | Registry |
|---|---|
| [`emu198x-common-atari-2600`](crates/emu198x-common-atari-2600) | [crates.io](https://crates.io/crates/emu198x-common-atari-2600) |
| [`emu198x-machine-atari-2600`](crates/emu198x-machine-atari-2600) | [crates.io](https://crates.io/crates/emu198x-machine-atari-2600) |
| [`emu198x-machine-atari-2600-pal`](crates/emu198x-machine-atari-2600-pal) | [crates.io](https://crates.io/crates/emu198x-machine-atari-2600-pal) |
| [`emu198x-runtime-atari-2600`](crates/emu198x-runtime-atari-2600) | [crates.io](https://crates.io/crates/emu198x-runtime-atari-2600) |

Part of [Emu198x](https://github.com/emu198x/emu198x), a family of
cycle-accurate retro-computing emulators. Used by the Emu198x Atari 2600 binary and the browser fleet.

## Controllers

The runtime takes host input events by controller jack, 1 (left) or 2 (right):

| Event | Names | What it moves |
|---|---|---|
| `Button` | `up`, `down`, `left`, `right`, `fire` | the joystick in that jack |
| `Axis` | `x`, `y` | the jack's first and second paddle, positive clockwise |
| `Button` | `right`, `left` | the first and second paddle's button, which share those joystick lines |
| `Aim` | | the first paddle, left to right across the picture |

A whole axis covers the clockwise third of a paddle's travel, which takes up to
one frame to read. The games I have tried look no further, and it puts a centred
control near the middle of the screen. `set_paddle` on a machine turns the whole
knob.

How fast a paddle charges is still uncertain. The pot and the capacitor are in
Atari's service manual, but I have found no published figure for the voltage at
which the TIA reads the line as high, and other emulators disagree about it.

Each crate is versioned on its own and bumps only when it changes. Releases go
through release-plz: merging its release pull request tags the crate and
publishes it.

Licensed GPL-2.0-or-later.
