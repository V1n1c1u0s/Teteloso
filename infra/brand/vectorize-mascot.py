#!/usr/bin/env python3
"""Build a transparent, raster-backed SVG mascot with Inkscape's CLI."""

from __future__ import annotations

import base64
import binascii
import shutil
import struct
import subprocess
import sys
import tempfile
import zlib
from array import array
from dataclasses import dataclass
from pathlib import Path
from urllib.parse import quote
import xml.etree.ElementTree as ET


ROOT = Path(__file__).resolve().parents[2]
SOURCE_DIR = ROOT / "data" / "raw" / "brand"
PROCESSED_DIR = ROOT / "data" / "processed" / "brand"
PUBLIC_DIR = ROOT / "public" / "assets" / "brand"
NEXT_PUBLIC_DIR = ROOT / "src" / "public" / "assets" / "brand"
SVG_NS = "http://www.w3.org/2000/svg"
XLINK_NS = "http://www.w3.org/1999/xlink"
PNG_SIGNATURE = b"\x89PNG\r\n\x1a\n"

ET.register_namespace("", SVG_NS)
ET.register_namespace("xlink", XLINK_NS)


@dataclass(frozen=True)
class BrandAsset:
    source_stem: str
    output_stem: str
    title: str


BRAND_ASSETS = (
    BrandAsset(
        source_stem="brand-mascot-genie-no-flames",
        output_stem="brand-mascot-genie",
        title="Flame-free cyclops genie mascot",
    ),
    BrandAsset(
        source_stem="brand-mascot-genie-flames",
        output_stem="brand-mascot-genie-flames",
        title="Cyclops genie mascot with flames",
    ),
    BrandAsset(
        source_stem="brand-lockup-teteloso",
        output_stem="brand-lockup-teteloso",
        title="Teteloso brand lockup with genie mascot and wordmark",
    ),
)


def find_source(asset: BrandAsset) -> Path:
    preferred = SOURCE_DIR / f"{asset.source_stem}.jpeg"
    if preferred.is_file():
        return preferred

    candidates = sorted(SOURCE_DIR.glob(f"{asset.source_stem}.*"))
    if candidates:
        return candidates[0]
    raise FileNotFoundError(
        f"No source found for {asset.output_stem} in {SOURCE_DIR} "
        f"(expected {asset.source_stem}.*)."
    )


def png_chunks(data: bytes):
    if not data.startswith(PNG_SIGNATURE):
        raise ValueError("FFmpeg did not produce a valid PNG image.")
    offset = len(PNG_SIGNATURE)
    while offset < len(data):
        length = struct.unpack_from(">I", data, offset)[0]
        kind = data[offset + 4 : offset + 8]
        start = offset + 8
        payload = data[start : start + length]
        expected_crc = struct.unpack_from(">I", data, start + length)[0]
        if binascii.crc32(kind + payload) & 0xFFFFFFFF != expected_crc:
            raise ValueError("PNG chunk checksum failed.")
        yield kind, payload
        offset = start + length + 4
        if kind == b"IEND":
            break


def paeth(left: int, above: int, upper_left: int) -> int:
    estimate = left + above - upper_left
    distances = (
        abs(estimate - left),
        abs(estimate - above),
        abs(estimate - upper_left),
    )
    return (left, above, upper_left)[distances.index(min(distances))]


def decode_rgb_png(data: bytes) -> tuple[int, int, bytearray]:
    width = height = color_type = bit_depth = interlace = None
    compressed = bytearray()
    for kind, payload in png_chunks(data):
        if kind == b"IHDR":
            width, height, bit_depth, color_type, _, _, interlace = struct.unpack(
                ">IIBBBBB", payload
            )
        elif kind == b"IDAT":
            compressed.extend(payload)

    if (bit_depth, color_type, interlace) != (8, 2, 0):
        raise ValueError("Expected a non-interlaced 8-bit RGB PNG from FFmpeg.")
    assert width is not None and height is not None

    stride = width * 3
    raw = zlib.decompress(compressed)
    pixels = bytearray(height * stride)
    source_offset = 0
    for y in range(height):
        filter_type = raw[source_offset]
        source_offset += 1
        row_start = y * stride
        for x in range(stride):
            value = raw[source_offset + x]
            left = pixels[row_start + x - 3] if x >= 3 else 0
            above = pixels[row_start - stride + x] if y else 0
            upper_left = pixels[row_start - stride + x - 3] if y and x >= 3 else 0
            if filter_type == 1:
                value += left
            elif filter_type == 2:
                value += above
            elif filter_type == 3:
                value += (left + above) // 2
            elif filter_type == 4:
                value += paeth(left, above, upper_left)
            elif filter_type != 0:
                raise ValueError(f"Unsupported PNG filter type: {filter_type}")
            pixels[row_start + x] = value & 0xFF
        source_offset += stride
    return width, height, pixels


