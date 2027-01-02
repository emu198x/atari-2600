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
| `Aim` | | the first paddle, left to right across the picture, or the second after `set_aim_paddle` |

A whole axis covers the clockwise third of a paddle's travel, which takes up to
one frame to read. The games I have tried look no further, and it puts a centred
control near the middle of the screen. `set_paddle` on a machine turns the whole
knob.

Each jack starts with a pair of paddles plugged in. `set_paddles_fitted` on the
runtime unplugs them, and the jack's two paddle lines then read low, as they do
with a joystick. *Astroblast* checks at power-on and uses a joystick only if the
left jack has no paddle. Turning a paddle plugs its pair back in.

A keypad key (`keypad1`, say) plugs a keypad into its jack. *Codebreaker* and the
other keypad games read an empty jack as keys held down, so a host without
paddles should send one key's release to each jack before the first frame.

How fast a paddle charges is still uncertain. The pot and the capacitor are in
Atari's service manual, but I have found no published figure for the voltage at
which the TIA reads the line as high, and other emulators disagree about it.

## The 32-in-1 cartridge

Atari's 32-in-1 (CX26163, 1988) has no menu: "each time the player turns the
power off and on, a new game is selected", in order (AtariProtos, *32 in 1*).
`reset` does the same here, from *UFO* to *Home Run* and round again. A save, or
a change between NTSC and PAL, keeps the game. The games are PAL ones.

## MegaBoy

Dynacom's *MegaBoy* has sixteen 4 KB banks and one hotspot, `$1FF0`, that steps
to the next (Kevin Horton, *Cart Information*, 1997). No other cartridge is
known to work that way, so it is recognised by its CRC. `Cartridge::scheme`
reports it as EF, and `Cartridge::steps_through_banks` tells them apart.

## The 128-in-1 Junior

Atari sold a 2600 Junior in Australia in 1991 with 128 games built in. The four
ROM dumps in TOSEC each hold sixteen of them, and the cartridge slot loads all
four. It starts the first game, and switching the console off and on (`reset`)
moves to the next one. A save, or a change between NTSC and PAL, keeps the game.

The real console doesn't work that way. Its COLOR/BW switch steps through the
games and a second switch picks one of four groups (Graham J. Percy, *128-in-1
FAQ*, 1998). I have found nothing that says what the COLOR/BW switch does to the
processor, so I haven't connected it. The FAQ also lists 32 games in a group,
and the dumps hold only the second sixteen.

Each crate is versioned on its own and bumps only when it changes. Releases go
through release-plz: merging its release pull request tags the crate and
publishes it.

Licensed GPL-2.0-or-later.
