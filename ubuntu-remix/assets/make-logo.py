#!/usr/bin/env python3
"""Membuat ikon logo Rust OS (PNG RGBA) tanpa dependensi eksternal."""

import struct
import sys
import zlib

ACCENT = (0x2E, 0x9B, 0xF0)
DARK = (0x1C, 0x2B, 0x4A)
GLYPH = (
    0b01111100,
    0b01000110,
    0b01000110,
    0b01111100,
    0b01011000,
    0b01001100,
    0b01000110,
    0b00000000,
)
SUPERSAMPLE = 4


def render(size):
    s = size * SUPERSAMPLE
    center = s / 2
    outer = s * 0.47
    inner = s * 0.375
    glyph_side = s * 0.52
    glyph_origin = (s - glyph_side) / 2
    cell = glyph_side / 8

    pixels = bytearray(s * s * 4)
    for y in range(s):
        for x in range(s):
            dx = x + 0.5 - center
            dy = y + 0.5 - center
            distance = (dx * dx + dy * dy) ** 0.5
            if distance > outer:
                continue
            color = DARK if distance <= inner else ACCENT
            if distance <= inner:
                gx = int((x - glyph_origin) / cell)
                gy = int((y - glyph_origin) / cell)
                if 0 <= gx < 8 and 0 <= gy < 8 and GLYPH[gy] & (0x80 >> gx):
                    color = ACCENT
            offset = (y * s + x) * 4
            pixels[offset : offset + 4] = bytes((color[0], color[1], color[2], 255))
    return pixels, s


def downsample(pixels, s, size):
    factor = s // size
    out = bytearray()
    for y in range(size):
        for x in range(size):
            r = g = b = a = 0
            for sy in range(factor):
                row = (y * factor + sy) * s
                for sx in range(factor):
                    offset = (row + x * factor + sx) * 4
                    r += pixels[offset]
                    g += pixels[offset + 1]
                    b += pixels[offset + 2]
                    a += pixels[offset + 3]
            total = factor * factor
            out += bytes((r // total, g // total, b // total, a // total))
    return out


def write_png(path, raw, size):
    rows = bytearray()
    stride = size * 4
    for y in range(size):
        rows.append(0)
        rows += raw[y * stride : (y + 1) * stride]

    def chunk(tag, data):
        return (
            struct.pack(">I", len(data))
            + tag
            + data
            + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)
        )

    png = (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0))
        + chunk(b"IDAT", zlib.compress(bytes(rows), 9))
        + chunk(b"IEND", b"")
    )
    with open(path, "wb") as handle:
        handle.write(png)
    print("logo:", path, len(png), "bytes")


def main(directory):
    pixels, s = render(128)
    for size in (128, 48):
        write_png(f"{directory}/logo-{size}.png", downsample(pixels, s, size), size)


if __name__ == "__main__":
    main(sys.argv[1])
