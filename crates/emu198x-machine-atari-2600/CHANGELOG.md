# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.53.6](https://github.com/emu198x/atari-2600/compare/emu198x-machine-atari-2600-v0.53.5...emu198x-machine-atari-2600-v0.53.6) - 2027-01-02

### Dependencies

- updated the following local packages: emu198x-common-atari-2600

## [0.53.5](https://github.com/emu198x/atari-2600/compare/emu198x-machine-atari-2600-v0.53.4...emu198x-machine-atari-2600-v0.53.5) - 2027-01-02

### Dependencies

- updated the following local packages: emu198x-common-atari-2600

## [0.53.4](https://github.com/emu198x/atari-2600/compare/emu198x-machine-atari-2600-v0.53.3...emu198x-machine-atari-2600-v0.53.4) - 2026-12-22

### Fixed

- show the project's homepage on crates.io

### Changed

- First release under the `emu198x-machine-atari-2600` name. Until now the crate was
  `machine-atari-2600`, versioned with the Emu198x suite and unpublished.

## [0.2.0](https://github.com/emu198x/emu198x/releases/tag/machine-atari-2600-v0.2.0) - 2026-06-04

### Added

- 6502 group on the shared debug tools (8 machines + Atari 800XL)
- *(atari-2600)* port machine + binary + Combat live boot

### Fixed

- *(6502)* move items before the test module (clippy items_after_test_module)

### Other

- *(release)* independent per-machine versioning, baseline 0.2.0
- rustfmt the workspace clean
- clear remaining workspace clippy issues
- workspace clippy autofix sweep
