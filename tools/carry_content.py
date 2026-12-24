#!/usr/bin/env python3
"""Carry the energizer's assets out of the ATM10 jar, reproducibly.

Every file below is a byte-for-byte copy of the jar's entry: the energizer's
blockstates, block models, item models and the four textures they reference.
The data files (`data/`, `assets/bigreactors/items/`, `lang/`) are written by
hand in 26.3's shape and are not in this list.

    python3 tools/carry_content.py --check   # prove every carried file (default)
    python3 tools/carry_content.py --write   # (re)extract them from the jar

The jar is the pack's own `ExtremeReactors2-1.21.1-2.4.28.jar` (MIT), kept as
evidence under `ports/_shared/licence-cache/`. Its `neoforge.mods.toml` says
`version="1.21.1-2.4.9"`: the artefact wins over the file name, and 2.4.9's
energizer has one passive power port (see `notes.md`).
"""
import argparse
import hashlib
import pathlib
import sys
import zipfile

ROOT = pathlib.Path(__file__).resolve().parents[3]
PORT = pathlib.Path(__file__).resolve().parents[1]
JAR = ROOT / "ports/_shared/licence-cache/ExtremeReactors2-1.21.1-2.4.28.jar"

# jar entry -> port path, relative to the port root
FILES = {
    "assets/bigreactors/blockstates/energizercasing.json": "assets/bigreactors/blockstates/energizercasing.json",
    "assets/bigreactors/blockstates/energizercell.json": "assets/bigreactors/blockstates/energizercell.json",
    "assets/bigreactors/blockstates/energizercontroller.json": "assets/bigreactors/blockstates/energizercontroller.json",
    "assets/bigreactors/blockstates/energizerpowerportfe.json": "assets/bigreactors/blockstates/energizerpowerportfe.json",
    "assets/bigreactors/models/block/energizer/casing_00_single.json": "assets/bigreactors/models/block/energizer/casing_00_single.json",
    "assets/bigreactors/models/block/energizercell.json": "assets/bigreactors/models/block/energizercell.json",
    "assets/bigreactors/models/block/energizer/controller.json": "assets/bigreactors/models/block/energizer/controller.json",
    "assets/bigreactors/models/block/energizer/powerportfe_input.json": "assets/bigreactors/models/block/energizer/powerportfe_input.json",
    "assets/bigreactors/models/item/energizercasing.json": "assets/bigreactors/models/item/energizercasing.json",
    "assets/bigreactors/models/item/energizercell.json": "assets/bigreactors/models/item/energizercell.json",
    "assets/bigreactors/models/item/energizercontroller.json": "assets/bigreactors/models/item/energizercontroller.json",
    "assets/bigreactors/models/item/energizerpowerport_fe.json": "assets/bigreactors/models/item/energizerpowerport_fe.json",
    "assets/bigreactors/textures/block/energizer/casing_single.png": "assets/bigreactors/textures/block/energizer/casing_single.png",
    "assets/bigreactors/textures/block/energizercell.png": "assets/bigreactors/textures/block/energizercell.png",
    "assets/bigreactors/textures/block/energizer/controller.png": "assets/bigreactors/textures/block/energizer/controller.png",
    "assets/bigreactors/textures/block/energizer/powerportfe_input.png": "assets/bigreactors/textures/block/energizer/powerportfe_input.png",
    # The reprocessor (0.2.24): the seven single-variant blockstates, one model
    # per block and their textures. The glass blockstate is written by hand as
    # the single glass_c0 form (the reactor glass precedent); its model and
    # texture are carried here.
    "assets/bigreactors/blockstates/reprocessorcasing.json": "assets/bigreactors/blockstates/reprocessorcasing.json",
    "assets/bigreactors/blockstates/reprocessorcontroller.json": "assets/bigreactors/blockstates/reprocessorcontroller.json",
    "assets/bigreactors/blockstates/reprocessorwasteinjector.json": "assets/bigreactors/blockstates/reprocessorwasteinjector.json",
    "assets/bigreactors/blockstates/reprocessorfluidinjector.json": "assets/bigreactors/blockstates/reprocessorfluidinjector.json",
    "assets/bigreactors/blockstates/reprocessoroutputport.json": "assets/bigreactors/blockstates/reprocessoroutputport.json",
    "assets/bigreactors/blockstates/reprocessorpowerport.json": "assets/bigreactors/blockstates/reprocessorpowerport.json",
    "assets/bigreactors/blockstates/reprocessorcollector.json": "assets/bigreactors/blockstates/reprocessorcollector.json",
    "assets/bigreactors/models/block/reprocessor/casing_00_single.json": "assets/bigreactors/models/block/reprocessor/casing_00_single.json",
    "assets/bigreactors/models/block/reprocessor/glass_c0.json": "assets/bigreactors/models/block/reprocessor/glass_c0.json",
    "assets/bigreactors/models/block/reprocessor/controller.json": "assets/bigreactors/models/block/reprocessor/controller.json",
    "assets/bigreactors/models/block/reprocessor/wasteinjector.json": "assets/bigreactors/models/block/reprocessor/wasteinjector.json",
    "assets/bigreactors/models/block/reprocessor/fluidinjector.json": "assets/bigreactors/models/block/reprocessor/fluidinjector.json",
    "assets/bigreactors/models/block/reprocessor/outputport.json": "assets/bigreactors/models/block/reprocessor/outputport.json",
    "assets/bigreactors/models/block/reprocessor/powerport.json": "assets/bigreactors/models/block/reprocessor/powerport.json",
    "assets/bigreactors/models/block/reprocessor/collector.json": "assets/bigreactors/models/block/reprocessor/collector.json",
    "assets/bigreactors/models/item/reprocessorcasing.json": "assets/bigreactors/models/item/reprocessorcasing.json",
    "assets/bigreactors/models/item/reprocessorglass.json": "assets/bigreactors/models/item/reprocessorglass.json",
    "assets/bigreactors/models/item/reprocessorcontroller.json": "assets/bigreactors/models/item/reprocessorcontroller.json",
    "assets/bigreactors/models/item/reprocessorwasteinjector.json": "assets/bigreactors/models/item/reprocessorwasteinjector.json",
    "assets/bigreactors/models/item/reprocessorfluidinjector.json": "assets/bigreactors/models/item/reprocessorfluidinjector.json",
    "assets/bigreactors/models/item/reprocessoroutputport.json": "assets/bigreactors/models/item/reprocessoroutputport.json",
    "assets/bigreactors/models/item/reprocessorpowerport.json": "assets/bigreactors/models/item/reprocessorpowerport.json",
    "assets/bigreactors/models/item/reprocessorcollector.json": "assets/bigreactors/models/item/reprocessorcollector.json",
    "assets/bigreactors/textures/block/reprocessor/casing_single.png": "assets/bigreactors/textures/block/reprocessor/casing_single.png",
    "assets/bigreactors/textures/block/reprocessor/glass.0.png": "assets/bigreactors/textures/block/reprocessor/glass.0.png",
    "assets/bigreactors/textures/block/reprocessor/controller.png": "assets/bigreactors/textures/block/reprocessor/controller.png",
    "assets/bigreactors/textures/block/reprocessor/wasteinjector.png": "assets/bigreactors/textures/block/reprocessor/wasteinjector.png",
    "assets/bigreactors/textures/block/reprocessor/fluidinjector.png": "assets/bigreactors/textures/block/reprocessor/fluidinjector.png",
    "assets/bigreactors/textures/block/reprocessor/outputport.png": "assets/bigreactors/textures/block/reprocessor/outputport.png",
    "assets/bigreactors/textures/block/reprocessor/powerport.png": "assets/bigreactors/textures/block/reprocessor/powerport.png",
    "assets/bigreactors/textures/block/reprocessor/collector.png": "assets/bigreactors/textures/block/reprocessor/collector.png",
    # The fluidizer (0.2.25): the six single-variant blockstates, one model per
    # block and the textures they reference, plus the item models. The glass
    # blockstate is written by hand as the single glass_c0 form (the reactor
    # glass precedent); its model and texture are carried here.
    "assets/bigreactors/blockstates/fluidizercasing.json": "assets/bigreactors/blockstates/fluidizercasing.json",
    "assets/bigreactors/blockstates/fluidizercontroller.json": "assets/bigreactors/blockstates/fluidizercontroller.json",
    "assets/bigreactors/blockstates/fluidizersolidinjector.json": "assets/bigreactors/blockstates/fluidizersolidinjector.json",
    "assets/bigreactors/blockstates/fluidizerfluidinjector.json": "assets/bigreactors/blockstates/fluidizerfluidinjector.json",
    "assets/bigreactors/blockstates/fluidizeroutputport.json": "assets/bigreactors/blockstates/fluidizeroutputport.json",
    "assets/bigreactors/blockstates/fluidizerpowerport.json": "assets/bigreactors/blockstates/fluidizerpowerport.json",
    "assets/bigreactors/models/block/fluidizer/casing_00_single.json": "assets/bigreactors/models/block/fluidizer/casing_00_single.json",
    "assets/bigreactors/models/block/fluidizer/controller.json": "assets/bigreactors/models/block/fluidizer/controller.json",
    "assets/bigreactors/models/block/fluidizer/solidinjector.json": "assets/bigreactors/models/block/fluidizer/solidinjector.json",
    "assets/bigreactors/models/block/fluidizer/fluidinjector.json": "assets/bigreactors/models/block/fluidizer/fluidinjector.json",
    "assets/bigreactors/models/block/fluidizer/outputport.json": "assets/bigreactors/models/block/fluidizer/outputport.json",
    "assets/bigreactors/models/block/fluidizer/powerport.json": "assets/bigreactors/models/block/fluidizer/powerport.json",
    "assets/bigreactors/models/block/fluidizer/glass_c0.json": "assets/bigreactors/models/block/fluidizer/glass_c0.json",
    "assets/bigreactors/models/item/fluidizercasing.json": "assets/bigreactors/models/item/fluidizercasing.json",
    "assets/bigreactors/models/item/fluidizercontroller.json": "assets/bigreactors/models/item/fluidizercontroller.json",
    "assets/bigreactors/models/item/fluidizersolidinjector.json": "assets/bigreactors/models/item/fluidizersolidinjector.json",
    "assets/bigreactors/models/item/fluidizerfluidinjector.json": "assets/bigreactors/models/item/fluidizerfluidinjector.json",
    "assets/bigreactors/models/item/fluidizeroutputport.json": "assets/bigreactors/models/item/fluidizeroutputport.json",
    "assets/bigreactors/models/item/fluidizerpowerport.json": "assets/bigreactors/models/item/fluidizerpowerport.json",
    "assets/bigreactors/models/item/fluidizerglass.json": "assets/bigreactors/models/item/fluidizerglass.json",
    "assets/bigreactors/textures/block/fluidizer/casing_single.png": "assets/bigreactors/textures/block/fluidizer/casing_single.png",
    "assets/bigreactors/textures/block/fluidizer/controller.png": "assets/bigreactors/textures/block/fluidizer/controller.png",
    "assets/bigreactors/textures/block/fluidizer/solidinjector.png": "assets/bigreactors/textures/block/fluidizer/solidinjector.png",
    "assets/bigreactors/textures/block/fluidizer/fluidinjector.png": "assets/bigreactors/textures/block/fluidizer/fluidinjector.png",
    "assets/bigreactors/textures/block/fluidizer/outputport.png": "assets/bigreactors/textures/block/fluidizer/outputport.png",
    "assets/bigreactors/textures/block/fluidizer/powerport.png": "assets/bigreactors/textures/block/fluidizer/powerport.png",
    "assets/bigreactors/textures/block/fluidizer/glass.0.png": "assets/bigreactors/textures/block/fluidizer/glass.0.png",
    # The turbine (0.2.26): the basic shell and ports, the rotor's one carried
    # variant and the reinforced reactor's fluid port. The glass/shaft/blade
    # blockstates are written by hand (one variant) because the 26.3 content
    # schema cannot declare their `state=` property; the models are carried.
    "assets/bigreactors/blockstates/basic_turbinecasing.json": "assets/bigreactors/blockstates/basic_turbinecasing.json",
    "assets/bigreactors/blockstates/basic_turbinecontroller.json": "assets/bigreactors/blockstates/basic_turbinecontroller.json",
    "assets/bigreactors/blockstates/basic_turbinefluidport_forge_active.json": "assets/bigreactors/blockstates/basic_turbinefluidport_forge_active.json",
    "assets/bigreactors/blockstates/basic_turbinepowertapfe_active.json": "assets/bigreactors/blockstates/basic_turbinepowertapfe_active.json",
    "assets/bigreactors/blockstates/basic_turbinerotorbearing.json": "assets/bigreactors/blockstates/basic_turbinerotorbearing.json",
    "assets/bigreactors/blockstates/reinforced_reactorfluidport_forge_active.json": "assets/bigreactors/blockstates/reinforced_reactorfluidport_forge_active.json",
    "assets/bigreactors/models/block/reactor/reinforced/fluidport_forge_active_cold.json": "assets/bigreactors/models/block/reactor/reinforced/fluidport_forge_active_cold.json",
    "assets/bigreactors/models/block/turbine/basic/bearing.json": "assets/bigreactors/models/block/turbine/basic/bearing.json",
    "assets/bigreactors/models/block/turbine/basic/casing_00_single.json": "assets/bigreactors/models/block/turbine/basic/casing_00_single.json",
    "assets/bigreactors/models/block/turbine/basic/controller.json": "assets/bigreactors/models/block/turbine/basic/controller.json",
    "assets/bigreactors/models/block/turbine/basic/fluidport_forge_active_cold.json": "assets/bigreactors/models/block/turbine/basic/fluidport_forge_active_cold.json",
    "assets/bigreactors/models/block/turbine/basic/glass_c0.json": "assets/bigreactors/models/block/turbine/basic/glass_c0.json",
    "assets/bigreactors/models/block/turbine/basic/powertap_fe_active.json": "assets/bigreactors/models/block/turbine/basic/powertap_fe_active.json",
    "assets/bigreactors/models/block/turbine/basic/rotorblade_z.json": "assets/bigreactors/models/block/turbine/basic/rotorblade_z.json",
    "assets/bigreactors/models/block/turbine/basic/rotorshaft_z_0c.json": "assets/bigreactors/models/block/turbine/basic/rotorshaft_z_0c.json",
    # The item model's parent (c666da0's package builder refuses a parent that
    # is not a file of the mod; the blockstate keeps the _0c form).
    "assets/bigreactors/models/block/turbine/basic/rotorshaft_z_4c.json": "assets/bigreactors/models/block/turbine/basic/rotorshaft_z_4c.json",
    "assets/bigreactors/models/block/turbine/rotor_blade_z.json": "assets/bigreactors/models/block/turbine/rotor_blade_z.json",
    "assets/bigreactors/models/block/turbine/rotor_shaft_z_0c.json": "assets/bigreactors/models/block/turbine/rotor_shaft_z_0c.json",
    # The parentless shared model the _4c shaft models parent (the item
    # models' full chain, closed at a file with geometry and no parent).
    "assets/bigreactors/models/block/turbine/rotor_shaft_z_4c.json": "assets/bigreactors/models/block/turbine/rotor_shaft_z_4c.json",
    "assets/bigreactors/models/item/basic_turbinecasing.json": "assets/bigreactors/models/item/basic_turbinecasing.json",
    "assets/bigreactors/models/item/basic_turbinecontroller.json": "assets/bigreactors/models/item/basic_turbinecontroller.json",
    "assets/bigreactors/models/item/basic_turbinefluidport_forge_active.json": "assets/bigreactors/models/item/basic_turbinefluidport_forge_active.json",
    "assets/bigreactors/models/item/basic_turbineglass.json": "assets/bigreactors/models/item/basic_turbineglass.json",
    "assets/bigreactors/models/item/basic_turbinepowertapfe_active.json": "assets/bigreactors/models/item/basic_turbinepowertapfe_active.json",
    "assets/bigreactors/models/item/basic_turbinerotorbearing.json": "assets/bigreactors/models/item/basic_turbinerotorbearing.json",
    "assets/bigreactors/models/item/basic_turbinerotorblade.json": "assets/bigreactors/models/item/basic_turbinerotorblade.json",
    "assets/bigreactors/models/item/basic_turbinerotorshaft.json": "assets/bigreactors/models/item/basic_turbinerotorshaft.json",
    "assets/bigreactors/models/item/reinforced_reactorfluidport_forge_active.json": "assets/bigreactors/models/item/reinforced_reactorfluidport_forge_active.json",
    "assets/bigreactors/textures/block/reactor/reinforced/fluidport_forge_active_cold.png": "assets/bigreactors/textures/block/reactor/reinforced/fluidport_forge_active_cold.png",
    "assets/bigreactors/textures/block/turbine/basic/bearing.png": "assets/bigreactors/textures/block/turbine/basic/bearing.png",
    "assets/bigreactors/textures/block/turbine/basic/casing_single.png": "assets/bigreactors/textures/block/turbine/basic/casing_single.png",
    "assets/bigreactors/textures/block/turbine/basic/controller.png": "assets/bigreactors/textures/block/turbine/basic/controller.png",
    "assets/bigreactors/textures/block/turbine/basic/fluidport_forge_active_cold.png": "assets/bigreactors/textures/block/turbine/basic/fluidport_forge_active_cold.png",
    "assets/bigreactors/textures/block/turbine/basic/glass.0.png": "assets/bigreactors/textures/block/turbine/basic/glass.0.png",
    "assets/bigreactors/textures/block/turbine/basic/powertap_fe_active.png": "assets/bigreactors/textures/block/turbine/basic/powertap_fe_active.png",
    "assets/bigreactors/textures/block/turbine/basic/rotorblade.png": "assets/bigreactors/textures/block/turbine/basic/rotorblade.png",
    "assets/bigreactors/textures/block/turbine/basic/rotorshaft.png": "assets/bigreactors/textures/block/turbine/basic/rotorshaft.png",
    # The reinforced turbine and the remaining parts (0.2.27): the reinforced
    # shell/rotor/ports and the charging, redstone and creative-steam parts of
    # both variants. The reinforced glass/shaft/blade blockstates are written by
    # hand (one variant), as the basic ones are; their models are carried.
    "assets/bigreactors/blockstates/reinforced_turbinecasing.json": "assets/bigreactors/blockstates/reinforced_turbinecasing.json",
    "assets/bigreactors/blockstates/reinforced_turbinecontroller.json": "assets/bigreactors/blockstates/reinforced_turbinecontroller.json",
    "assets/bigreactors/blockstates/reinforced_turbinefluidport_forge_active.json": "assets/bigreactors/blockstates/reinforced_turbinefluidport_forge_active.json",
    "assets/bigreactors/blockstates/reinforced_turbinepowertapfe_active.json": "assets/bigreactors/blockstates/reinforced_turbinepowertapfe_active.json",
    "assets/bigreactors/blockstates/reinforced_turbinerotorbearing.json": "assets/bigreactors/blockstates/reinforced_turbinerotorbearing.json",
    "assets/bigreactors/blockstates/reinforced_turbinechargingportfe.json": "assets/bigreactors/blockstates/reinforced_turbinechargingportfe.json",
    "assets/bigreactors/blockstates/reinforced_turbineredstoneport.json": "assets/bigreactors/blockstates/reinforced_turbineredstoneport.json",
    "assets/bigreactors/blockstates/reinforced_turbinecreativesteamgenerator.json": "assets/bigreactors/blockstates/reinforced_turbinecreativesteamgenerator.json",
    "assets/bigreactors/blockstates/basic_turbinechargingportfe.json": "assets/bigreactors/blockstates/basic_turbinechargingportfe.json",
    "assets/bigreactors/blockstates/basic_turbineredstoneport.json": "assets/bigreactors/blockstates/basic_turbineredstoneport.json",
    "assets/bigreactors/blockstates/basic_turbinecreativesteamgenerator.json": "assets/bigreactors/blockstates/basic_turbinecreativesteamgenerator.json",
    "assets/bigreactors/models/block/turbine/reinforced/bearing.json": "assets/bigreactors/models/block/turbine/reinforced/bearing.json",
    "assets/bigreactors/models/block/turbine/reinforced/casing_00_single.json": "assets/bigreactors/models/block/turbine/reinforced/casing_00_single.json",
    "assets/bigreactors/models/block/turbine/reinforced/charging.json": "assets/bigreactors/models/block/turbine/reinforced/charging.json",
    "assets/bigreactors/models/block/turbine/reinforced/controller.json": "assets/bigreactors/models/block/turbine/reinforced/controller.json",
    "assets/bigreactors/models/block/turbine/reinforced/creative_steam_generator.json": "assets/bigreactors/models/block/turbine/reinforced/creative_steam_generator.json",
    "assets/bigreactors/models/block/turbine/reinforced/fluidport_forge_active_cold.json": "assets/bigreactors/models/block/turbine/reinforced/fluidport_forge_active_cold.json",
    "assets/bigreactors/models/block/turbine/reinforced/glass_c0.json": "assets/bigreactors/models/block/turbine/reinforced/glass_c0.json",
    "assets/bigreactors/models/block/turbine/reinforced/powertap_fe_active.json": "assets/bigreactors/models/block/turbine/reinforced/powertap_fe_active.json",
    "assets/bigreactors/models/block/turbine/reinforced/redstoneport.json": "assets/bigreactors/models/block/turbine/reinforced/redstoneport.json",
    "assets/bigreactors/models/block/turbine/reinforced/rotorblade_z.json": "assets/bigreactors/models/block/turbine/reinforced/rotorblade_z.json",
    "assets/bigreactors/models/block/turbine/reinforced/rotorshaft_z_0c.json": "assets/bigreactors/models/block/turbine/reinforced/rotorshaft_z_0c.json",
    "assets/bigreactors/models/block/turbine/reinforced/rotorshaft_z_4c.json": "assets/bigreactors/models/block/turbine/reinforced/rotorshaft_z_4c.json",
    "assets/bigreactors/models/block/turbine/basic/charging.json": "assets/bigreactors/models/block/turbine/basic/charging.json",
    "assets/bigreactors/models/block/turbine/basic/creative_steam_generator.json": "assets/bigreactors/models/block/turbine/basic/creative_steam_generator.json",
    "assets/bigreactors/models/block/turbine/basic/redstoneport.json": "assets/bigreactors/models/block/turbine/basic/redstoneport.json",
    "assets/bigreactors/models/block/transparentblock.json": "assets/bigreactors/models/block/transparentblock.json",
    "assets/bigreactors/models/item/reinforced_turbinecasing.json": "assets/bigreactors/models/item/reinforced_turbinecasing.json",
    "assets/bigreactors/models/item/reinforced_turbinecontroller.json": "assets/bigreactors/models/item/reinforced_turbinecontroller.json",
    "assets/bigreactors/models/item/reinforced_turbineglass.json": "assets/bigreactors/models/item/reinforced_turbineglass.json",
    "assets/bigreactors/models/item/reinforced_turbinefluidport_forge_active.json": "assets/bigreactors/models/item/reinforced_turbinefluidport_forge_active.json",
    "assets/bigreactors/models/item/reinforced_turbinepowertapfe_active.json": "assets/bigreactors/models/item/reinforced_turbinepowertapfe_active.json",
    "assets/bigreactors/models/item/reinforced_turbinerotorbearing.json": "assets/bigreactors/models/item/reinforced_turbinerotorbearing.json",
    "assets/bigreactors/models/item/reinforced_turbinerotorblade.json": "assets/bigreactors/models/item/reinforced_turbinerotorblade.json",
    "assets/bigreactors/models/item/reinforced_turbinerotorshaft.json": "assets/bigreactors/models/item/reinforced_turbinerotorshaft.json",
    "assets/bigreactors/models/item/reinforced_turbinechargingportfe.json": "assets/bigreactors/models/item/reinforced_turbinechargingportfe.json",
    "assets/bigreactors/models/item/reinforced_turbineredstoneport.json": "assets/bigreactors/models/item/reinforced_turbineredstoneport.json",
    "assets/bigreactors/models/item/reinforced_turbinecreativesteamgenerator.json": "assets/bigreactors/models/item/reinforced_turbinecreativesteamgenerator.json",
    "assets/bigreactors/models/item/basic_turbinechargingportfe.json": "assets/bigreactors/models/item/basic_turbinechargingportfe.json",
    "assets/bigreactors/models/item/basic_turbineredstoneport.json": "assets/bigreactors/models/item/basic_turbineredstoneport.json",
    "assets/bigreactors/models/item/basic_turbinecreativesteamgenerator.json": "assets/bigreactors/models/item/basic_turbinecreativesteamgenerator.json",
    "assets/bigreactors/textures/block/turbine/reinforced/bearing.png": "assets/bigreactors/textures/block/turbine/reinforced/bearing.png",
    "assets/bigreactors/textures/block/turbine/reinforced/casing_single.png": "assets/bigreactors/textures/block/turbine/reinforced/casing_single.png",
    "assets/bigreactors/textures/block/turbine/reinforced/charging.png": "assets/bigreactors/textures/block/turbine/reinforced/charging.png",
    "assets/bigreactors/textures/block/turbine/reinforced/controller.png": "assets/bigreactors/textures/block/turbine/reinforced/controller.png",
    "assets/bigreactors/textures/block/turbine/reinforced/creative_steam_generator.png": "assets/bigreactors/textures/block/turbine/reinforced/creative_steam_generator.png",
    "assets/bigreactors/textures/block/turbine/reinforced/fluidport_forge_active_cold.png": "assets/bigreactors/textures/block/turbine/reinforced/fluidport_forge_active_cold.png",
    "assets/bigreactors/textures/block/turbine/reinforced/glass.0.png": "assets/bigreactors/textures/block/turbine/reinforced/glass.0.png",
    "assets/bigreactors/textures/block/turbine/reinforced/powertap_fe_active.png": "assets/bigreactors/textures/block/turbine/reinforced/powertap_fe_active.png",
    "assets/bigreactors/textures/block/turbine/reinforced/redstoneport.png": "assets/bigreactors/textures/block/turbine/reinforced/redstoneport.png",
    "assets/bigreactors/textures/block/turbine/reinforced/rotorblade.png": "assets/bigreactors/textures/block/turbine/reinforced/rotorblade.png",
    "assets/bigreactors/textures/block/turbine/reinforced/rotorshaft.png": "assets/bigreactors/textures/block/turbine/reinforced/rotorshaft.png",
    "assets/bigreactors/textures/block/turbine/basic/charging.png": "assets/bigreactors/textures/block/turbine/basic/charging.png",
    "assets/bigreactors/textures/block/turbine/basic/creative_steam_generator.png": "assets/bigreactors/textures/block/turbine/basic/creative_steam_generator.png",
    "assets/bigreactors/textures/block/turbine/basic/redstoneport.png": "assets/bigreactors/textures/block/turbine/basic/redstoneport.png",
    "assets/bigreactors/textures/block/transparent.png": "assets/bigreactors/textures/block/transparent.png",
    # The reactor's redstone port (0.2.30), both variants: the single-variant
    # blockstate, the block and item models and the texture they reference.
    "assets/bigreactors/blockstates/basic_reactorredstoneport.json": "assets/bigreactors/blockstates/basic_reactorredstoneport.json",
    "assets/bigreactors/blockstates/reinforced_reactorredstoneport.json": "assets/bigreactors/blockstates/reinforced_reactorredstoneport.json",
    "assets/bigreactors/models/block/reactor/basic/redstoneport.json": "assets/bigreactors/models/block/reactor/basic/redstoneport.json",
    "assets/bigreactors/models/block/reactor/reinforced/redstoneport.json": "assets/bigreactors/models/block/reactor/reinforced/redstoneport.json",
    "assets/bigreactors/models/item/basic_reactorredstoneport.json": "assets/bigreactors/models/item/basic_reactorredstoneport.json",
    "assets/bigreactors/models/item/reinforced_reactorredstoneport.json": "assets/bigreactors/models/item/reinforced_reactorredstoneport.json",
    "assets/bigreactors/textures/block/reactor/basic/redstoneport.png": "assets/bigreactors/textures/block/reactor/basic/redstoneport.png",
    "assets/bigreactors/textures/block/reactor/reinforced/redstoneport.png": "assets/bigreactors/textures/block/reactor/reinforced/redstoneport.png",
    # The reactor's creative water generator (0.2.31), reinforced only: the
    # single-variant blockstate, the block and item models and the texture.
    "assets/bigreactors/blockstates/reinforced_reactorcreativewatergenerator.json": "assets/bigreactors/blockstates/reinforced_reactorcreativewatergenerator.json",
    "assets/bigreactors/models/block/reactor/reinforced/creative_water_generator.json": "assets/bigreactors/models/block/reactor/reinforced/creative_water_generator.json",
    "assets/bigreactors/models/item/reinforced_reactorcreativewatergenerator.json": "assets/bigreactors/models/item/reinforced_reactorcreativewatergenerator.json",
    "assets/bigreactors/textures/block/reactor/reinforced/creative_water_generator.png": "assets/bigreactors/textures/block/reactor/reinforced/creative_water_generator.png",
    # The reactor's fluid access port (0.2.32), reinforced only: the jar has no
    # basic one. The single-variant blockstate names the _in model, and the item
    # model parents it; the _out and _connected models/textures are unreferenced
    # by any carried JSON and are left out (dead data).
    "assets/bigreactors/blockstates/reinforced_reactorfluidaccessport.json": "assets/bigreactors/blockstates/reinforced_reactorfluidaccessport.json",
    "assets/bigreactors/models/block/reactor/reinforced/accessport_fluid_in.json": "assets/bigreactors/models/block/reactor/reinforced/accessport_fluid_in.json",
    "assets/bigreactors/models/item/reinforced_reactorfluidaccessport.json": "assets/bigreactors/models/item/reinforced_reactorfluidaccessport.json",
    "assets/bigreactors/textures/block/reactor/reinforced/accessport_fluid_in.png": "assets/bigreactors/textures/block/reactor/reinforced/accessport_fluid_in.png",
    # The yellorite ores (0.2.34): both single-variant blockstates, their block
    # and item models, and the two animated textures with their .mcmeta.
    "assets/bigreactors/blockstates/yellorite_ore.json": "assets/bigreactors/blockstates/yellorite_ore.json",
    "assets/bigreactors/blockstates/deepslate_yellorite_ore.json": "assets/bigreactors/blockstates/deepslate_yellorite_ore.json",
    "assets/bigreactors/models/block/yellorite_ore.json": "assets/bigreactors/models/block/yellorite_ore.json",
    "assets/bigreactors/models/block/deepslate_yellorite_ore.json": "assets/bigreactors/models/block/deepslate_yellorite_ore.json",
    "assets/bigreactors/models/item/yellorite_ore.json": "assets/bigreactors/models/item/yellorite_ore.json",
    "assets/bigreactors/models/item/deepslate_yellorite_ore.json": "assets/bigreactors/models/item/deepslate_yellorite_ore.json",
    "assets/bigreactors/textures/block/yellorite_ore.png": "assets/bigreactors/textures/block/yellorite_ore.png",
    "assets/bigreactors/textures/block/yellorite_ore.png.mcmeta": "assets/bigreactors/textures/block/yellorite_ore.png.mcmeta",
    "assets/bigreactors/textures/block/deepslate_yellorite_ore.png": "assets/bigreactors/textures/block/deepslate_yellorite_ore.png",
    "assets/bigreactors/textures/block/deepslate_yellorite_ore.png.mcmeta": "assets/bigreactors/textures/block/deepslate_yellorite_ore.png.mcmeta",
    # The anglesite and benitoite ores (0.2.35): both single-variant
    # blockstates, their block and item models, and the two animated textures
    # with their .mcmeta.
    "assets/bigreactors/blockstates/anglesite_ore.json": "assets/bigreactors/blockstates/anglesite_ore.json",
    "assets/bigreactors/blockstates/benitoite_ore.json": "assets/bigreactors/blockstates/benitoite_ore.json",
    "assets/bigreactors/models/block/anglesite_ore.json": "assets/bigreactors/models/block/anglesite_ore.json",
    "assets/bigreactors/models/block/benitoite_ore.json": "assets/bigreactors/models/block/benitoite_ore.json",
    "assets/bigreactors/models/item/anglesite_ore.json": "assets/bigreactors/models/item/anglesite_ore.json",
    "assets/bigreactors/models/item/benitoite_ore.json": "assets/bigreactors/models/item/benitoite_ore.json",
    "assets/bigreactors/textures/block/anglesite_ore.png": "assets/bigreactors/textures/block/anglesite_ore.png",
    "assets/bigreactors/textures/block/anglesite_ore.png.mcmeta": "assets/bigreactors/textures/block/anglesite_ore.png.mcmeta",
    "assets/bigreactors/textures/block/benitoite_ore.png": "assets/bigreactors/textures/block/benitoite_ore.png",
    "assets/bigreactors/textures/block/benitoite_ore.png.mcmeta": "assets/bigreactors/textures/block/benitoite_ore.png.mcmeta",
}


