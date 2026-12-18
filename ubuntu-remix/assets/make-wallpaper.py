#!/usr/bin/env python3
"""Membuat wallpaper gradien ala Zorin OS tanpa dependensi eksternal."""

import struct
import sys
import zlib

WIDTH, HEIGHT = 1920, 1080

TOP = (0x1C, 0x2B, 0x4A)
BOTTOM = (0x08, 0x0B, 0x12)
ACCENT = (0x2E, 0x9B, 0xF0)


def lerp(a, b, t):
    return tuple(round(x + (y - x) * t) for x, y in zip(a, b))


def glow(rows, cx, cy, radius, alpha):
    for y in range(max(0, cy - radius), min(HEIGHT, cy + radius + 1)):
        dy = y - cy
        span = int((radius * radius - dy * dy) ** 0.5)
        row = rows[y]
        for x in range(max(0, cx - span), min(WIDTH, cx + span + 1)):
            offset = x * 3
            for channel in range(3):
                base = row[offset + channel]
                row[offset + channel] = (base * (255 - alpha) + ACCENT[channel] * alpha) // 255


def main(path):
    rows = []
    for y in range(HEIGHT):
        color = lerp(TOP, BOTTOM, y / (HEIGHT - 1))
        rows.append(bytearray(bytes(color) * WIDTH))

    glow(rows, WIDTH // 2, HEIGHT // 2 - 60, 620, 22)
    glow(rows, WIDTH - 260, 120, 380, 26)
    glow(rows, 120, HEIGHT - 80, 320, 18)

    raw = bytearray()
    for row in rows:
        raw.append(0)
        raw += row

    def chunk(tag, data):
        return (
            struct.pack(">I", len(data))
            + tag
            + data
            + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)
        )

    png = (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">IIBBBBB", WIDTH, HEIGHT, 8, 2, 0, 0, 0))
        + chunk(b"IDAT", zlib.compress(bytes(raw), 9))
        + chunk(b"IEND", b"")
    )
    with open(path, "wb") as handle:
        handle.write(png)
    print("wallpaper:", path, len(png), "bytes")


if __name__ == "__main__":
    main(sys.argv[1])
