"""Choose PR browser jobs. An unclassified input requires full coverage."""

import json
import os
import re
import subprocess
import sys


HOST = {"gallery", "widgets", "tree", "extensions"}
FULL = HOST | {"site"}
# These are standalone drivers. Shared helpers, fixtures and Rust sources fall
# through to FULL, including dependencies common to the host and the showcase.
DRIVERS = {
    "gallery": {
        "bump-endpoint-labels", "bullet-custom", "calendar-year-legend",
        "geo-usa-maps", "geo-usa-primitives", "geo-usa-streams",
        "network-link-custom", "raster-chart-bindings", "swarm-custom", "waffle-custom",
    },
    "widgets": {
        "bar-widgets", "bullet-widgets", "bump-widgets", "funnel-widgets", "geo-usa-host",
        "heatmap-widgets", "hierarchy-widgets", "network-link-widgets", "network-widgets",
        "ordered-widgets", "piecewise-repeated-host", "piecewise-repeated-wasm",
        "scatter-widgets", "stream-functions", "stream-widgets", "swarm-widgets",
        "tree-activity", "tree-functions", "tree-widgets", "viewport-capture",
        "waffle-regions", "waffle-widgets", "widget-composition", "widget-source-values",
    },
    "tree": {
        "scene-label-affine", "tree-canvas-native", "tree-canvas-owner", "tree-canvas-taint",
        "tree-canvas-widgets", "tree-canvas-widgets-late-dom", "tree-events",
        "tree-input-lifecycle", "tree-label-components", "tree-link-tooltip",
        "tree-svg-layers", "tree-tooltip", "tree-ui-errors",
    },
    "extensions": {
        "data-controls", "funnel-annotations", "funnel-data", "funnel-dormant",
        "funnel-interactions", "funnel-motion", "funnel-svg-layers", "tree-motion",
        "tree-motion-extras", "waffle-functions", "waffle-svg-layers",
    },
}
DRIVER_SCOPES = {
    f"scripts/acceptance/{driver}-acceptance.mjs": scope
    for scope, drivers in DRIVERS.items()
    for driver in drivers
}


def browser_scopes(paths):
    if paths is None:
        return FULL
    scopes = set()
    for path in paths:
        if path.startswith("site/"):
            scopes.add("site")
        elif path in {"README.md", "README.zh-CN.md", "CHANGELOG.md"} or (
            path.startswith("docs/") and path.endswith(".md")
        ):
            continue
        elif path == "scripts/browser-acceptance.mjs":
            scopes.add("gallery")
        elif path in DRIVER_SCOPES:
            scopes.add(DRIVER_SCOPES[path])
        else:
            return FULL
    return scopes


def changed_paths(base):
    if not re.fullmatch(r"[0-9a-f]{40}", base):
        return None
    # Disable rename detection so both the removed and added paths contribute.
    diff = subprocess.run(
        ["git", "diff", "--name-only", "--no-renames", "-z", base, "HEAD", "--"],
        capture_output=True, check=False,
    )
    if diff.returncode:
        print("Cannot compare the PR base. Running all browser jobs.", file=sys.stderr)
        return None
    return [os.fsdecode(path) for path in diff.stdout.split(b"\0") if path]


if __name__ == "__main__":
    scopes = browser_scopes(changed_paths(sys.argv[1]))
    print(f"Browser scopes: {', '.join(sorted(scopes)) or 'none'}")
    with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as output:
        print(f"browser_scopes={json.dumps(sorted(scopes))}", file=output)
        print(f"browser_host={str(bool(scopes & HOST)).lower()}", file=output)
