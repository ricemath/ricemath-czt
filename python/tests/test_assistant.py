"""The assistant file ships in the package and equals docs/assistant/functions.json."""

from __future__ import annotations

import importlib.resources
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "python"))

import pyrmathczt


def _check_package_has_assistant_json_equal_to_the_docs() -> None:
    packaged = importlib.resources.files("pyrmathczt").joinpath("assistant.json")
    source = (ROOT / "docs" / "assistant" / "functions.json").read_bytes()
    if packaged.read_bytes() != source or json.loads(source)["library"] != "pyrmathczt":
        sys.exit("assistant.json in the package differs from docs/assistant/functions.json")


def _check_pyproject_lists_assistant_json_as_package_data() -> None:
    text = (ROOT / "python" / "pyproject.toml").read_text()
    if '"assistant.json"' not in text or not callable(pyrmathczt.czt):
        sys.exit("pyproject.toml does not list assistant.json")


if __name__ == "__main__":
    _check_package_has_assistant_json_equal_to_the_docs()
    _check_pyproject_lists_assistant_json_as_package_data()
