# Big Reactors (Extreme Reactors 2) — findings

Jar: `ports/_shared/licence-cache/ExtremeReactors2-1.21.1-2.4.28.jar`
(2,518,864 B, SHA-256 `1807c6dbe8458768641170a7eaee6383cab40a8ed4a5da4cf84a873f83da8341`,
sha1 + pack record: `ports/_shared/licence-cache/atm10-modlist.json`).
Licence read from the jar's `META-INF/neoforge.mods.toml`: **MIT** (rank 0) —
`python3 ports/tools/precheck-mod.py bigreactors` prints
`jar licence: MIT (rank 0) from ExtremeReactors2-1.21.1-2.4.28.jar`.

Upstream analysis (authorised by `AGENTS.md` §"Upstream source analysis"): repo
<https://github.com/ZeroNoRyouki/ExtremeReactors2>, tag `1.21.1-2.4.27`
(commit `f6cc65140a8abbfc87137f5c54fc641085f66048`), shallow clone at
`ports/_shared/upstream/bigreactors`. The pack ships 2.4.28 (the tag after that
one); every file read below is unchanged between the two releases for the
behaviour used here (the 2.4.28 diff is recipes/data). The port stays a
clean-room Rust rewrite: only behaviour and numbers were extracted.

## What the jar actually contains (inventory first, not the name)

`unzip -l`: **2,306 entries** — 99 blockstates, 114 item models, 89 block loot
tables, 22 + 18 Patchouli reactor/turbine guide pages.

Families (blockstates, `assets/bigreactors/blockstates/`):

| family | blocks |
|---|---|
| **reactor** (basic + reinforced) | `casing`, `controller`, `controlrod`, `fuelrod`, `glass`, `solidaccessport`, `fluidaccessport`, `powertapfe_active`, `powertapfe_passive`, `chargingportfe`, `redstoneport`, `computerport`, `creativewatergenerator` |
| **turbine** | `casing`, `controller`, `glass`, `rotorbearing`, `rotorblade`, `rotorshaft`, `fluidport_forge_{active,passive}`, `powertapfe_{active,passive}`, `chargingportfe`, `redstoneport`, `computerport`, `creativesteamgenerator` |
| **reprocessor** | `casing`, `controller`, `glass`, `collector`, `fluidinjector`, `wasteinjector`, `outputport`, `powerport` |
| **energizer** | `casing`, `cell`, `controller`, `chargingportfe`, `computerport`, `powerportfe` |
| **fluidizer** | `casing`, `controller`, `glass`, `fluidinjector`, `solidinjector`, `outputport`, `powerport` |
| ores / storage | `yellorite_ore`, `deepslate_yellorite_ore`, `anglesite_ore`, `benitoite_ore`, `yellorium_block`, `blutonium_block`, `cyanite_block`, `graphite_block`, `ludicrite_block`, `magentite_block`, `inanite_block`, `insanite_block`, `ridiculite_block`, `raw_yellorium_block` |
| fluids | `yellorium_fluid`, `cyanite_fluid`, `blutonium_fluid`, `magentite_fluid`, `verderium_fluid`, `rossinite_fluid`, `cryomisi_fluid`, `tangerium_fluid`, `redfrigium_fluid`, `steam` |

So the mod is five multiblock machines plus an ore/metal chain — a `machines`
tier mod, and **the reactor is one of five machines**, not the whole mod. Slice 1
takes the smallest complete reactor (basic variant, passive cooling); the
turbine, reprocessor, energizer, fluidizer, the reinforced variant, fluids, ores
and the guide book are recorded gaps in `notes.md`.

## The reactor's numbers (from the upstream source)

All file references are under
`src/main/java/it/zerono/mods/extremereactors/` at the tag above.