def encode_rgba_png(width: int, height: int, rgb: bytearray, alpha: bytearray) -> bytes:
    rows = bytearray()
    for y in range(height):
        rows.append(0)
        rgb_start = y * width * 3
        alpha_start = y * width
        for x in range(width):
            pixel_start = rgb_start + x * 3
            rows.extend(rgb[pixel_start : pixel_start + 3])
            rows.append(alpha[alpha_start + x])

    def chunk(kind: bytes, payload: bytes) -> bytes:
        body = kind + payload
        return struct.pack(">I", len(payload)) + body + struct.pack(
            ">I", binascii.crc32(body) & 0xFFFFFFFF
        )

    header = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    return PNG_SIGNATURE + chunk(b"IHDR", header) + chunk(
        b"IDAT", zlib.compress(rows, level=9)
    ) + chunk(b"IEND", b"")


def morphology_pass(
    mask: bytearray, width: int, height: int, radius: int, *, dilate: bool, vertical: bool
) -> bytearray:
    output = bytearray(width * height)
    line_count = width if vertical else height
    line_length = height if vertical else width

    def index(line: int, position: int) -> int:
        return position * width + line if vertical else line * width + position

    for line in range(line_count):
        count = 0
        initial_end = min(line_length - 1, radius)
        for position in range(initial_end + 1):
            count += mask[index(line, position)]
        for position in range(line_length):
            start = max(0, position - radius)
            end = min(line_length - 1, position + radius)
            output[index(line, position)] = int(count > 0) if dilate else int(count == end - start + 1)
            leaving = position - radius
            entering = position + radius + 1
            if leaving >= 0:
                count -= mask[index(line, leaving)]
            if entering < line_length:
                count += mask[index(line, entering)]
    return output


def close_transparency_leaks(alpha: bytearray, width: int, height: int) -> None:
    """Close narrow leaks in the background mask that enter enclosed dark artwork details."""
    foreground = bytearray(1 if value else 0 for value in alpha)
    radius = 2
    foreground = morphology_pass(foreground, width, height, radius, dilate=True, vertical=False)
    foreground = morphology_pass(foreground, width, height, radius, dilate=True, vertical=True)
    foreground = morphology_pass(foreground, width, height, radius, dilate=False, vertical=False)
    foreground = morphology_pass(foreground, width, height, radius, dilate=False, vertical=True)
    for index, is_foreground in enumerate(foreground):
        if is_foreground and alpha[index] == 0:
            alpha[index] = 255


