#!/usr/bin/env python3
"""Craft every shaped recipe the package carries, in a real crafting table.

Called by `tools/e2e.sh` with the open game's control socket. The harness's
crafting table exposes the 3x3 grid as slots 100-108 (row-major) and the result
as 200 (`ctl screen`). For each recipe this:

1. resets the table and clears the inventory;
2. gives exactly the pattern's ingredients;
3. places them with right-clicks (one item per slot);
4. asserts the result's **id and count**;
5. shift-clicks the result into the inventory and asserts it arrived;
6. asserts the grid is empty and the distinctive ingredient was consumed.

Two deliberately wrong patterns must leave the result empty. Exits 1 on the
first mismatch, printing the observed result.

    python3 tools/craft_check.py SOCK CTL X Y Z
"""
import json
import os
import subprocess
import sys

# The crafting table's grid, row-major, and its result.
GRID = {
    "tl": 100, "tm": 101, "tr": 102,
    "ml": 103, "mm": 104, "mr": 105,
    "bl": 106, "bm": 107, "br": 108,
}
RESULT = 200


def main():
    sock, ctl, x, y, z = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4], sys.argv[5]

    def run(*args):
        out = subprocess.run([ctl, "--socket", sock, *args], text=True, capture_output=True)
        try:
            return json.loads(out.stdout)
        except json.JSONDecodeError:
            raise SystemExit(f"ctl {' '.join(args)}: {out.stdout}{out.stderr}")

    def wait(ticks=4):
        run("wait", str(ticks))

    def slots():
        screen = run("screen")
        if "slots" not in screen:
            raise SystemExit(f"no menu is open: {screen}")
        return screen["slots"]

    def find(item):
        for slot in slots():
            if slot.get("item") == item:
                return slot["slot"]
        raise SystemExit(f"missing ingredient {item} in the inventory")

    def result():
        stack = [s for s in slots() if s["slot"] == RESULT]
        if not stack or not stack[0].get("item"):
            return None
        return stack[0]

    def grid_is_empty():
        return all(not s.get("item") for s in slots() if 100 <= s["slot"] <= 108)

    def count(item):
        return run("inventory").get("counts", {}).get(item, 0)

    def place(item, targets):
        # One pickup per target: a max-stack-1 ingredient (a casing) cannot fill
        # four slots from one held stack, while a stack of four can.
        for target in targets:
            slot = find(item)
            run("click-slot", str(slot))
            wait(1)
            run("click-slot", str(target), "right")
            wait(1)
            run("click-slot", str(slot))
            wait(1)

    def setup(ingredients):
        try:
            run("close")
        except SystemExit:
            pass
        wait(4)
        # Replace the table so its block entity, and therefore the grid, is fresh.
        run("setblock", x, y, z, "minecraft:air")
        run("setblock", x, y, z, "minecraft:crafting_table")
        wait(2)
        run("command", f"tp @s {float(x) - 0.5} {y} {float(z) + 0.5}")
        wait(3)
        run("command", "clear @s")
        for item, n in ingredients:
            run("give", item, str(n))
        wait(3)
        run("interact", x, y, z)
        wait(5)

    failures = []

    def check(label, ingredients, placements, want_item, want_count, consumed_item, remainder=None):
        setup(ingredients)
        for item, targets in placements:
            place(item, targets)
        got = result()
        print(f"{label} -> {json.dumps(got)}")
        if not got or got.get("item") != want_item or got.get("count") != want_count:
            grid = [s for s in slots() if 100 <= s["slot"] <= 108]
            print(f"  grid: {json.dumps(grid)}")
            failures.append(f"{label}: expected {want_count} {want_item}, got {got}")
            return
        run("click-slot", str(RESULT), "shift")
        wait(4)
        made = count(want_item)
        if made < want_count:
            failures.append(f"{label}: the crafted stack reached the inventory as {made}")
        if remainder is None:
            if not grid_is_empty():
                failures.append(f"{label}: the grid still holds ingredients after the craft")
        else:
            grid = [s for s in slots() if 100 <= s["slot"] <= 108 and s.get("item")]
            if not grid or any(s.get("item") != remainder for s in grid):
                failures.append(
                    f"{label}: expected only {remainder} remainder(s) in the grid, got {grid}"
                )
        left = count(consumed_item)
        if left != 0:
            failures.append(f"{label}: {consumed_item} was not consumed ({left} left)")

    def empty_control(label, ingredients, placements):
        setup(ingredients)
        for item, targets in placements:
            place(item, targets)
        got = result()
        print(f"{label} -> {json.dumps(got)}")
        if got is not None:
            failures.append(f"{label}: the control crafted {got['item']} x{got['count']}")

    def every(*slots):
        return list(slots)

    # --- the reactor's six -------------------------------------------------
    check(
        "reactor casing: 4 iron + 4 graphite + 1 sand",
        [("minecraft:iron_ingot", 4), ("bigreactors:graphite_ingot", 4), ("minecraft:sand", 1)],
        [
            ("minecraft:iron_ingot", every(100, 102, 106, 108)),
            ("bigreactors:graphite_ingot", every(101, 103, 105, 107)),
            ("minecraft:sand", every(104)),
        ],
        "bigreactors:basic_reactorcasing", 1, "minecraft:iron_ingot",
    )
    check(
        "reactor controller: 4 casings + comparator + 2 yellorium + diamond + redstone",
        [
            ("bigreactors:basic_reactorcasing", 4),
            ("minecraft:comparator", 1),
            ("bigreactors:yellorium_ingot", 2),
            ("minecraft:diamond", 1),
            ("minecraft:redstone", 1),
        ],
        [
            ("bigreactors:basic_reactorcasing", every(100, 102, 106, 108)),
            ("minecraft:comparator", every(101)),
            ("bigreactors:yellorium_ingot", every(103, 105)),
            ("minecraft:diamond", every(104)),
            ("minecraft:redstone", every(107)),
        ],
        "bigreactors:basic_reactorcontroller", 1, "bigreactors:basic_reactorcasing",
    )
    check(
        "reactor control rod: 4 casings + redstone + 2 iron + piston + graphite",
        [
            ("bigreactors:basic_reactorcasing", 4),
            ("minecraft:redstone", 1),
            ("minecraft:iron_ingot", 2),
            ("minecraft:piston", 1),
            ("bigreactors:graphite_ingot", 1),
        ],
        [
            ("bigreactors:basic_reactorcasing", every(100, 102, 106, 108)),
            ("minecraft:redstone", every(101)),
            ("minecraft:iron_ingot", every(103, 105)),
            ("minecraft:piston", every(104)),
            ("bigreactors:graphite_ingot", every(107)),
        ],
        "bigreactors:basic_reactorcontrolrod", 1, "bigreactors:basic_reactorcasing",
    )
    check(
        "reactor fuel rod: 4 iron + 2 graphite + 2 glass + yellorium",
        [
            ("minecraft:iron_ingot", 4),
            ("bigreactors:graphite_ingot", 2),
            ("minecraft:glass", 2),
            ("bigreactors:yellorium_ingot", 1),
        ],
        [
            ("minecraft:iron_ingot", every(100, 102, 106, 108)),
            ("bigreactors:graphite_ingot", every(101, 107)),
            ("minecraft:glass", every(103, 105)),
            ("bigreactors:yellorium_ingot", every(104)),
        ],
        "bigreactors:basic_reactorfuelrod", 1, "bigreactors:yellorium_ingot",
    )
    check(
        "reactor solid access port: 4 casings + hopper + 2 iron + chest + piston",
        [
            ("bigreactors:basic_reactorcasing", 4),
            ("minecraft:hopper", 1),
            ("minecraft:iron_ingot", 2),
            ("minecraft:chest", 1),
            ("minecraft:piston", 1),
        ],
        [
            ("bigreactors:basic_reactorcasing", every(100, 102, 106, 108)),
            ("minecraft:hopper", every(101)),
            ("minecraft:iron_ingot", every(103, 105)),
            ("minecraft:chest", every(104)),
            ("minecraft:piston", every(107)),
        ],
        "bigreactors:basic_reactorsolidaccessport", 1, "bigreactors:basic_reactorcasing",
    )
    check(
        "reactor active tap: 4 casings + 4 redstone blocks + redstone",
        [
            ("bigreactors:basic_reactorcasing", 4),
            ("minecraft:redstone_block", 4),
            ("minecraft:redstone", 1),
        ],
        [
            ("bigreactors:basic_reactorcasing", every(100, 102, 106, 108)),
            ("minecraft:redstone_block", every(101, 103, 105, 107)),
            ("minecraft:redstone", every(104)),
        ],
        "bigreactors:basic_reactorpowertapfe_active", 1, "bigreactors:basic_reactorcasing",
    )

    # --- the energizer's three --------------------------------------------
    check(
        "energizer casing: 6 iron + 2 redstone blocks + gold block",
        [("minecraft:iron_ingot", 6), ("minecraft:redstone_block", 2), ("minecraft:gold_block", 1)],
        [
            ("minecraft:iron_ingot", every(100, 102, 103, 105, 106, 108)),
            ("minecraft:redstone_block", every(101, 107)),
            ("minecraft:gold_block", every(104)),
        ],
        "bigreactors:energizercasing", 1, "minecraft:iron_ingot",
    )
    check(
        "energizer controller: 4 casings + comparator + 2 glowstone + torch + gold",
        [
            ("bigreactors:energizercasing", 4),
            ("minecraft:comparator", 1),
            ("minecraft:glowstone", 2),
            ("minecraft:redstone_torch", 1),
            ("minecraft:gold_ingot", 1),
        ],
        [
            ("bigreactors:energizercasing", every(100, 102, 106, 108)),
            ("minecraft:comparator", every(101)),
            ("minecraft:glowstone", every(103, 105)),
            ("minecraft:redstone_torch", every(104)),
            ("minecraft:gold_ingot", every(107)),
        ],
        "bigreactors:energizercontroller", 1, "bigreactors:energizercasing",
    )
    check(
        "energizer power port: 4 casings + 2 iron + 2 glowstone dust + redstone block",
        [
            ("bigreactors:energizercasing", 4),
            ("minecraft:iron_ingot", 2),
            ("minecraft:glowstone_dust", 2),
            ("minecraft:redstone_block", 1),
        ],
        [
            ("bigreactors:energizercasing", every(100, 102, 106, 108)),
            ("minecraft:iron_ingot", every(101, 107)),
            ("minecraft:glowstone_dust", every(103, 105)),
            ("minecraft:redstone_block", every(104)),
        ],
        "bigreactors:energizerpowerport_fe", 1, "minecraft:redstone_block",
    )

    # --- the reinforced variant's two carried (steel-free) recipes ----------
    check(
        "reinforced reactor controller: 4 reinforced casings + comparator + 2 yellorium + diamond block + redstone",
        [
            ("bigreactors:reinforced_reactorcasing", 4),
            ("minecraft:comparator", 1),
            ("bigreactors:yellorium_ingot", 2),
            ("minecraft:diamond_block", 1),
            ("minecraft:redstone", 1),
        ],
        [
            ("bigreactors:reinforced_reactorcasing", every(100, 102, 106, 108)),
            ("minecraft:comparator", every(101)),
            ("bigreactors:yellorium_ingot", every(103, 105)),
            ("minecraft:diamond_block", every(104)),
            ("minecraft:redstone", every(107)),
        ],
        "bigreactors:reinforced_reactorcontroller", 1, "bigreactors:reinforced_reactorcasing",
    )
    check(
        "reinforced reactor active tap: 4 reinforced casings + 4 redstone blocks + redstone",
        [
            ("bigreactors:reinforced_reactorcasing", 4),
            ("minecraft:redstone_block", 4),
            ("minecraft:redstone", 1),
        ],
        [
            ("bigreactors:reinforced_reactorcasing", every(100, 102, 106, 108)),
            ("minecraft:redstone_block", every(101, 103, 105, 107)),
            ("minecraft:redstone", every(104)),
        ],
        "bigreactors:reinforced_reactorpowertapfe_active", 1, "bigreactors:reinforced_reactorcasing",
    )

    # --- the reactor glass (0.2.11): shaped GCG and the shapeless recycle --
    check(
        "basic reactor glass: 2 glass + 1 basic casing",
        [("minecraft:glass", 2), ("bigreactors:basic_reactorcasing", 1)],
        [
            ("minecraft:glass", every(100, 102)),
            ("bigreactors:basic_reactorcasing", every(101)),
        ],
        "bigreactors:basic_reactorglass", 1, "bigreactors:basic_reactorcasing",
    )
    check(
        "reinforced reactor glass: 2 glass + 1 reinforced casing",
        [("minecraft:glass", 2), ("bigreactors:reinforced_reactorcasing", 1)],
        [
            ("minecraft:glass", every(100, 102)),
            ("bigreactors:reinforced_reactorcasing", every(101)),
        ],
        "bigreactors:reinforced_reactorglass", 1, "bigreactors:reinforced_reactorcasing",
    )
    check(
        "basic glass recycles to a casing",
        [("bigreactors:basic_reactorglass", 1)],
        [
            ("bigreactors:basic_reactorglass", every(104)),
        ],
        "bigreactors:basic_reactorcasing", 1, "bigreactors:basic_reactorglass",
    )
    check(
        "reinforced glass recycles to a reinforced casing",
        [("bigreactors:reinforced_reactorglass", 1)],
        [
            ("bigreactors:reinforced_reactorglass", every(104)),
        ],
        "bigreactors:reinforced_reactorcasing", 1, "bigreactors:reinforced_reactorglass",
    )

    # --- the charging ports (0.2.12): shaped 212/GTG/212 ------------------
    check(
        "basic reactor charging port: lapis, redstone, glass and the basic tap",
        [("minecraft:lapis_lazuli", 2), ("minecraft:redstone", 4),
         ("minecraft:glass", 2), ("bigreactors:basic_reactorpowertapfe_active", 1)],
        [
            ("minecraft:redstone", every(100, 102, 106, 108)),
            ("minecraft:lapis_lazuli", every(101, 107)),
            ("minecraft:glass", every(103, 105)),
            ("bigreactors:basic_reactorpowertapfe_active", every(104)),
        ],
        "bigreactors:basic_reactorchargingportfe", 1, "bigreactors:basic_reactorpowertapfe_active",
    )
    check(
        "reinforced reactor charging port: lapis block, redstone block, glass and the reinforced tap",
        [("minecraft:lapis_block", 2), ("minecraft:redstone_block", 4),
         ("minecraft:glass", 2), ("bigreactors:reinforced_reactorpowertapfe_active", 1)],
        [
            ("minecraft:redstone_block", every(100, 102, 106, 108)),
            ("minecraft:lapis_block", every(101, 107)),
            ("minecraft:glass", every(103, 105)),
            ("bigreactors:reinforced_reactorpowertapfe_active", every(104)),
        ],
        "bigreactors:reinforced_reactorchargingportfe", 1, "bigreactors:reinforced_reactorpowertapfe_active",
    )

    # --- the energizer charging port (0.2.13): shaped C2C/313/C2C ----------
    check(
        "energizer charging port: 4 casings + 2 iron + 2 redstone blocks + lapis block",
        [
            ("bigreactors:energizercasing", 4),
            ("minecraft:iron_ingot", 2),
            ("minecraft:redstone_block", 2),
            ("minecraft:lapis_block", 1),
        ],
        [
            ("bigreactors:energizercasing", every(100, 102, 106, 108)),
            ("minecraft:iron_ingot", every(101, 107)),
            ("minecraft:redstone_block", every(103, 105)),
            ("minecraft:lapis_block", every(104)),
        ],
        "bigreactors:energizerchargingport_fe", 1, "minecraft:lapis_block",
    )

    # --- the graphite storage block (0.2.15): both shapeless directions ---
    check(
        "graphite storage: 9 graphite ingots make one graphite block",
        [("bigreactors:graphite_ingot", 9)],
        [
            ("bigreactors:graphite_ingot", every(100, 101, 102, 103, 104, 105, 106, 107, 108)),
        ],
        "bigreactors:graphite_block", 1, "bigreactors:graphite_ingot",
    )
    check(
        "graphite storage unpacks: one graphite block makes 9 graphite ingots",
        [("bigreactors:graphite_block", 1)],
        [
            ("bigreactors:graphite_block", every(104)),
        ],
        "bigreactors:graphite_ingot", 9, "bigreactors:graphite_block",
    )

    # --- the cyanite storage block (0.2.17): both shapeless directions -----
    # SELFTEST=cyanite flips the compression expectation to a graphite block,
    # so the real cyanite_block in result slot 200 fails it by name.
    cyanite_want = "bigreactors:cyanite_block"
    if os.environ.get("SELFTEST") == "cyanite":
        print("SELFTEST: expecting 9 cyanite ingots to make one graphite block (selftest: must fail)")
        cyanite_want = "bigreactors:graphite_block"
    check(
        "cyanite storage: 9 cyanite ingots make one cyanite block",
        [("bigreactors:cyanite_ingot", 9)],
        [
            ("bigreactors:cyanite_ingot", every(100, 101, 102, 103, 104, 105, 106, 107, 108)),
        ],
        cyanite_want, 1, "bigreactors:cyanite_ingot",
    )
    check(
        "cyanite storage unpacks: one cyanite block makes 9 cyanite ingots",
        [("bigreactors:cyanite_block", 1)],
        [
            ("bigreactors:cyanite_block", every(104)),
        ],
        "bigreactors:cyanite_ingot", 9, "bigreactors:cyanite_block",
    )

    # --- the yellorium storage block (0.2.18): both shapeless directions ---
    # SELFTEST=yellorium flips the compression expectation to a graphite block,
    # so the real yellorium_block in result slot 200 fails it by name.
    yellorium_want = "bigreactors:yellorium_block"
    if os.environ.get("SELFTEST") == "yellorium":
        print("SELFTEST: expecting 9 yellorium ingots to make one graphite block (selftest: must fail)")
        yellorium_want = "bigreactors:graphite_block"
    check(
        "yellorium storage: 9 yellorium ingots make one yellorium block",
        [("bigreactors:yellorium_ingot", 9)],
        [
            ("bigreactors:yellorium_ingot", every(100, 101, 102, 103, 104, 105, 106, 107, 108)),
        ],
        yellorium_want, 1, "bigreactors:yellorium_ingot",
    )
    check(
        "yellorium storage unpacks: one yellorium block makes 9 yellorium ingots",
        [("bigreactors:yellorium_block", 1)],
        [
            ("bigreactors:yellorium_block", every(104)),
        ],
        "bigreactors:yellorium_ingot", 9, "bigreactors:yellorium_block",
    )

    # --- the raw yellorium family (0.2.19): both shapeless directions -----
    # SELFTEST=raw flips the compression expectation to a graphite block, so
    # the real raw_yellorium_block in result slot 200 fails it by name.
    raw_want = "bigreactors:raw_yellorium_block"
    if os.environ.get("SELFTEST") == "raw":
        print("SELFTEST: expecting 9 raw yellorium to make one graphite block (selftest: must fail)")
        raw_want = "bigreactors:graphite_block"
    check(
        "raw yellorium storage: 9 raw yellorium make one raw yellorium block",
        [("bigreactors:raw_yellorium", 9)],
        [
            ("bigreactors:raw_yellorium", every(100, 101, 102, 103, 104, 105, 106, 107, 108)),
        ],
        raw_want, 1, "bigreactors:raw_yellorium",
    )
    check(
        "raw yellorium storage unpacks: one raw block makes 9 raw yellorium",
        [("bigreactors:raw_yellorium_block", 1)],
        [
            ("bigreactors:raw_yellorium_block", every(104)),
        ],
        "bigreactors:raw_yellorium", 9, "bigreactors:raw_yellorium_block",
    )

    # --- the blutonium storage pair (0.2.20): both shapeless directions ---
    # SELFTEST=blutonium flips the compression expectation to a graphite
    # block, so the real blutonium_block in result slot 200 fails it by name.
    blutonium_want = "bigreactors:blutonium_block"
    if os.environ.get("SELFTEST") == "blutonium":
        print("SELFTEST: expecting 9 blutonium ingots to make one graphite block (selftest: must fail)")
        blutonium_want = "bigreactors:graphite_block"
    check(
        "blutonium storage: 9 blutonium ingots make one blutonium block",
        [("bigreactors:blutonium_ingot", 9)],
        [
            ("bigreactors:blutonium_ingot", every(100, 101, 102, 103, 104, 105, 106, 107, 108)),
        ],
        blutonium_want, 1, "bigreactors:blutonium_ingot",
    )
    check(
        "blutonium storage unpacks: one blutonium block makes 9 blutonium ingots",
        [("bigreactors:blutonium_block", 1)],
        [
            ("bigreactors:blutonium_block", every(104)),
        ],
        "bigreactors:blutonium_ingot", 9, "bigreactors:blutonium_block",
    )

    # --- the magentite storage pair (0.2.21): both shapeless directions ---
    # SELFTEST=magentite flips the compression expectation to a graphite
    # block, so the real magentite_block in result slot 200 fails it by name.
    magentite_want = "bigreactors:magentite_block"
    if os.environ.get("SELFTEST") == "magentite":
        print("SELFTEST: expecting 9 magentite ingots to make one graphite block (selftest: must fail)")
        magentite_want = "bigreactors:graphite_block"
    check(
        "magentite storage: 9 magentite ingots make one magentite block",
        [("bigreactors:magentite_ingot", 9)],
        [
            ("bigreactors:magentite_ingot", every(100, 101, 102, 103, 104, 105, 106, 107, 108)),
        ],
        magentite_want, 1, "bigreactors:magentite_ingot",
    )
    check(
        "magentite storage unpacks: one magentite block makes 9 magentite ingots",
        [("bigreactors:magentite_block", 1)],
        [
            ("bigreactors:magentite_block", every(104)),
        ],
        "bigreactors:magentite_ingot", 9, "bigreactors:magentite_block",
    )

    # --- the crystals + energizer cell/core (0.2.23): shaped ARA/EME/ARA ---
    # and BGB/ICI/BGB. SELFTEST=1 (the hosted inverted leg) and
    # SELFTEST=crystals flip the energycore expectation to a graphite block,
    # so the real energycore in result slot 200 fails it by name.
    crystal_want = "bigreactors:energycore"
    if os.environ.get("SELFTEST") in ("1", "crystals"):
        print("SELFTEST: expecting the energy core pattern to make one graphite block (selftest, must fail)")
        crystal_want = "bigreactors:graphite_block"
    check(
        "energy core: 4 anglesite + 2 redstone blocks + 2 ender eyes + magentite block",
        [
            ("bigreactors:anglesite_crystal", 4),
            ("minecraft:redstone_block", 2),
            ("bigreactors:magentite_block", 1),
            ("minecraft:ender_eye", 2),
        ],
        [
            ("bigreactors:anglesite_crystal", every(100, 102, 106, 108)),
            ("minecraft:redstone_block", every(101, 107)),
            ("bigreactors:magentite_block", every(104)),
            ("minecraft:ender_eye", every(103, 105)),
        ],
        crystal_want, 1, "minecraft:ender_eye",
    )
    check(
        "energizer cell: 4 benitoite + 2 gold blocks + 2 iron blocks + energy core",
        [
            ("bigreactors:benitoite_crystal", 4),
            ("minecraft:gold_block", 2),
            ("minecraft:iron_block", 2),
            ("bigreactors:energycore", 1),
        ],
        [
            ("bigreactors:benitoite_crystal", every(100, 102, 106, 108)),
            ("minecraft:gold_block", every(101, 107)),
            ("minecraft:iron_block", every(103, 105)),
            ("bigreactors:energycore", every(104)),
        ],
        "bigreactors:energizercell", 1, "bigreactors:energycore",
    )

    # --- the reprocessor (0.2.24): its eight jar recipes -------------------
    check(
        "reprocessor casing: 4 cyanite ingots + 4 iron + a water bucket",
        [("bigreactors:cyanite_ingot", 4), ("minecraft:iron_ingot", 4),
         ("minecraft:water_bucket", 1)],
        [
            ("minecraft:iron_ingot", every(100, 102, 106, 108)),
            ("bigreactors:cyanite_ingot", every(101, 103, 105, 107)),
            ("minecraft:water_bucket", every(104)),
        ],
        "bigreactors:reprocessorcasing", 1, "bigreactors:cyanite_ingot",
        remainder="minecraft:bucket",
    )
    check(
        "reprocessor controller: 4 casings + comparator + 2 cyanite + emerald + prismarine crystals",
        [
            ("bigreactors:reprocessorcasing", 4),
            ("minecraft:comparator", 1),
            ("bigreactors:cyanite_ingot", 2),
            ("minecraft:emerald", 1),
            ("minecraft:prismarine_crystals", 1),
        ],
        [
            ("bigreactors:reprocessorcasing", every(100, 102, 106, 108)),
            ("minecraft:comparator", every(101)),
            ("bigreactors:cyanite_ingot", every(103, 105)),
            ("minecraft:emerald", every(104)),
            ("minecraft:prismarine_crystals", every(107)),
        ],
        "bigreactors:reprocessorcontroller", 1, "minecraft:emerald",
    )
    check(
        "reprocessor glass: 2 glass + 1 casing",
        [("minecraft:glass", 2), ("bigreactors:reprocessorcasing", 1)],
        [
            ("minecraft:glass", every(100, 102)),
            ("bigreactors:reprocessorcasing", every(101)),
        ],
        "bigreactors:reprocessorglass", 1, "bigreactors:reprocessorcasing",
    )
    check(
        "reprocessor waste injector: 4 casings + sticky piston + 2 cyanite + 2 redstone",
        [
            ("bigreactors:reprocessorcasing", 4),
            ("minecraft:sticky_piston", 1),
            ("bigreactors:cyanite_ingot", 2),
            ("minecraft:redstone", 2),
        ],
        [
            ("bigreactors:reprocessorcasing", every(100, 102, 106, 108)),
            ("bigreactors:cyanite_ingot", every(101, 107)),
            ("minecraft:redstone", every(103, 105)),
            ("minecraft:sticky_piston", every(104)),
        ],
        "bigreactors:reprocessorwasteinjector", 1, "minecraft:sticky_piston",
    )
    check(
        "reprocessor fluid injector: 4 casings + piston + 2 prismarine crystals + 2 lapis",
        [
            ("bigreactors:reprocessorcasing", 4),
            ("minecraft:piston", 1),
            ("minecraft:prismarine_crystals", 2),
            ("minecraft:lapis_lazuli", 2),
        ],
        [
            ("bigreactors:reprocessorcasing", every(100, 102, 106, 108)),
            ("minecraft:prismarine_crystals", every(101, 107)),
            ("minecraft:lapis_lazuli", every(103, 105)),
            ("minecraft:piston", every(104)),
        ],
        "bigreactors:reprocessorfluidinjector", 1, "minecraft:piston",
    )
    check(
        "reprocessor output port: 4 casings + dispenser + 2 lapis blocks + 2 chests",
        [
            ("bigreactors:reprocessorcasing", 4),
            ("minecraft:dispenser", 1),
            ("minecraft:lapis_block", 2),
            ("minecraft:chest", 2),
        ],
        [
            ("bigreactors:reprocessorcasing", every(100, 102, 106, 108)),
            ("minecraft:lapis_block", every(101, 107)),
            ("minecraft:chest", every(103, 105)),
            ("minecraft:dispenser", every(104)),
        ],
        "bigreactors:reprocessoroutputport", 1, "minecraft:dispenser",
    )
    check(
        "reprocessor power port: 4 casings + repeater + 2 redstone blocks + 2 diamonds",
        [
            ("bigreactors:reprocessorcasing", 4),
            ("minecraft:repeater", 1),
            ("minecraft:redstone_block", 2),
            ("minecraft:diamond", 2),
        ],
        [
            ("bigreactors:reprocessorcasing", every(100, 102, 106, 108)),
            ("minecraft:redstone_block", every(101, 107)),
            ("minecraft:diamond", every(103, 105)),
            ("minecraft:repeater", every(104)),
        ],
        "bigreactors:reprocessorpowerport", 1, "minecraft:repeater",
    )
    check(
        "reprocessor collector: 4 casings + hopper + 2 iron + 2 netherite ingots",
        [
            ("bigreactors:reprocessorcasing", 4),
            ("minecraft:hopper", 1),
            ("minecraft:iron_ingot", 2),
            ("minecraft:netherite_ingot", 2),
        ],
        [
            ("bigreactors:reprocessorcasing", every(100, 102, 106, 108)),
            ("minecraft:iron_ingot", every(101, 107)),
            ("minecraft:netherite_ingot", every(103, 105)),
            ("minecraft:hopper", every(104)),
        ],
        "bigreactors:reprocessorcollector", 1, "minecraft:hopper",
    )

    # --- the fluidizer's seven (0.2.25) -------------------------------------
    check(
        "fluidizer casing: 4 iron + 4 yellorium + 1 water bucket",
        [
            ("minecraft:iron_ingot", 4),
            ("bigreactors:yellorium_ingot", 4),
            ("minecraft:water_bucket", 1),
        ],
        [
            ("minecraft:iron_ingot", every(100, 102, 106, 108)),
            ("bigreactors:yellorium_ingot", every(101, 103, 105, 107)),
            ("minecraft:water_bucket", every(104)),
        ],
        "bigreactors:fluidizercasing", 1, "minecraft:iron_ingot",
        remainder="minecraft:bucket",
    )
    check(
        "fluidizer controller: 4 casings + comparator + 2 yellorium + emerald + glowstone",
        [
            ("bigreactors:fluidizercasing", 4),
            ("minecraft:comparator", 1),
            ("bigreactors:yellorium_ingot", 2),
            ("minecraft:emerald", 1),
            ("minecraft:glowstone_dust", 1),
        ],
        [
            ("bigreactors:fluidizercasing", every(100, 102, 106, 108)),
            ("minecraft:comparator", every(101)),
            ("bigreactors:yellorium_ingot", every(103, 105)),
            ("minecraft:emerald", every(104)),
            ("minecraft:glowstone_dust", every(107)),
        ],
        "bigreactors:fluidizercontroller", 1, "bigreactors:fluidizercasing",
    )
    check(
        "fluidizer glass: 2 glass + 1 casing",
        [("minecraft:glass", 2), ("bigreactors:fluidizercasing", 1)],
        [
            ("minecraft:glass", every(100, 102)),
            ("bigreactors:fluidizercasing", every(101)),
        ],
        "bigreactors:fluidizerglass", 1, "bigreactors:fluidizercasing",
    )
    check(
        "fluidizer solid injector: 4 casings + sticky piston + 2 yellorium + 2 redstone",
        [
            ("bigreactors:fluidizercasing", 4),
            ("minecraft:sticky_piston", 1),
            ("bigreactors:yellorium_ingot", 2),
            ("minecraft:redstone", 2),
        ],
        [
            ("bigreactors:fluidizercasing", every(100, 102, 106, 108)),
            ("bigreactors:yellorium_ingot", every(101, 107)),
            ("minecraft:redstone", every(103, 105)),
            ("minecraft:sticky_piston", every(104)),
        ],
        "bigreactors:fluidizersolidinjector", 1, "minecraft:sticky_piston",
    )
    check(
        "fluidizer fluid injector: 4 casings + piston + 2 netherite + 2 lapis",
        [
            ("bigreactors:fluidizercasing", 4),
            ("minecraft:piston", 1),
            ("minecraft:netherite_ingot", 2),
            ("minecraft:lapis_lazuli", 2),
        ],
        [
            ("bigreactors:fluidizercasing", every(100, 102, 106, 108)),
            ("minecraft:netherite_ingot", every(101, 107)),
            ("minecraft:lapis_lazuli", every(103, 105)),
            ("minecraft:piston", every(104)),
        ],
        "bigreactors:fluidizerfluidinjector", 1, "minecraft:piston",
    )
    check(
        "fluidizer output port: 4 casings + dispenser + 2 lapis blocks + 2 chests",
        [
            ("bigreactors:fluidizercasing", 4),
            ("minecraft:dispenser", 1),
            ("minecraft:lapis_block", 2),
            ("minecraft:chest", 2),
        ],
        [
            ("bigreactors:fluidizercasing", every(100, 102, 106, 108)),
            ("minecraft:lapis_block", every(101, 107)),
            ("minecraft:chest", every(103, 105)),
            ("minecraft:dispenser", every(104)),
        ],
        "bigreactors:fluidizeroutputport", 1, "minecraft:dispenser",
    )
    check(
        "fluidizer power port: 4 casings + repeater + 2 redstone blocks + 2 diamonds",
        [
            ("bigreactors:fluidizercasing", 4),
            ("minecraft:repeater", 1),
            ("minecraft:redstone_block", 2),
            ("minecraft:diamond", 2),
        ],
        [
            ("bigreactors:fluidizercasing", every(100, 102, 106, 108)),
            ("minecraft:redstone_block", every(101, 107)),
            ("minecraft:diamond", every(103, 105)),
            ("minecraft:repeater", every(104)),
        ],
        "bigreactors:fluidizerpowerport", 1, "minecraft:repeater",
    )

    # --- the turbine and the reactor fluid port (0.2.26) ------------------
    check(
        "turbine casing: 4 iron + 4 cyanite + 1 redstone block",
        [("minecraft:iron_ingot", 4), ("bigreactors:cyanite_ingot", 4),
         ("minecraft:redstone_block", 1)],
        [
            ("minecraft:iron_ingot", every(100, 102, 106, 108)),
            ("bigreactors:cyanite_ingot", every(101, 103, 105, 107)),
            ("minecraft:redstone_block", every(104)),
        ],
        "bigreactors:basic_turbinecasing", 1, "bigreactors:cyanite_ingot",
    )
    check(
        "turbine controller: 4 casings + comparator + 2 cyanite blocks + diamond + redstone",
        [
            ("bigreactors:basic_turbinecasing", 4),
            ("minecraft:comparator", 1),
            ("bigreactors:cyanite_block", 2),
            ("minecraft:diamond", 1),
            ("minecraft:redstone", 1),
        ],
        [
            ("bigreactors:basic_turbinecasing", every(100, 102, 106, 108)),
            ("minecraft:comparator", every(101)),
            ("bigreactors:cyanite_block", every(103, 105)),
            ("minecraft:diamond", every(104)),
            ("minecraft:redstone", every(107)),
        ],
        "bigreactors:basic_turbinecontroller", 1, "minecraft:comparator",
    )
    check(
        "turbine glass: 2 glass + 1 casing",
        [("minecraft:glass", 2), ("bigreactors:basic_turbinecasing", 1)],
        [
            ("minecraft:glass", every(100, 102)),
            ("bigreactors:basic_turbinecasing", every(101)),
        ],
        "bigreactors:basic_turbineglass", 1, "bigreactors:basic_turbinecasing",
    )
    check(
        "turbine rotor bearing: 4 iron ingots + 2 redstone blocks + 2 iron blocks",
        [("minecraft:iron_ingot", 4), ("minecraft:redstone_block", 2),
         ("minecraft:iron_block", 2)],
        [
            ("minecraft:iron_ingot", every(100, 102, 106, 108)),
            ("minecraft:redstone_block", every(101, 107)),
            ("minecraft:iron_block", every(103, 105)),
        ],
        "bigreactors:basic_turbinerotorbearing", 1, "minecraft:redstone_block",
    )
    check(
        "turbine rotor blade: 2 iron + 1 cyanite",
        [("minecraft:iron_ingot", 2), ("bigreactors:cyanite_ingot", 1)],
        [
            ("minecraft:iron_ingot", every(100, 102)),
            ("bigreactors:cyanite_ingot", every(101)),
        ],
        "bigreactors:basic_turbinerotorblade", 1, "bigreactors:cyanite_ingot",
    )
    check(
        "turbine rotor shaft: 4 iron + 1 cyanite",
        [("minecraft:iron_ingot", 4), ("bigreactors:cyanite_ingot", 1)],
        [
            ("minecraft:iron_ingot", every(101, 103, 105, 107)),
            ("bigreactors:cyanite_ingot", every(104)),
        ],
        "bigreactors:basic_turbinerotorshaft", 1, "bigreactors:cyanite_ingot",
    )
    check(
        "turbine power tap: 4 casings + 4 redstone blocks + 1 redstone",
        [
            ("bigreactors:basic_turbinecasing", 4),
            ("minecraft:redstone_block", 4),
            ("minecraft:redstone", 1),
        ],
        [
            ("bigreactors:basic_turbinecasing", every(100, 102, 106, 108)),
            ("minecraft:redstone_block", every(101, 103, 105, 107)),
            ("minecraft:redstone", every(104)),
        ],
        "bigreactors:basic_turbinepowertapfe_active", 1, "minecraft:redstone",
    )
    check(
        "turbine fluid port: 4 casings + 4 lava buckets + 1 water bucket",
        [
            ("bigreactors:basic_turbinecasing", 4),
            ("minecraft:lava_bucket", 4),
            ("minecraft:water_bucket", 1),
        ],
        [
            ("bigreactors:basic_turbinecasing", every(100, 102, 106, 108)),
            ("minecraft:lava_bucket", every(101, 103, 105, 107)),
            ("minecraft:water_bucket", every(104)),
        ],
        "bigreactors:basic_turbinefluidport_forge_active", 1, "bigreactors:basic_turbinecasing",
        remainder="minecraft:bucket",
    )
    check(
        "reactor fluid port: 4 reinforced casings + 4 lava buckets + 1 water bucket",
        [
            ("bigreactors:reinforced_reactorcasing", 4),
            ("minecraft:lava_bucket", 4),
            ("minecraft:water_bucket", 1),
        ],
        [
            ("bigreactors:reinforced_reactorcasing", every(100, 102, 106, 108)),
            ("minecraft:lava_bucket", every(101, 103, 105, 107)),
            ("minecraft:water_bucket", every(104)),
        ],
        "bigreactors:reinforced_reactorfluidport_forge_active", 1,
        "bigreactors:reinforced_reactorcasing",
        remainder="minecraft:bucket",
    )

    # --- the reinforced turbine and the remaining parts (0.2.27) --------
    check(
        "reinforced casing: IGI / GCG / IGI",
        [("minecraft:iron_block", 5), ("bigreactors:cyanite_ingot", 4)],
        [
            ("minecraft:iron_block", every(100, 102, 104, 106, 108)),
            ("bigreactors:cyanite_ingot", every(101, 103, 105, 107)),
        ],
        "bigreactors:reinforced_turbinecasing", 1, "minecraft:iron_block",
    )
    check(
        "reinforced casing_upgrade: IGI / GCG / IGI",
        [("minecraft:iron_block", 4), ("bigreactors:cyanite_ingot", 4), ("bigreactors:basic_turbinecasing", 1)],
        [
            ("minecraft:iron_block", every(100, 102, 106, 108)),
            ("bigreactors:cyanite_ingot", every(101, 103, 105, 107)),
            ("bigreactors:basic_turbinecasing", every(104)),
        ],
        "bigreactors:reinforced_turbinecasing", 1, "minecraft:iron_block",
    )
    check(
        "reinforced bearing: IRI / B B / IRI",
        [("minecraft:iron_block", 6), ("minecraft:redstone_block", 2)],
        [
            ("minecraft:iron_block", every(100, 102, 103, 105, 106, 108)),
            ("minecraft:redstone_block", every(101, 107)),
        ],
        "bigreactors:reinforced_turbinerotorbearing", 1, "minecraft:iron_block",
    )
    check(
        "reinforced blade: ICI",
        [("minecraft:iron_block", 2), ("bigreactors:cyanite_ingot", 1)],
        [
            ("minecraft:iron_block", every(100, 102)),
            ("bigreactors:cyanite_ingot", every(101)),
        ],
        "bigreactors:reinforced_turbinerotorblade", 1, "minecraft:iron_block",
    )
    check(
        "reinforced shaft:  I  / ICI /  I ",
        [("minecraft:iron_block", 4), ("bigreactors:cyanite_ingot", 1)],
        [
            ("minecraft:iron_block", every(101, 103, 105, 107)),
            ("bigreactors:cyanite_ingot", every(104)),
        ],
        "bigreactors:reinforced_turbinerotorshaft", 1, "minecraft:iron_block",
    )
    check(
        "reinforced controller: CXC / YDY / CRC",
        [("bigreactors:reinforced_turbinecasing", 4), ("minecraft:comparator", 1), ("bigreactors:cyanite_block", 2), ("minecraft:diamond_block", 1), ("minecraft:redstone", 1)],
        [
            ("bigreactors:reinforced_turbinecasing", every(100, 102, 106, 108)),
            ("minecraft:comparator", every(101)),
            ("bigreactors:cyanite_block", every(103, 105)),
            ("minecraft:diamond_block", every(104)),
            ("minecraft:redstone", every(107)),
        ],
        "bigreactors:reinforced_turbinecontroller", 1, "bigreactors:reinforced_turbinecasing",
    )
    check(
        "reinforced glass: GCG",
        [("minecraft:glass", 2), ("bigreactors:reinforced_turbinecasing", 1)],
        [
            ("minecraft:glass", every(100, 102)),
            ("bigreactors:reinforced_turbinecasing", every(101)),
        ],
        "bigreactors:reinforced_turbineglass", 1, "minecraft:glass",
    )
    check(
        "reinforced activefluidport_forge: CBC / BSB / CBC",
        [("bigreactors:reinforced_turbinecasing", 4), ("minecraft:lava_bucket", 4), ("minecraft:water_bucket", 1)],
        [
            ("bigreactors:reinforced_turbinecasing", every(100, 102, 106, 108)),
            ("minecraft:lava_bucket", every(101, 103, 105, 107)),
            ("minecraft:water_bucket", every(104)),
        ],
        "bigreactors:reinforced_turbinefluidport_forge_active", 1, "bigreactors:reinforced_turbinecasing",
        remainder="minecraft:bucket",
    )
    check(
        "reinforced activetap_fe: CBC / BSB / CBC",
        [("bigreactors:reinforced_turbinecasing", 4), ("minecraft:redstone_block", 4), ("minecraft:redstone", 1)],
        [
            ("bigreactors:reinforced_turbinecasing", every(100, 102, 106, 108)),
            ("minecraft:redstone_block", every(101, 103, 105, 107)),
            ("minecraft:redstone", every(104)),
        ],
        "bigreactors:reinforced_turbinepowertapfe_active", 1, "bigreactors:reinforced_turbinecasing",
    )
    check(
        "reinforced chargingfe: 212 / GTG / 212",
        [("minecraft:redstone_block", 4), ("minecraft:glowstone", 2), ("minecraft:glass", 2), ("bigreactors:reinforced_turbinepowertapfe_active", 1)],
        [
            ("minecraft:redstone_block", every(100, 102, 106, 108)),
            ("minecraft:glowstone", every(101, 107)),
            ("minecraft:glass", every(103, 105)),
            ("bigreactors:reinforced_turbinepowertapfe_active", every(104)),
        ],
        "bigreactors:reinforced_turbinechargingportfe", 1, "minecraft:redstone_block",
    )
    check(
        "reinforced redstoneport: CZC / MGM / CXC",
        [("bigreactors:reinforced_turbinecasing", 4), ("minecraft:comparator", 1), ("minecraft:iron_block", 2), ("minecraft:gold_ingot", 1), ("minecraft:repeater", 1)],
        [
            ("bigreactors:reinforced_turbinecasing", every(100, 102, 106, 108)),
            ("minecraft:comparator", every(101)),
            ("minecraft:iron_block", every(103, 105)),
            ("minecraft:gold_ingot", every(104)),
            ("minecraft:repeater", every(107)),
        ],
        "bigreactors:reinforced_turbineredstoneport", 1, "bigreactors:reinforced_turbinecasing",
    )
    check(
        "basic chargingfe: 212 / GTG / 212",
        [("minecraft:redstone", 4), ("minecraft:glowstone_dust", 2), ("minecraft:glass", 2), ("bigreactors:basic_turbinepowertapfe_active", 1)],
        [
            ("minecraft:redstone", every(100, 102, 106, 108)),
            ("minecraft:glowstone_dust", every(101, 107)),
            ("minecraft:glass", every(103, 105)),
            ("bigreactors:basic_turbinepowertapfe_active", every(104)),
        ],
        "bigreactors:basic_turbinechargingportfe", 1, "minecraft:redstone",
    )
    check(
        "basic redstoneport: CZC / MGM / CXC",
        [("bigreactors:basic_turbinecasing", 4), ("minecraft:comparator", 1), ("minecraft:iron_ingot", 2), ("minecraft:gold_ingot", 1), ("minecraft:repeater", 1)],
        [
            ("bigreactors:basic_turbinecasing", every(100, 102, 106, 108)),
            ("minecraft:comparator", every(101)),
            ("minecraft:iron_ingot", every(103, 105)),
            ("minecraft:gold_ingot", every(104)),
            ("minecraft:repeater", every(107)),
        ],
        "bigreactors:basic_turbineredstoneport", 1, "bigreactors:basic_turbinecasing",
    )
    # The reactor's redstone port (0.2.30): the basic recipe, and the reinforced
    # one carried as the jar's steel-free alternative (its primary needs
    # `c:ingots/steel`, which this port has no member for).
    check(
        "reactor redstoneport: CZC / MGM / CXC",
        [("bigreactors:basic_reactorcasing", 4), ("minecraft:comparator", 1), ("minecraft:iron_ingot", 2), ("minecraft:gold_ingot", 1), ("minecraft:repeater", 1)],
        [
            ("bigreactors:basic_reactorcasing", every(100, 102, 106, 108)),
            ("minecraft:comparator", every(101)),
            ("minecraft:iron_ingot", every(103, 105)),
            ("minecraft:gold_ingot", every(104)),
            ("minecraft:repeater", every(107)),
        ],
        "bigreactors:basic_reactorredstoneport", 1, "bigreactors:basic_reactorcasing",
    )
    check(
        "reinforced redstoneport: CZC / MGM / CXC",
        [("bigreactors:reinforced_reactorcasing", 4), ("minecraft:comparator", 1), ("minecraft:iron_block", 2), ("minecraft:gold_block", 1), ("minecraft:repeater", 1)],
        [
            ("bigreactors:reinforced_reactorcasing", every(100, 102, 106, 108)),
            ("minecraft:comparator", every(101)),
            ("minecraft:iron_block", every(103, 105)),
            ("minecraft:gold_block", every(104)),
            ("minecraft:repeater", every(107)),
        ],
        "bigreactors:reinforced_reactorredstoneport", 1, "bigreactors:reinforced_reactorcasing",
    )
    # The fluid access port (0.2.32): the jar's steel-free alternative (its
    # primary recipe needs `c:ingots/steel`, which this port has no member for).
    check(
        "fluid accessport: CHC / MWM / CXC",
        [("bigreactors:reinforced_reactorcasing", 4), ("minecraft:hopper", 1), ("minecraft:iron_block", 2), ("minecraft:bucket", 1), ("minecraft:piston", 1)],
        [
            ("bigreactors:reinforced_reactorcasing", every(100, 102, 106, 108)),
            ("minecraft:hopper", every(101)),
            ("minecraft:iron_block", every(103, 105)),
            ("minecraft:bucket", every(104)),
            ("minecraft:piston", every(107)),
        ],
        "bigreactors:reinforced_reactorfluidaccessport", 1, "minecraft:hopper",
    )

    # --- controls: a wrong ingredient leaves the result empty -------------
    empty_control(
        "energizer casing with a stick where the gold block goes",
        [("minecraft:iron_ingot", 6), ("minecraft:redstone_block", 2), ("minecraft:stick", 1)],
        [
            ("minecraft:iron_ingot", every(100, 102, 103, 105, 106, 108)),
            ("minecraft:redstone_block", every(101, 107)),
            ("minecraft:stick", every(104)),
        ],
    )
    empty_control(
        "reactor casing with a stick where the sand goes",
        [("minecraft:iron_ingot", 4), ("bigreactors:graphite_ingot", 4), ("minecraft:stick", 1)],
        [
            ("minecraft:iron_ingot", every(100, 102, 106, 108)),
            ("bigreactors:graphite_ingot", every(101, 103, 105, 107)),
            ("minecraft:stick", every(104)),
        ],
    )

    run("close")
    wait(3)
    if failures:
        for failure in failures:
            print(f"FAIL: {failure}", file=sys.stderr)
        raise SystemExit(1)
    print("recipe PASS: all carried shaped recipes (reactor, energizer, reprocessor, fluidizer, "
          "turbine, the reactor fluid port and the fluid access port), the shapeless glass recycles, the graphite, "
          "cyanite, yellorium, raw yellorium, blutonium and magentite storage recipes "
          "and the energy core and energizer cell shaped recipes "
          "craft with their declared id and count, their ingredients are consumed, "
          "and both wrong-ingredient controls leave the result empty")


if __name__ == "__main__":
    main()