| value | source | used |
|---|---|---|
| `ENERGY_PER_RADIATION_UNIT = 10` | `api/reactor/radiation/EnergyConversion.java` | FE per radiation unit |
| `ENERGY_PER_CENTIGRADE_PER_UNIT_VOLUME = 10` | same | heat ↔ FE (volume × °C × 10) |
| `AMBIENT_HEAT = 20` | `api/reactor/IHeatEntity.java` | cold reactor = 20 °C |
| `CONDUCTIVITY_IRON = 0.6` | same | reactor→coolant coefficient = `0.6 × internal surface` |
| `REACTOR_HEAT_LOSS_CONDUCTIVITY = 0.001` | `multiblock/reactor/MultiblockReactor.java:1586` | passive loss = `0.001 × external surface` |
| `PASSIVE_COOLING_TRANSFER_EFFICIENCY = 0.2`, `PASSIVE_COOLING_POWER_EFFICIENCY = 0.5` | `multiblock/reactor/ReactorLogic.java:471,474` | 20 % of the heat differential per tick, at 50 % power |
| basic variant: `getPartEnergyCapacity = 10_000`, `getEnergyGenerationEfficiency = 0.8`, `getMaxEnergyExtractionRate = 50_000` | `multiblock/reactor/variant/ReactorVariant.java` | buffer, efficiency, tap rate |
| energy buffer capacity = `partEnergyCapacity × partsCount × (powerMultiplier × efficiency)` | `MultiblockReactor.java:836` | 3×3×3 ⇒ 10 000 × 27 × 0.8 = **216 000 FE** |
| `FUEL_CAPACITY_PER_FUEL_ROD = 4 × 1000` | `multiblock/reactor/part/ReactorFuelRodEntity.java:50` | 4 ingots per rod |
| `STANDARD_SOLID_REACTANT_AMOUNT = 1000` (1 item = 1000 mB) | `api/reactor/ReactantMappingsRegistry.java:56` | one yellorium ingot = 1000 mB |
| Yellorium uses `FuelProperties.DEFAULT = (moderation 1.5, absorption 0.5, hardness 1.0, fission 0.01, fuelUnitsPerFission 0.0007)` | `api/reactor/FuelProperties.java`, `gamecontent/ReactorGameData.java:47` | fission maths |
| Yellorium reaction: `STANDARD_REACTIVITY = 1.05`, `STANDARD_FISSIONRATE = 0.01` | `api/reactor/Reaction.java:40-41`, `ReactorGameData.java:89` | reactivity exponent |
| `Moderator.AIR = (absorption 0.1, heatEfficiency 0.25, moderation 1.1, conductivity 0.05)` | `api/reactor/Moderator.java` | what the casing and interior air moderate with |
| irradiation travels `ttl = 4` blocks in each of the 4 directions perpendicular to the rod axis | `ReactorLogic.java:396-410` | radiation reach |
| config multipliers `fuelUsageMultiplier`, `powerProductionMultiplier`, `reactorPowerProductionMultiplier` default **1.0** | `config/General.java`, `config/Reactor.java` | no config file carried; defaults only |

### The tick, as the source has it (`ReactorLogic.update`)

1. **Irradiate** (only while the reactor is *active*) from **one** fuel rod per
   tick, round-robin: `rawRadIntensity = (fuel + waste/100) × 0.01`;
   `scaled = raw^1.05`, then `(scaled / controlRods)^1.05 × controlRods`, times
   `(100 − insertion)/100`; heat penalties
   `exp(-15·exp(-0.0025·fuelHeat))` and `1 − 0.95·exp(-10·exp(-0.0012·fuelHeat))`;
   `fuelUsed = 0.0007 × rawRadIntensity / fertilityModifier`.
   Fuel heat gains `10 × effectiveIntensity / fuelRodCount` °C, and each of the
   4 × 4 cells along the perpendicular plane absorbs
   `intensity × 0.1 × (1 − hardness)` (the AIR moderator), adding
   `0.25 × absorbed × 10` FE of environment heat.
2. **Decay**: `fertility -= max(0.1, fertility/20)`.
3. **Refuel**: the fuel accumulator converts whole mB of fuel into the same
   number of mB of waste.
4. **Fuel → reactor heat**: `energy = (fuelHeat − reactorHeat) × Σ rod transfer
   rate` (0.05 °C/FE per air-facing side).
5. **Reactor → coolant (passive)**: `e = (reactorHeat − 20) × 0.6 × internal
   surface × 0.2`; `generateEnergy(e × 0.5)`; the reactor loses `e`.
