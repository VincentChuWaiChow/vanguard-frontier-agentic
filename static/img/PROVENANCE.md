# Image provenance

Images in this directory are committed site assets for the Jekyll documentation
site. They are not part of the npm package (`static/` is not in `package.json`
`files`).

| File | Source | Notes |
|------|--------|-------|
| `hero.webp`, `hero-small.webp` | Generated with Higgsfield (GPT Image 2.6), 2026-11-30 | Home hero key visual; resized from 2688x1152 |
| `og-card.jpg` | Generated with Higgsfield (GPT Image 2.6), 2026-11-30 | Social card, cropped and resized to 1200x630 |
| `pillar-cloud.webp`, `pillar-zero-trust.webp`, `pillar-compliance.webp` | Generated with Higgsfield (GPT Image 2.6), 2026-11-30 | Home page pillar illustrations; resized to 800x603 |
| `favicon.svg` | Hand-written SVG | Brand mark (shield and chevron) |
| `desktop/*.png` | Drawn by `native_smoke --scenario screenshots` (`tools/vfa-desktop/tests/native_smoke.rs`), Windows 11 at 150% scale, 2026-12-21 | VFA Desktop screenshots from GPUI's in-process renderer; the checkout path is masked; 1280x800 views downscaled to 1600x1000, the narrow view 960x600. Regenerate with that scenario, never by hand |

All generated images are abstract renders with no people, logos or third-party
marks. To replace one, keep the same file name and dimensions so the layouts and
the hero alignment in `_frontend/hero.js` (`IMG` constants) stay correct.
