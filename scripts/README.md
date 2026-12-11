# Scripts Layout

Primary developer and CI entrypoints remain at `scripts/` root, while supporting acceptance runners, browser suites, reference/oracle generators, and unit tests are organized by role:

- `scripts/` (root entrypoints):
  - `browser-acceptance.mjs`: runs the Playwright browser suite matrix across `scripts/browser/`.
  - `browser-memory.mjs`: measures browser memory consumption against built WASM demos.
  - `build-browser-acceptance.py`: builds the browser acceptance demo/host bundles.
  - `check.ps1`: local verification helper script.
  - `native-memory.ps1`: native memory benchmark helper.
  - `release.py`: workspace release verification and packaging CLI.
- `scripts/browser/`: browser verification suites (`*-browser-acceptance.js/.mjs`, `*-gallery-geometry.js`, `cross-browser-acceptance.mjs`, `piecewise-paint-capture.mjs`, `plot-widgets-browser-acceptance.mjs`).
- `scripts/acceptance/`: standalone host/widget/WASM acceptance and viewport verification scripts (`*-acceptance.mjs`, `acceptance-png.mjs`, `acceptance-viewport.mjs`, custom helpers).
- `scripts/reference/`: reference data generators, frozen fixture verifiers (`--frozen` / `--check`), oracle scripts, and `regenerate-reference-provenance.mjs`.
- `scripts/tests/`: Python unit tests (`test_release.py`) verifying script helpers.