6. **Passive loss**: `max(1, (reactorHeat − 20) × 0.001 × external surface)`.

`WideEnergyBuffer.grow` clamps at the capacity.

### Reference trajectory (independent transcription, 3×3×3, one rod)

The upstream formulas above were transcribed a second time into a standalone
script (not the Rust port) to obtain expected values for the tests and the e2e.
3×3×3 basic reactor, one fuel rod in the 1×1×1 interior, one control rod on the
top face, insertion 0, 4000 mB of yellorium, passive cooling:

| tick | fuel heat °C | reactor heat °C | fuel mB | waste mB | FE made this tick |
|---:|---:|---:|---:|---:|---:|
| 1 | 57.63 | 21.55 | 4000 | 0 | 0.51 |
| 5 | 277.29 | 36.06 | 4000 | 0 | 5.01 |
| 10 | 529.65 | 66.25 | 4000 | 0 | 14.43 |
| 20 | 965.30 | 141.11 | 4000 | 0 | 37.79 |
| 40 | 1551.72 | 273.09 | 3999 | 1 | 78.97 |
| 100 | 2033.39 | 410.25 | 3998 | 2 | 121.77 |
| 200 | 2084.90 | 426.18 | 3995 | 5 | 126.74 |
| 400 | 2084.80 | 426.30 | 3989 | 11 | 126.78 |

Steady state: **≈126.8 FE/t** and **≈0.028 mB/t** of fuel (one ingot ≈ 35 700
ticks). That is the number the port must reproduce.

## Behaviours extracted (not code)

- Multiblock formation (`MultiblockReactor.isMachineWhole`): ≥1 control rod, ≥1
  controller, all control rods on the same face, every control rod's assembly
  (scanning inward) is one or more fuel rods ending on a casing, and the total
  fuel-rod count equals the sum of the assemblies (no loose fuel rods). One
  power-system type.
- Basic variant: max 5×5×5 outer (`ReactorVariant.Basic`), controller furthest
  from the centre of its face is the reference.
- Passive cooling is the default operational mode; the Reactor only generates
  while it is switched on in the controller, but stored heat keeps radiating
  after it is switched off.
- Fuel enters through a Solid Access Port (an inventory: ingots in, reactant
  out) and waste is ejected through the same port.
- The Active Forge Energy Power Tap pushes the buffer to whatever is connected,
  at most 50,000 FE/t.

## Slice 2: the energizer (2.4.9, the jar's own manifest version)

The jar's `META-INF/neoforge.mods.toml` says `version="1.21.1-2.4.9"` while the
file name says 2.4.28, and the jar's `EnergizerPartType` has **one**
`PowerPortFE` (the `ActivePowerPortFE` arrives in 2.4.27). The artefact wins:
slice 2 ports the 2.4.9 energizer. Upstream source read at tag `1.21.1-2.4.9`
(commit `df6d68c`): `gamecontent/multiblock/energizer/{MultiBlockEnergizer,
EnergizerPartType}.java`, `energizer/part/{AbstractEnergizerPowerPortEntity,
EnergizerPowerPortEntity}.java`, `energizer/variant/EnergizerVariant.java`,
`config/Energizer.java`, `datagen/recipe/EnergizerRecipesDataProvider.java`, plus
ZeroCore's `WideAmount`, `PowerPortHandlerForgeEnergy` and
`AbstractEnergyGeneratorMultiblockController`. The clone was deleted after the
findings; the jar stays as evidence.

| value | source | used |
|---|---|---|
| `getStorageCapacityPerBlock = MAX_VALUE / 30³` | `EnergizerVariant` | `u64::MAX / 27_000` |
| capacity = per-block × internal volume | `MultiBlockEnergizer.onMachineAssembled` | the same |
| `MULTIBLOCK_MAX_SIZE = 32`, `getMinimumPartsCount = 26` | `EnergizerVariant` | 3..32 per side, ≥26 shell parts |
| exterior = the mod's parts, interior = cells only | `MultiBlockEnergizer.isBlockGoodFor*` | the same |
| ≥1 controller | `isMachineWhole` | the same |
| inactive refuses insert and extract | `insertEnergy`/`extractEnergy` | the same |
| port direction default `Input`; input receives, output extracts | `AbstractEnergizerPowerPortEntity`, `PowerPortHandlerForgeEnergy` | the same |
| `WideAmount` is an unsigned long + fraction | ZeroCore `WideAmount` | `u64` buffer, `Tag::Long` |
| cell recipe needs anglesite/benitoite/magentite | `EnergizerRecipesDataProvider` | not carried (ore chain) |

