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

Each crate is versioned on its own and bumps only when it changes. Releases go
through release-plz: merging its release pull request tags the crate and
publishes it.

Licensed GPL-2.0-or-later.
