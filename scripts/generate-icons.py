#!/usr/bin/env python3
"""Generate Kissa's cross-platform OS icon suite from assets/icons/kissa.svg."""

from __future__ import annotations

import io
import struct
from pathlib import Path

import gi

gi.require_version("GdkPixbuf", "2.0")
from gi.repository import GdkPixbuf  # noqa: E402
from PIL import Image  # noqa: E402

REPO_ROOT = Path(__file__).resolve().parent.parent
SVG_PATH = REPO_ROOT / "assets/icons/kissa.svg"
PNG_MAIN = REPO_ROOT / "assets/kissa-icon.png"
HICOLOR_DIR = REPO_ROOT / "assets/icons/hicolor"
ICO_OUT = REPO_ROOT / "assets/icons/kissa.ico"
ICNS_OUT = REPO_ROOT / "assets/icons/kissa.icns"

HICOLOR_SIZES = [16, 32, 48, 64, 128, 256, 512]
ICO_SIZES = [16, 24, 32, 48, 64, 128, 256]
ICNS_CHUNKS: list[tuple[bytes, int]] = [
    (b"icp4", 16),
    (b"icp5", 32),
    (b"ic11", 32),
    (b"icp6", 64),
    (b"ic12", 64),
    (b"ic07", 128),
    (b"ic08", 256),
    (b"ic13", 256),
    (b"ic09", 512),
    (b"ic14", 512),
    (b"ic10", 1024),
]


def render_svg(svg_path: Path, size: int) -> Image.Image:
    """Rasterize SVG at exact square size via librsvg/GdkPixbuf into RGBA Pillow Image."""
    pb = GdkPixbuf.Pixbuf.new_from_file_at_size(str(svg_path), size, size)
    mode = "RGBA" if pb.get_has_alpha() else "RGB"
    img = Image.frombytes(
        mode,
        (pb.get_width(), pb.get_height()),
        pb.get_pixels(),
        "raw",
        mode,
        pb.get_rowstride(),
        1,
    )
    return img.convert("RGBA")


def encode_png_bytes(img: Image.Image) -> bytes:
    """Encode a Pillow RGBA image into PNG bytes."""
    buf = io.BytesIO()
    img.save(buf, format="PNG", optimize=True)
    return buf.getvalue()


def encode_dib_entry(img: Image.Image) -> bytes:
    """Encode an RGBA image into a Windows 32-bit BGRA BMP DIB + 1-bit AND mask for ICO."""
    w, h = img.size
    header = struct.pack("<IIIHHIIIIII", 40, w, h * 2, 1, 32, 0, w * h * 4, 0, 0, 0, 0)
    raw = img.tobytes("raw", "RGBA")
    row_bytes = w * 4
    mask_stride = ((w + 31) // 32) * 4

    xor_rows = bytearray()
    and_rows = bytearray()
    for y in range(h - 1, -1, -1):
        row_start = y * row_bytes
        and_row = bytearray(mask_stride)
        for x in range(w):
            px = row_start + x * 4
            r, g, b, a = raw[px], raw[px + 1], raw[px + 2], raw[px + 3]
            xor_rows.extend((b, g, r, a))
            if a == 0:
                and_row[x // 8] |= 1 << (7 - (x % 8))
        and_rows.extend(and_row)

    return header + bytes(xor_rows) + bytes(and_rows)


def write_ico(svg_path: Path, out_ico: Path) -> None:
    """Build spec-compliant multi-resolution Windows .ico (16..128 DIB + 256 PNG)."""
    entries: list[tuple[int, bytes]] = []
    for sz in ICO_SIZES:
        img = render_svg(svg_path, sz)
        payload = encode_png_bytes(img) if sz == 256 else encode_dib_entry(img)
        entries.append((sz, payload))

    header = struct.pack("<HHH", 0, 1, len(entries))
    offset = 6 + 16 * len(entries)
    dir_bytes = bytearray()
    payload_bytes = bytearray()

    for sz, payload in entries:
        dim_byte = 0 if sz >= 256 else sz
        dir_bytes.extend(
            struct.pack(
                "<BBBBHHII",
                dim_byte,
                dim_byte,
                0,
                0,
                1,
                32,
                len(payload),
                offset,
            )
        )
        payload_bytes.extend(payload)
        offset += len(payload)

    out_ico.parent.mkdir(parents=True, exist_ok=True)
    out_ico.write_bytes(header + bytes(dir_bytes) + bytes(payload_bytes))


def write_icns(svg_path: Path, out_icns: Path) -> None:
    """Build spec-compliant Apple .icns with macOS HIG optical sizing for >= 64px icons."""
    rendered_cache: dict[int, bytes] = {}
    chunks = bytearray()

    for tag, size in ICNS_CHUNKS:
        if size not in rendered_cache:
            if size >= 64:
                inner = round(size * 880 / 1024)
                fg = render_svg(svg_path, inner)
                canvas = Image.new("RGBA", (size, size), (0, 0, 0, 0))
                pad = (size - inner) // 2
                canvas.alpha_composite(fg, (pad, pad))
                rendered_cache[size] = encode_png_bytes(canvas)
            else:
                rendered_cache[size] = encode_png_bytes(render_svg(svg_path, size))

        png_data = rendered_cache[size]
        chunks.extend(struct.pack(">4sI", tag, 8 + len(png_data)))
        chunks.extend(png_data)

    total_len = 8 + len(chunks)
    out_icns.parent.mkdir(parents=True, exist_ok=True)
    out_icns.write_bytes(b"icns" + struct.pack(">I", total_len) + bytes(chunks))


def main() -> None:
    if not SVG_PATH.exists():
        raise FileNotFoundError(f"Canonical SVG not found: {SVG_PATH}")

    # 1. Main 512x512 PNG for README & general branding
    main_png = render_svg(SVG_PATH, 512)
    main_png.save(PNG_MAIN, format="PNG", optimize=True)
    print(f"Wrote {PNG_MAIN.relative_to(REPO_ROOT)} ({PNG_MAIN.stat().st_size} B)")

    # 2. Linux hicolor icon theme PNGs
    for sz in HICOLOR_SIZES:
        out_path = HICOLOR_DIR / f"{sz}x{sz}/apps/kissa.png"
        out_path.parent.mkdir(parents=True, exist_ok=True)
        render_svg(SVG_PATH, sz).save(out_path, format="PNG", optimize=True)
        print(f"Wrote {out_path.relative_to(REPO_ROOT)} ({out_path.stat().st_size} B)")

    # 3. Windows .ico and macOS .icns
    write_ico(SVG_PATH, ICO_OUT)
    print(f"Wrote {ICO_OUT.relative_to(REPO_ROOT)} ({ICO_OUT.stat().st_size} B)")

    write_icns(SVG_PATH, ICNS_OUT)
    print(f"Wrote {ICNS_OUT.relative_to(REPO_ROOT)} ({ICNS_OUT.stat().st_size} B)")


if __name__ == "__main__":
    main()