def digest(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def main() -> int:
    parser = argparse.ArgumentParser()
    group = parser.add_mutually_exclusive_group()
    group.add_argument("--write", action="store_true", help="extract the files from the jar")
    group.add_argument("--check", action="store_true", help="compare the port's files to the jar")
    args = parser.parse_args()

    if not JAR.is_file():
        print(f"missing jar: {JAR}", file=sys.stderr)
        return 1

    bad = 0
    with zipfile.ZipFile(JAR) as jar:
        for entry, relative in sorted(FILES.items()):
            try:
                expected = jar.read(entry)
            except KeyError:
                print(f"MISSING IN JAR: {entry}", file=sys.stderr)
                bad += 1
                continue
            target = PORT / relative
            if args.write:
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_bytes(expected)
                print(f"wrote {relative} {digest(expected)[:16]}")
                continue
            if not target.is_file():
                print(f"MISSING IN PORT: {relative}", file=sys.stderr)
                bad += 1
                continue
            actual = target.read_bytes()
            if actual != expected:
                print(
                    f"DIFFERS: {relative} (jar {digest(expected)[:16]}, port {digest(actual)[:16]})",
                    file=sys.stderr,
                )
                bad += 1
    if args.write:
        print(f"carried {len(FILES)} files from {JAR.name}")
        return 0
    if bad:
        print(f"{bad} of {len(FILES)} carried files do not match the jar", file=sys.stderr)
        return 1
    print(f"{len(FILES)} carried files match {JAR.name} byte for byte")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