def remove_edge_background(png_data: bytes) -> tuple[bytes, int, int]:
    """Make the edge-connected dark backdrop transparent without removing interior shadows."""
    width, height, rgb = decode_rgb_png(png_data)
    stride = width * 3

    corner_samples = []
    sample_size = min(16, width, height)
    for origin_x, origin_y in (
        (0, 0),
        (width - sample_size, 0),
        (0, height - sample_size),
        (width - sample_size, height - sample_size),
    ):
        for y in range(origin_y, origin_y + sample_size):
            for x in range(origin_x, origin_x + sample_size):
                index = y * stride + x * 3
                corner_samples.append((rgb[index], rgb[index + 1], rgb[index + 2]))

    background = tuple(
        sorted(sample[channel] for sample in corner_samples)[len(corner_samples) // 2]
        for channel in range(3)
    )
    threshold = 5
    threshold_squared = threshold * threshold

    def close_to_background(pixel_index: int) -> bool:
        offset = pixel_index * 3
        return sum(
            (rgb[offset + channel] - background[channel]) ** 2 for channel in range(3)
        ) <= threshold_squared

    alpha = bytearray(b"\xff") * (width * height)
    queue = array("I")

    def add_edge_pixel(index: int) -> None:
        if alpha[index] and close_to_background(index):
            alpha[index] = 0
            queue.append(index)

    for x in range(width):
        add_edge_pixel(x)
        add_edge_pixel((height - 1) * width + x)
    for y in range(height):
        add_edge_pixel(y * width)
        add_edge_pixel(y * width + width - 1)

    position = 0
    while position < len(queue):
        index = queue[position]
        position += 1
        x = index % width
        if x and alpha[index - 1] and close_to_background(index - 1):
            alpha[index - 1] = 0
            queue.append(index - 1)
        if x + 1 < width and alpha[index + 1] and close_to_background(index + 1):
            alpha[index + 1] = 0
            queue.append(index + 1)
        if index >= width and alpha[index - width] and close_to_background(index - width):
            alpha[index - width] = 0
            queue.append(index - width)
        if index + width < width * height and alpha[index + width] and close_to_background(
            index + width
        ):
            alpha[index + width] = 0
            queue.append(index + width)

    close_transparency_leaks(alpha, width, height)

    # Soften the cut edge while leaving dark details disconnected from the outer canvas intact.
    feather = 24
    for index, current_alpha in enumerate(alpha):
        if current_alpha == 0:
            continue
        x = index % width
        neighbors = []
        if x:
            neighbors.append(index - 1)
        if x + 1 < width:
            neighbors.append(index + 1)
        if index >= width:
            neighbors.append(index - width)
        if index + width < width * height:
            neighbors.append(index + width)
        if not any(alpha[neighbor] == 0 for neighbor in neighbors):
            continue
        offset = index * 3
        distance = sum(
            (rgb[offset + channel] - background[channel]) ** 2 for channel in range(3)
        ) ** 0.5
        if distance < threshold + feather:
            alpha[index] = min(255, max(0, round((distance - threshold) * 255 / feather)))

    if alpha[0] != 0 or alpha[width - 1] != 0 or alpha[(height - 1) * width] != 0:
        raise ValueError("Background removal did not clear the source image corners.")
    return encode_rgba_png(width, height, rgb, alpha), width, height


def create_staging_svg(path: Path, image_path: Path, width: int, height: int) -> None:
    image_uri = "file://" + quote(str(image_path.resolve()))
    svg = (
        f'<svg xmlns="{SVG_NS}" xmlns:xlink="{XLINK_NS}" '
        f'width="{width}" height="{height}" viewBox="0 0 {width} {height}">'
        f'<image x="0" y="0" width="{width}" height="{height}" '
        f'preserveAspectRatio="none" xlink:href="{image_uri}"/>'
        "</svg>"
    )
    path.write_text(svg, encoding="utf-8")


def embed_png_in_svg(svg_path: Path, png_data: bytes, asset: BrandAsset) -> bytes:
    tree = ET.parse(svg_path)
    root = tree.getroot()
    image = root.find(f".//{{{SVG_NS}}}image")
    if image is None:
        raise ValueError("Inkscape output did not contain the mascot image.")

    image.set(f"{{{XLINK_NS}}}href", "data:image/png;base64," + base64.b64encode(png_data).decode("ascii"))
    image.attrib.pop("href", None)
    parent = next((node for node in root.iter() if image in list(node)), None)
    if parent is None:
        raise ValueError("Could not locate the Inkscape image element's parent.")
    position = list(parent).index(image)
    parent.remove(image)
    group = ET.Element(f"{{{SVG_NS}}}g", {"id": f"{asset.output_stem}-artwork"})
    group.append(image)
    parent.insert(position, group)
    title = ET.Element(f"{{{SVG_NS}}}title")
    title.text = asset.title
    root.insert(0, title)
    return ET.tostring(root, encoding="utf-8", xml_declaration=True)


def vectorize_asset(asset: BrandAsset, source: Path, inkscape: str, ffmpeg: str) -> None:
    processed_path = PROCESSED_DIR / f"{asset.output_stem}.svg"
    public_path = PUBLIC_DIR / f"{asset.output_stem}.svg"
    next_public_path = NEXT_PUBLIC_DIR / f"{asset.output_stem}.svg"
    with tempfile.TemporaryDirectory(prefix="teteloso-mascot-") as temporary_directory:
        temporary = Path(temporary_directory)
        decoded_png = temporary / "decoded.png"
        transparent_png = temporary / "transparent.png"
        staging_svg = temporary / "staging.svg"
        exported_svg = temporary / "inkscape-output.svg"

        subprocess.run(
            [
                ffmpeg,
                "-v",
                "error",
                "-y",
                "-i",
                str(source),
                "-frames:v",
                "1",
                "-pix_fmt",
                "rgb24",
                "-update",
                "1",
                str(decoded_png),
            ],
            check=True,
            capture_output=True,
            text=True,
        )
        transparent_data, width, height = remove_edge_background(decoded_png.read_bytes())
        transparent_png.write_bytes(transparent_data)
        create_staging_svg(staging_svg, transparent_png, width, height)

        subprocess.run(
            [
                inkscape,
                str(staging_svg),
                "--export-plain-svg",
                f"--export-filename={exported_svg}",
            ],
            check=True,
            capture_output=True,
            text=True,
        )
        final_svg = embed_png_in_svg(exported_svg, transparent_data, asset)

    processed_path.parent.mkdir(parents=True, exist_ok=True)
    public_path.parent.mkdir(parents=True, exist_ok=True)
    next_public_path.parent.mkdir(parents=True, exist_ok=True)
    processed_path.write_bytes(final_svg)
    shutil.copy2(processed_path, public_path)
    shutil.copy2(processed_path, next_public_path)
    print(f"Created transparent SVG from {source.relative_to(ROOT)}")
    print(f"Processed: {processed_path.relative_to(ROOT)} ({processed_path.stat().st_size} bytes)")
    print(f"Synced: {public_path.relative_to(ROOT)} ({public_path.stat().st_size} bytes)")
    print(f"Synced: {next_public_path.relative_to(ROOT)} ({next_public_path.stat().st_size} bytes)")


def main() -> int:
    inkscape = shutil.which("inkscape")
    ffmpeg = shutil.which("ffmpeg")
    if not inkscape:
        raise RuntimeError("Inkscape CLI was not found in PATH.")
    if not ffmpeg:
        raise RuntimeError("FFmpeg CLI was not found in PATH.")

    assets_and_sources = [(asset, find_source(asset)) for asset in BRAND_ASSETS]
    for asset, source in assets_and_sources:
        vectorize_asset(asset, source, inkscape, ffmpeg)
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (OSError, RuntimeError, ValueError, ET.ParseError, subprocess.CalledProcessError) as error:
        print(f"Vectorization failed: {error}", file=sys.stderr)
        raise SystemExit(1)
