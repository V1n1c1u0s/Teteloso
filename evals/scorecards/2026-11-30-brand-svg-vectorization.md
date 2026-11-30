# Brand SVG Pipeline Scorecard

- **Date:** 2026-11-30
- **Sources:** `brand-mascot-genie-no-flames.jpeg`, `brand-mascot-genie-flames.jpeg`, and `brand-lockup-teteloso.jpeg` from `data/raw/brand/`.
- **Tools:** Inkscape 1.4.4, FFmpeg 9.1, Python 3
- **Result:** Pass — all six processed/public SVG outputs were generated, parsed, non-empty, synchronized by asset, and contain no full-canvas solid background rectangle.
- **Generation:** `python3 infra/brand/vectorize-mascot.py`
- **Validation:** `python3 -m unittest discover -s evals/tests -p 'test_brand_svg.py' -v` — 3 tests passed across all six files.
- **Outputs:** `brand-mascot-genie.svg`, `brand-mascot-genie-flames.svg`, and `brand-lockup-teteloso.svg` in both `data/processed/brand/` and `public/assets/brand/`; each pair is identical.
- **Fallback note:** The installed Inkscape CLI did not provide usable multi-color path tracing. The pipeline embeds transparent RGBA PNG artwork in Inkscape-authored SVGs; these are not editable vector traces. Edge-connected dark background removal preserves interior shading, but fine edges and lockup lettering should be reviewed. Manual node/curve tracing is recommended if true vector paths are required.
- **Visual review:** Rendered the outputs with Inkscape. Review all three against the target dark UI before integration, especially flame edges and the lockup wordmark.