## Where the rewrite differs (recorded again in `notes.md`)

- One fuel assembly, vertical, insertion fixed at 0: the control rod is the
  assembly cap, not a movable insert. Fine insertion, solid moderators and the
  guide book's reactor planner are gaps.
- Air moderation only (the port does not read solid moderator blocks).
- Fuel/waste heat and the energy buffer live in the controller's NBT; upstream
  splits them per part.
- The reactor's own energy capability is declared on the controller; upstream
  declares it on every part.
- No GUI: right-clicking the controller toggles it (upstream's GUI button), and
  `/bigreactors status` is the read-only harness view (upstream has no command).

## Slice: the reinforced turbine variant and the remaining parts (0.2.27)

Upstream source read at tag `1.21.1-2.4.27` (commit `f6cc651`, the clone at
`ports/_shared/upstream/bigreactors`): `turbine/variant/TurbineVariant.java`,
`turbine/TurbinePartType.java`, `turbine/part/TurbineCreativeSteamGenerator.java`,
`turbine/part/TurbineRedstonePortEntity.java`, `turbine/sensor/TurbineSensorType.java`,
`config/Turbine.java`, `turbine/TurbineLogic.java`, `turbine/TurbineData.java`.
The clone stays until the notes are written (this file is the record).

| value | source | used |
|---|---|---|
| `Basic`: box `Builder.create(5, 10)`, part FE 10_000, efficiency 0.8, extraction 50_000, charger 500, flow 1000, mB/blade 15, part tank 250 capped 10_000, blade mass 8, shaft mass 8, max speed 1000, drag 0.01 | `TurbineVariant.java` | the existing constants (unchanged) |
| `Reinforced`: box `Builder.create(1000)` so the config wins, part FE 20_000, efficiency 1.0, extraction 50_000_000, charger 25_000, flow 2000, mB/blade 25, part tank 500 capped 300_000, blade mass 10, shaft mass 10, max speed 2000, drag 0.01 | `TurbineVariant.java` | `TurbineVariant::Reinforced` in `src/runtime.rs` |
| `maxTurbineSize` default 32, `maxTurbineHeight` default 32 | `config/Turbine.java` | the reinforced box `[32, 32, 32]` |
| `BASIC_INVALID_PARTS = {ComputerPort}`: the basic variant refuses the computer port, the reinforced accepts it | `TurbineVariant.java` | the computer port stays unported (blocked, no peripheral surface), so the compatibility test is not exercised |
| `getBlockProperties = strength(3.0F, 6.0F)` basic, `strength(6.0F, 6.0F)` reinforced | `TurbineVariant.java` | the reinforced block declarations' hardness 6.0 |
| the creative steam generator fills the input fluid handler with `getMaxIntakeRateHardLimit()` every server tick, with the active check commented out | `TurbineCreativeSteamGenerator.java` | `fill_creative_steam` in `src/lib.rs` |
| the redstone port's sensor type, behaviour and threshold are set by GUI commands (`setNewSensorFromGUI`, `disableSensorFromGUI`); the default is `Disabled`; output sensors emit a redstone signal, input sensors drive the machine (`SetFromSignal`, `ToggleOnPulse`, …) | `TurbineRedstonePortEntity.java`, `TurbineSensorType.java` | the block is carried; the behaviour is a recorded gap: no GUI surface in this port |
| `TurbineLogic.update` applies no variant generation efficiency and no speed cap; the variant efficiency is used for the energy buffer capacity | `TurbineLogic.java`, `TurbineData.java` | the port keeps its calibrated 0.8/1.0 factor per variant (a deviation carried from 0.2.26) |

## Slice: the redstone port's sensor surface (0.2.28)

Upstream re-derived at tag `1.21.1-2.4.27` (`f6cc651`) for the sensor surface (the clone was
already deleted; the census with file:line lives in
`ports/_shared/evidence/bigreactors/redstone/gate-redstone.log` §8):
`turbine/sensor/TurbineSensorType.java:40-64` (seven sensors: Disabled, inputActive,
inputEngageCoils, inputFlowRegulator, outputRotorSpeed, outputEnergyAmount, outputCoolantAmount,
outputVaporAmount), `turbine/part/TurbineRedstonePortEntity.java` (:71-72 the 15/0 answer,
:99-108 the neighbour sample, :139 the 20-tick cadence, :257 the active test, :291-322 the GUI
set/disable), `TurbineRedstonePortBlock.java` (isSignalSource true, getSignal/getDirectSignal =
the port's answer), `TurbineSensorSetting.java` (the input actions), ZeroCore
`SensorBehavior.java:80-110` (onPulse, outputTest) and `AbstractSensorSetting.java:37-64`.

| behaviour | source | used |
|---|---|---|
| output answer 15/0, `outputTest` above/below/between | `TurbineRedstonePortEntity.java:71-72`, `SensorBehavior.java:96-110` | `RedstoneSetting::output_test` and `publish_redstone_output` |
| `inputActive` set/toggle | `TurbineSensorSetting.java` | `RedstoneSetting::input_action` |
| setting compound (sensor, behavior, v1, v2) | `AbstractSensorSetting.java:37-64` | the port BE's saved keys |
| GUI-only configuration | `TurbineRedstonePortEntity.java:291-322` | the `/bigreactors redstone` command (no screen here) |

The remaining sensors and the reactor's own redstone port stay recorded gaps in `notes.md`.

## Slice: the yellorite ores (0.2.34)

Upstream read at tag `1.21.1-2.4.27` (`f6cc65140a8abbfc87137f5c54fc641085f66048`), shallow clone
`ports/_shared/upstream/bigreactors` (deleted after the findings): `gamecontent/Content.java`
`:183-184` (the two ore registrations) and `:484-496` (`registerOreBlock`).

| value | source | used |
|---|---|---|
| `yellorite_ore`: `ModOreBlock(Properties.of().mapColor(YELLOW).sound(STONE).requiresCorrectToolForDrops().instrument(BASEDRUM).strength(3.0F, 3.0F), 0, 0)` | `Content.java:183,484-496` | coal-ore template, hardness/resistance 3.0, stone sounds, requires tool |
| `deepslate_yellorite_ore`: the same call with the same 3.0/3.0 strength and 0 xp (the deepslate name does not make it harder) | `Content.java:184` | the same declaration |
| xp dropped: 0 | `registerOreBlock(name, color, 0, 0)` | none (the pin's `break_experience` is name-based over vanilla ids, so a mod ore gets none anyway) |
| drops: silk touch -> the block, otherwise `raw_yellorium` with fortune `ore_drops` + explosion decay | the jar's `loot_table/blocks/{yellorite,deepslate_yellorite}_ore.json` | carried as 26.3 loot (`tool/can_silk_touch`, `modifier`) |
| both ores in `needs_iron_tool` and `mineable/pickaxe` | the jar's `data/minecraft/tags/block/` | the port's tags |
| worldgen: configured/placed features + biome modifiers | the jar's `worldgen/` and `neoforge/biome_modifier/` | carried in 0.2.36 (see the ore worldgen slice) |

## Slice: the anglesite and benitoite ores (0.2.35)

Upstream read at tag `1.21.1-2.4.27` (`f6cc65140a8abbfc87137f5c54fc641085f66048`), shallow clone
`ports/_shared/upstream/bigreactors` (deleted after the findings): `gamecontent/Content.java`
`:185-186` (the two ore registrations over `:484-497`), `datagen/loot/BlockSubProvider.java`
`:49-50`, `datagen/tag/BlockTagsDataProvider.java` `:46-50`,
`datagen/tag/ItemTagsDataProvider.java` `:33-44`, `datagen/client/GenericModelsDataProvider.java`
`:39-40` and the creative tab at `:1436`.

| value | source | used |
|---|---|---|
| `anglesite_ore`: `ModOreBlock(Properties.of().mapColor(ORANGE).sound(STONE).requiresCorrectToolForDrops().instrument(BASEDRUM).strength(3.0F, 3.0F), 3, 5)` | `Content.java:185,484-497` | coal-ore template, hardness/resistance 3.0, stone sounds, requires tool |
| `benitoite_ore`: the same call with `DyeColor.LIGHT_BLUE` and the same 3.0/3.0 strength and 3-5 xp | `Content.java:186` | the same declaration |
| xp dropped: 3-5 | the two-arg `registerOreBlock` overload delegates to `(name, color, 3, 5)` | none: the pin's `break_experience` is name-based over vanilla ids, so a mod ore gets none (deviation recorded in CONTENT.md) |
| drops: silk touch -> the block, otherwise `anglesite_crystal` / `benitoite_crystal` with fortune `ore_drops` + explosion decay | `BlockSubProvider.java:49-50`; the jar's `loot_table/blocks/{anglesite,benitoite}_ore.json` | carried as 26.3 loot (`tool/can_silk_touch`, `modifier`) |
| both ores in `mineable/pickaxe` and `needs_iron_tool` | the jar's `data/minecraft/tags/block/` | the port's tags |
| `c:ores/anglesite`, `c:ores/benitoite`, `c:ores`, and benitoite in `c:ores_in_ground/netherrack` | `BlockTagsDataProvider.java:46-50`, `ItemTagsDataProvider.java:33-44` | the `c:` tags are dropped like every common tag (namespace rule) |
| worldgen: configured/placed features + biome modifiers | the jar's `worldgen/` and `neoforge/biome_modifier/` | carried in 0.2.36 (see the ore worldgen slice) |

## Slice: the ore worldgen (0.2.36)

Upstream read at tag `1.21.1-2.4.27` (`f6cc65140a8abbfc87137f5c54fc641085f66048`), shallow clone
`ports/_shared/upstream/bigreactors` (deleted after the findings):
`loader/forge/gamecontent/worldgen/OreBiomeModifier.java`, `gamecontent/Content.java:1396-1417`,
and the jar's `data/bigreactors/worldgen/{configured_feature,placed_feature}/*.json` and
`data/bigreactors/neoforge/biome_modifier/*.json`.

| value | source | used |
|---|---|---|
| four configured features: `minecraft:ore`, size 9, `discard_chance_on_air_exposure` 0, one target each | the jar's `worldgen/configured_feature/{yellorite,yellorite_deepslate,anglesite,benitoite}_ore.json` | carried to `worldgen/feature/` in 26.3's flat shape |
| targets: yellorite -> `minecraft:stone_ore_replaceables`; deepslate -> `minecraft:deepslate_ore_replaceables`; anglesite -> `c:end_stones`; benitoite -> `c:netherracks` | the same files | the two `c:` targets become `minecraft:block_match` on `end_stone` / `netherrack` (the NeoForge tags hold exactly those blocks) |
| placement: count 5 (yellorite), 3 (deepslate), 10 (anglesite), 10 (benitoite); `in_square`; `height_range` uniform | the jar's `worldgen/placed_feature/*.json` | carried; the three-anchor height objects resolve to the `absolute` anchor at the pin, so they are normalized to it |
| the biome modifier appends the placed feature to `GenerationStep.Decoration.UNDERGROUND_ORES` of its biomes | `OreBiomeModifier.java:modify` | `neoforge:add_features` with `step: underground_ores` |
| custom codecs `bigreactors:oregen_yellorite` / `oregen_anglesite` / `oregen_benitoite` | `Content.java:1396-1417` | rewritten: the pin reads no custom biome-modifier type and skips such a file with a warning |
| anglesite's modifier also requires `BiomeTags.IS_END`, benitoite's `IS_NETHER` (yellorite's is always true) | `OreBiomeModifier.java:23-35` | the JSON biome tags are already `#minecraft:is_end` / `#minecraft:is_nether` / `#minecraft:is_overworld`, so the intersection is the tag itself |
