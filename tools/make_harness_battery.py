#!/usr/bin/env python3
"""Build the harness-only copy of this port for the charging-port proof leg.

Upstream Extreme Reactors ships no FE item, and Horizon answers the
`horizon:item_energy` capability per item id from the mod that owns the item,
so a game built from the shipped package alone has nothing for a charging
port to charge. The in-game proof of the exact variant rates therefore runs
on a harness copy that differs from the shipped package in exactly two ways:

1. `src/lib.rs` gains one `registrar.item_capability(&ITEM_ENERGY,
   "bigreactors:test_battery", ...)` registration (capacity 600,000 FE,
   per-call insert/extract 1,000,000), and
2. the content gains the `bigreactors:test_battery` item (stick template,
   stack 1, harness lang name).

Nothing else changes: the charging tick, shell scan, container and status
code under test are the shipped bytes. The shipped package carries neither
the item nor the registration (see `notes.md`, charging-ports section).

    python3 tools/make_harness_battery.py <target-dir>

The target holds a full port copy the launcher can `native-build`.
"""
import pathlib
import shutil
import sys

PORT = pathlib.Path(__file__).resolve().parents[1]

SKIP = {"target", ".horizon", "__pycache__"}
ANCHOR = "        r.block_container(&r_charge_port, charging_container());"
REGISTRATION = ANCHOR + """
        // HARNESS-ONLY (tools/make_harness_battery.py): the battery item the
        // charging-port proof leg charges. The shipped package registers no
        // item capability: upstream ships no FE item for it to answer for.
        r.item_capability(&ITEM_ENERGY, "bigreactors:test_battery", |_, place| {
            Some(Box::new(ItemComponentEnergy::new(
                place.clone(),
                ComponentId::new("bigreactors:test_charge")
                    .expect("a namespaced component id"),
                600_000,
                1_000_000,
                1_000_000,
            )) as Box<dyn EnergyHandler>)
        });"""

ITEM_JSON = """{
  "template": "minecraft:stick",
  "max_stack_size": 1
}
"""

ITEM_DEF_JSON = """{
  "model": {
    "type": "minecraft:model",
    "model": "minecraft:item/stick"
  }
}
"""


def main() -> int:
    if len(sys.argv) != 2:
        print("usage: make_harness_battery.py <target-dir>", file=sys.stderr)
        return 2
    target = pathlib.Path(sys.argv[1])
    if target.exists():
        shutil.rmtree(target)
    shutil.copytree(
        PORT,
        target,
        ignore=shutil.ignore_patterns(
            *SKIP, "*.hmod", "Cargo.lock", "Cargo.lock.*"
        ),
    )
    lib = target / "src" / "lib.rs"
    text = lib.read_text()
    if ANCHOR not in text:
        print(f"anchor not found in {lib}", file=sys.stderr)
        return 1
    lib.write_text(text.replace(ANCHOR, REGISTRATION, 1))
    (target / "data/bigreactors/horizon/item/test_battery.json").write_text(ITEM_JSON)
    (target / "assets/bigreactors/items/test_battery.json").write_text(ITEM_DEF_JSON)
    lang = target / "assets/bigreactors/lang/en_us.json"
    lang_text = lang.read_text()
    lang.write_text(
        lang_text.replace(
            '"itemGroup.bigreactors": "Extreme Reactors",',
            '"item.bigreactors.test_battery": "Test Battery (harness)",\n'
            '  "itemGroup.bigreactors": "Extreme Reactors",',
            1,
        )
    )
    print(f"harness port copy written to {target}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
