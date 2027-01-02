# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.54.6](https://github.com/emu198x/atari-2600/compare/emu198x-runtime-atari-2600-v0.54.5...emu198x-runtime-atari-2600-v0.54.6) - 2027-01-02

### Added

- turn a jack's second paddle with the mouse
- let a game find a joystick in place of the paddles

## [0.54.5](https://github.com/emu198x/atari-2600/compare/emu198x-runtime-atari-2600-v0.54.4...emu198x-runtime-atari-2600-v0.54.5) - 2027-01-02

### Added

- step through the 128-in-1 Junior's games by switching it off and on

## [0.54.4](https://github.com/emu198x/atari-2600/compare/emu198x-runtime-atari-2600-v0.54.3...emu198x-runtime-atari-2600-v0.54.4) - 2027-01-02

### Added

- turn an Atari 2600 paddle with the mouse

### Fixed

- leave a centred Atari 2600 paddle near the middle

## [0.54.3](https://github.com/emu198x/atari-2600/compare/emu198x-runtime-atari-2600-v0.54.2...emu198x-runtime-atari-2600-v0.54.3) - 2027-01-02

### Fixed

- turn Atari 2600 paddles the right way

## [0.54.2](https://github.com/emu198x/atari-2600/compare/emu198x-runtime-atari-2600-v0.54.1...emu198x-runtime-atari-2600-v0.54.2) - 2026-12-30

### Performance

- run the Atari 2600 with 4% less processor time

## [0.54.1](https://github.com/emu198x/atari-2600/compare/emu198x-runtime-atari-2600-v0.54.0...emu198x-runtime-atari-2600-v0.54.1) - 2026-12-22

### Fixed

- show the project's homepage on crates.io

## [0.54.0](https://github.com/emu198x/atari-2600/compare/emu198x-runtime-atari-2600-v0.53.3...emu198x-runtime-atari-2600-v0.54.0) - 2026-12-22

### Added

- [**breaking**] move the runtime to shell 0.45

### Changed

- First release under the `emu198x-runtime-atari-2600` name. Until now the crate was
  `runtime-atari-2600`, versioned with the Emu198x suite and unpublished.

## [0.2.0](https://github.com/emu198x/emu198x/releases/tag/runtime-atari-2600-v0.2.0) - 2026-06-04

### Added

- 6502 group on the shared debug tools (8 machines + Atari 800XL)
- *(atari-2600)* operational parity — runtime crate, MCP server, shell-backed script

### Other

- *(release)* independent per-machine versioning, baseline 0.2.0
- rustfmt the workspace clean
