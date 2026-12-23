"""Check that java/pom.xml is well formed, has the fields of Maven Central and has the version of Cargo.toml."""
import re
import sys
import xml.etree.ElementTree as ET

NS = "{http://maven.apache.org/POM/4.0.0}"


def main(root):
    pom = ET.parse(f"{root}/java/pom.xml").getroot()

    def text(path):
        node = pom.find("/".join(NS + part for part in path.split("/")))
        return None if node is None else (node.text or "").strip()

    with open(f"{root}/Cargo.toml", encoding="utf-8") as handle:
        cargo = handle.read()
    found = re.search(r'^version = "([^"]*)"', cargo, re.MULTILINE)
    assert found, "Cargo.toml has no version"
    version = found.group(1)
    expect = {
        "groupId": "com.ricemath",
        "artifactId": "ricemath-czt",
        "version": version,
        "url": "https://ricemath.com",
    }
    for key, value in expect.items():
        assert text(key) == value, f"pom {key}: {text(key)!r}, expected {value!r}"
    for key in ("name", "description", "scm/url", "scm/connection", "developers/developer/name"):
        assert text(key), f"pom has no {key}"
    names = [(node.text or "") for node in pom.findall(f"{NS}licenses/{NS}license/{NS}name")]
    assert len(names) == 2 and any("MIT" in n for n in names) and any("Apache" in n for n in names), names
    assert pom.find(f"{NS}dependencies") is None, "pom must have no dependency"
    plugins = {node.text for node in pom.iter(f"{NS}artifactId")}
    assert {"maven-source-plugin", "maven-javadoc-plugin"} <= plugins, "source and javadoc jars"
    print(f"pom.xml ok, version {version}")


main(sys.argv[1])
