"""Check that selective PR runs retain coverage for shared browser inputs."""

from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from ci_browser_scope import FULL, browser_scopes


class BrowserScopeTests(unittest.TestCase):
    def test_documentation_only(self):
        self.assertEqual(browser_scopes(["README.md", "docs/funnel-motion.md"]), set())

    def test_standalone_drivers_and_showcase_combine(self):
        self.assertEqual(browser_scopes([
            "site/explorer-acceptance.mjs",
            "scripts/acceptance/funnel-motion-acceptance.mjs",
            "scripts/acceptance/tree-ui-errors-acceptance.mjs",
        ]), {"site", "extensions", "tree"})
        self.assertEqual(browser_scopes([
            "scripts/acceptance/funnel-widgets-acceptance.mjs",
        ]), {"widgets"})

    def test_shared_or_unknown_inputs_require_all_suites(self):
        for path in (
            "src/browser/funnel.rs", "examples/browser-host/src/lib.rs", "package-lock.json",
            "scripts/acceptance/acceptance-png.mjs", "scripts/reference/funnel-motion-oracle.mjs",
            "tests/fixtures/funnel-motion/shape-generators.mjs", ".github/workflows/ci.yml",
            "scripts/acceptance/new-driver-acceptance.mjs",
        ):
            with self.subTest(path=path):
                self.assertEqual(browser_scopes(["site/index.html", path]), FULL)
        self.assertEqual(browser_scopes(None), FULL)


if __name__ == "__main__":
    unittest.main()
