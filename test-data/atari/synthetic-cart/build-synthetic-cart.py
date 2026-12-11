#!/usr/bin/env python3
"""Build a synthetic, fully-free Atari 2600 cartridge that proves the machine boots.

The 2600 declares no firmware: a cartridge is all it needs. So "does it
boot" can be answered with no commercial ROM, given a cartridge the project
is free to ship.

Companion to `test-data/sega/synthetic-cart/` and
`test-data/nintendo/synthetic-cart/`.

## Why this one is different

The other machines have a framebuffer the video chip fills on its own. The
2600 has no framebuffer at all — the TIA paints whatever its colour
registers hold as the beam sweeps, and the picture exists only because the
CPU and the beam run together. Writing `COLUBK` and spinning is therefore a
complete program: every subsequent scanline is painted by hardware that
keeps running.

It also means the picture is not uniform. The TIA renders the 68-clock
horizontal blank as black on every line, so a test has to crop to the
visible window rather than assert the whole buffer.
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

ROM_SIZE = 4 * 1024
ORIGIN = 0xF000

# TIA colour registers hold (hue << 4) | luminance, and the palette is
# indexed by the value >> 1. $1C selects NTSC entry $0E — a bright shade
# nothing near black could be confused with. The TIA powers up at zero.
COLUBK_VALUE = 0x1C
EXPECTED_ARGB = 0xFFD4D478

VSYNC = 0x00
VBLANK = 0x01
COLUBK = 0x09


def program() -> bytes:
    code = bytearray()
    code += bytes([0x78])  # sei
    code += bytes([0xD8])  # cld
    code += bytes([0xA2, 0xFF])  # ldx #$FF
    code += bytes([0x9A])  # txs
    code += bytes([0xA9, 0x00])  # lda #$00
    code += bytes([0x85, VSYNC])  # sta VSYNC — not in sync
    code += bytes([0x85, VBLANK])  # sta VBLANK — output enabled
    code += bytes([0xA9, COLUBK_VALUE])  # lda #$1C
    code += bytes([0x85, COLUBK])  # sta COLUBK
    loop = ORIGIN + len(code)
    code += bytes([0x4C, loop & 0xFF, loop >> 8])  # jmp loop
    return bytes(code)


def build() -> bytes:
    rom = bytearray(b"\xFF" * ROM_SIZE)
    code = program()
    rom[0 : len(code)] = code
    # Vectors at the top of the 4 KB image: NMI, RESET, IRQ.
    rom[0x0FFA:0x0FFC] = ORIGIN.to_bytes(2, "little")
    rom[0x0FFC:0x0FFE] = ORIGIN.to_bytes(2, "little")
    rom[0x0FFE:0x1000] = ORIGIN.to_bytes(2, "little")
    return bytes(rom)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out-dir", type=Path, default=Path(__file__).parent)
    parser.add_argument(
        "--check",
        action="store_true",
        help="rebuild and compare instead of writing",
    )
    args = parser.parse_args()

    images = (("atari-2600.a26", build()),)
    drifted = []
    for name, image in images:
        path = args.out_dir / name
        if args.check:
            if (path.read_bytes() if path.exists() else b"") != image:
                drifted.append(name)
        else:
            path.write_bytes(image)
            print(f"wrote {path} ({len(image)} bytes)")

    if drifted:
        print(f"cartridges have drifted: {', '.join(drifted)}", file=sys.stderr)
        print("Run `python3 build-synthetic-cart.py` and commit.", file=sys.stderr)
        return 1
    if args.check:
        print(f"cartridges are current ({len(images)})")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
