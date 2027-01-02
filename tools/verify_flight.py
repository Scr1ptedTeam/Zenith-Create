"""Check the merged port against optional local NeoForge sources and unpacked jars.
Run from the repo. No downloads or game installation required.
"""
import argparse
import json
from pathlib import Path
import re
from collections import Counter

ROOT = Path(__file__).resolve().parents[1]
read = lambda file: (ROOT / file).read_text(encoding="utf-8")
FLIGHT = ROOT / "src/flight"
MODULES = ("simulated", "aeronautics", "offroad")


def check_registry():
    tab = json.loads(read("data/physblock_aeronautics/horizon/creative_tab/aeronautics.json"))
    entries = tab["items"]
    assert len(entries) == len(set(entries))
    table = re.findall(r"\| \x60([\w:]+)\x60 ", read("FEATURES.md"))
    assert len(set(table)) == 58 and set(table) <= set(entries), set(table) - set(entries)
    sections = read(FLIGHT / "tab.rs").split("const COLORS")[0]
    assert re.findall(r'"((?:simulated|aeronautics|offroad|minecraft):\w+)"', sections) == entries
    for item in entries:
        ns, name = item.split(":")
        # A registered world fluid supplies its own bucket.
        if item == "aeronautics:levitite_blend_bucket":
            assert "fluids::world(BLEND," in read(FLIGHT / "blend.rs")
        elif ns != "minecraft":
            assert any((ROOT / "data" / ns / "horizon" / kind / f"{name}.json").exists()
                       for kind in ("item", "block")), item
    declared = Counter(re.findall(r"pub\(crate\) fn (\w+)\(", read(FLIGHT / "mod.rs")))
    bound = Counter(re.findall(r"flight::Mod\.(\w+)\(", read("src/lib.rs")))
    assert declared == bound, (declared - bound, bound - declared)
    assert all(v == 1 for v in bound.values())
    print(f"{len(entries)} tab entries, {len(table)} requested, {len(bound)} hooks wired once")


def check_sources(src):
    handle = next(src.rglob("HandleBlockEntity.java")).read_text(encoding="utf-8")
    lever = "\n".join(f.read_text(encoding="utf-8") for f in src.rglob("*ThrottleLever*.java"))
    for name, rust, val in [("MAX_HANDLE_RANGE", "LONGEST", 5.0),
                            ("CONSTRAINT_STIFFNESS", "STIFFNESS", 240.0),
                            ("CONSTRAINT_DAMPING", "DAMPING", 30.0),
                            ("ANGLE_LIMIT", "TILT", 40.0)]:
        is_lever = name == "ANGLE_LIMIT"
        mod = "throttle_lever" if is_lever else "handle"
        assert f"{name} = {val};" in (lever if is_lever else handle)
        assert re.search(fr"const {rust}: f\d+ = {re.escape(str(val))};", read(FLIGHT / f"{mod}.rs"))
    assert all("pitch / 180.0" in s for s in (lever, read(FLIGHT / "throttle_lever.rs")))
    print("NeoForge handle and throttle parameters match")


def check_assets(extracted):
    for ns in MODULES:
        files = next(extracted.rglob(f"assets/{ns}/blockstates"))
        originals = {p.stem for p in files.glob("*.json")}
        native = {p.stem for p in (ROOT / "data" / ns / "horizon/block").glob("*.json")}
        if ns == "aeronautics":
            assert '"aeronautics:levitite_blend"' in read(FLIGHT / "levitite.rs")
            native.add("levitite_blend")
        assert originals and originals <= native, (ns, originals - native)
        print(f"{ns}: {len(originals)} blockstate names covered")


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--sources", type=Path)
    cli.add_argument("--extracted", type=Path)
    args = cli.parse_args()
    check_registry()
    if args.sources:
        check_sources(args.sources)
    if args.extracted:
        check_assets(args.extracted)
