"""The assistant file ships in the package and equals docs/assistant/functions.json."""

from __future__ import annotations

import importlib.resources
import json
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "python"))

import pyrmathczt


class AssistantFile(unittest.TestCase):
    def test_package_has_assistant_json_equal_to_the_docs(self) -> None:
        packaged = importlib.resources.files("pyrmathczt").joinpath("assistant.json")
        source = (ROOT / "docs" / "assistant" / "functions.json").read_bytes()
        self.assertEqual(packaged.read_bytes(), source)
        self.assertEqual(json.loads(source)["library"], "pyrmathczt")

    def test_pyproject_lists_assistant_json_as_package_data(self) -> None:
        self.assertIn('"assistant.json"', (ROOT / "python" / "pyproject.toml").read_text())
        self.assertTrue(callable(pyrmathczt.czt))


if __name__ == "__main__":
    unittest.main()
