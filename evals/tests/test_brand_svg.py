"""Validation for single-source and synced brand SVG files."""

import unittest
import xml.etree.ElementTree as ET
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
SVG_NAMES = (
    "brand-mascot-genie.svg",
    "brand-mascot-genie-flames.svg",
    "brand-lockup-teteloso.svg",
)
CANONICAL_DIR = ROOT / "public" / "assets" / "brand"
SYNCED_DIR = ROOT / "src" / "public" / "assets" / "brand"
SVG_PATHS = tuple(CANONICAL_DIR / name for name in SVG_NAMES)
SVG_NS = "http://www.w3.org/2000/svg"


def numeric_length(value: str | None) -> float | None:
    if value is None:
        return None
    number = value.strip().lower().removesuffix("px")
    try:
        return float(number)
    except ValueError:
        return None


class BrandSvgTests(unittest.TestCase):
    def test_all_brand_svg_assets_exist_and_are_non_empty(self) -> None:
        for path in SVG_PATHS:
            with self.subTest(path=path.relative_to(ROOT)):
                self.assertTrue(path.is_file(), f"Missing canonical SVG asset: {path}")
                self.assertGreater(path.stat().st_size, 0, f"Empty SVG asset: {path}")

    def test_synced_runtime_assets_match_canonical_source_when_present(self) -> None:
        if not SYNCED_DIR.is_dir():
            return
        for name in SVG_NAMES:
            canonical = CANONICAL_DIR / name
            synced = SYNCED_DIR / name
            if synced.is_file():
                with self.subTest(asset=name):
                    self.assertEqual(
                        canonical.read_bytes(),
                        synced.read_bytes(),
                        f"Synced asset {synced} drifted from canonical {canonical}",
                    )

    def test_all_assets_parse_as_svg_xml(self) -> None:
        for path in SVG_PATHS:
            with self.subTest(path=path.relative_to(ROOT)):
                root = ET.parse(path).getroot()
                self.assertEqual(root.tag, f"{{{SVG_NS}}}svg")
                artwork_nodes = (f"{{{SVG_NS}}}path", f"{{{SVG_NS}}}g")
                self.assertTrue(
                    any(node.tag in artwork_nodes for node in root.iter()),
                    f"No vector or grouped artwork found in {path}",
                )

    def test_no_asset_contains_a_full_canvas_solid_rectangle(self) -> None:
        for path in SVG_PATHS:
            with self.subTest(path=path.relative_to(ROOT)):
                root = ET.parse(path).getroot()
                view_box = root.get("viewBox", "").replace(",", " ").split()
                if len(view_box) == 4:
                    canvas_x, canvas_y, canvas_width, canvas_height = map(float, view_box)
                else:
                    canvas_x = canvas_y = 0.0
                    canvas_width = numeric_length(root.get("width"))
                    canvas_height = numeric_length(root.get("height"))
                self.assertIsNotNone(canvas_width, "SVG canvas width is not measurable")
                self.assertIsNotNone(canvas_height, "SVG canvas height is not measurable")

                for rectangle in root.iter(f"{{{SVG_NS}}}rect"):
                    style = rectangle.get("style", "")
                    fill = rectangle.get("fill")
                    for declaration in style.split(";"):
                        if ":" in declaration:
                            key, value = declaration.split(":", 1)
                            if key.strip() == "fill":
                                fill = value.strip()
                    opacity = float(rectangle.get("opacity", "1"))
                    fill_opacity = float(rectangle.get("fill-opacity", "1"))
                    x = numeric_length(rectangle.get("x")) or 0.0
                    y = numeric_length(rectangle.get("y")) or 0.0
                    width = numeric_length(rectangle.get("width"))
                    height = numeric_length(rectangle.get("height"))

                    covers_canvas = (
                        width is not None
                        and height is not None
                        and x <= canvas_x
                        and y <= canvas_y
                        and x + width >= canvas_x + canvas_width
                        and y + height >= canvas_y + canvas_height
                    )
                    solid_fill = fill not in (None, "none", "transparent", "url(#none)")
                    self.assertFalse(
                        covers_canvas and solid_fill and opacity > 0 and fill_opacity > 0,
                        f"Full-canvas solid rectangle found in {path}",
                    )


if __name__ == "__main__":
    unittest.main()
