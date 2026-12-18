#!/usr/bin/env python3
"""Lossless 4x contact sheets and nearest-neighbor 2x review thumbnails."""
import argparse
import pathlib
import struct
import zlib

WIDTH, HEIGHT = 1536, 864


def png(raw, w, h):
    def chunk(kind, data):
        return (struct.pack(">I", len(data)) + kind + data
                + struct.pack(">I", zlib.crc32(kind + data)))
    rows = b"".join(b"\0" + raw[i:i + 4*w] for i in range(0, len(raw), 4*w))
    return (b"\x89PNG\r\n\x1a\n"
            + chunk(b"IHDR", struct.pack(">2I5B", w, h, 8, 6, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(rows, 8)) + chunk(b"IEND", b""))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=pathlib.Path)
    args = parser.parse_args()
    for source in sorted(args.directory.glob("*.rgba")):
        raw = source.read_bytes()
        if len(raw) != WIDTH * HEIGHT * 4:
            raise ValueError(f"wrong 4x RGBA byte length: {source}")
        source.with_suffix(".png").write_bytes(png(raw, WIDTH, HEIGHT))
        half = b"".join(
            raw[i:i + 4]
            for y in range(0, HEIGHT, 2)
            for i in range(y * WIDTH * 4, (y + 1) * WIDTH * 4, 8)
        )
        (source.parent / (source.stem + "-2x.png")).write_bytes(
            png(half, WIDTH // 2, HEIGHT // 2)
        )


if __name__ == "__main__":
    main()
