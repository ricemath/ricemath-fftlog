"""Check that the package carries assistant.json and that it equals docs/assistant/functions.json."""

from __future__ import annotations

import importlib.resources
import json
import unittest
from pathlib import Path

DOCS = Path(__file__).resolve().parents[2] / "docs" / "assistant" / "functions.json"


class AssistantData(unittest.TestCase):
    def test_package_has_assistant_json(self) -> None:
        """Given the package, assistant.json opens and lists functions."""
        text = importlib.resources.files("pyrmathfftlog").joinpath("assistant.json").read_text(encoding="utf-8")
        self.assertEqual(json.loads(text)["library"], "pyrmathfftlog")

    def test_package_copy_equals_docs(self) -> None:
        """Given the source tree, the package copy equals the document file."""
        if not DOCS.is_file():
            self.skipTest("installed package: no docs folder")
        package = importlib.resources.files("pyrmathfftlog").joinpath("assistant.json")
        self.assertEqual(package.read_bytes(), DOCS.read_bytes())


if __name__ == "__main__":
    unittest.TextTestRunner().run(unittest.defaultTestLoader.loadTestsFromTestCase(AssistantData))
