# Changelog

## 0.2.38 — 2026-12-24

The re-cut to Horizon `ee172b7` + horizon-mixins `4b21053b` (launcher 0.2.123, game 26.4.1) and the reprocessor's four remaining jar rows. The reprocessor now runs all five `bigreactors:reprocessor` recipes the jar carries: cyanite -> blutonium (water), blutonium -> ludicrite (1,000 mB cyanite fluid), ludicrite -> ridiculite (1,000 mB magentite fluid), ridiculite -> inanite (1,000 mB rossinite fluid) and benitoite -> insanite (2,000 mB rossinite fluid, 16 crystals), each 40 ticks at 25 FE/tick (1,000 FE) with the tank capped at 5,000 mB and the fluid injector accepting the mod's own fluids from their buckets. The glue adapts to the `ee172b7` SDK (block capability registrations use `block_capability_offer`; the removed `facing` fields dropped), the e2e harness points at `horizon-ee172b7` and game resources 26.4.1, and phases T7–T10 prove the four fluid rows in game from the mod's buckets (exact FE delta, tank drained, waste consumed, product in the output port), with `SELFTEST=reproc-fluid` inverting T7. The runtime grows to 147 tests (182 total). In game the whole carried suite passes on the re-cut package, the inverted `SELFTEST` leg fails as it must, and every screenshot is read-open, hashed and deleted.

## 0.2.37 — 2026-12-23

The re-cut to the campaign pin and the computer-port re-gate. The package is rebuilt at Horizon `c666da0` + horizon-mixins `4b21053b` (launcher 0.2.114, game 26.3); `src/lib.rs` adapts to the new SDK contract — the energy/fluid capability providers now receive the queried `BlockSide` and a `CapabilityOffer` (a small `offer_when_present` helper offers a handler only when the block really has its block entity), and the block container/energy declarations carry `facing: None`. Three turbine rotor-shaft parent models the item models' chain closes on (`basic/rotorshaft_z_4c.json`, `reinforced/rotorshaft_z_4c.json`, `turbine/rotor_shaft_z_4c.json`) are now carried, because `c666da0`'s package builder refuses a model parent that is not a file of the mod. `src/runtime.rs` is byte-identical (146 runtime tests, 181 total, unchanged), the README is brought up to date with 0.2.35/0.2.36 and the 0.2.37 version, and the reactor/energizer computer ports are re-gated at `c666da0`: no computer/peripheral hook, capability, trait, handle, function or type exists in the pin's SDK, so both stay `blocked(computer-peripheral-surface)`. In game the whole carried e2e suite passes unchanged (reactor, energizer, turbine, reprocessor, fluidizer, fluids, ores and worldgen; 9 frames read-open); the inverted `SELFTEST` leg fails as it must.

## 0.2.36 — 2026-12-22

The ores generate. The jar's four ore worldgen families are carried: the configured features (`worldgen/feature/`, `minecraft:ore` size 9 with no air-exposure discard), the placed features (`worldgen/placed_feature/`, the jar's count 5/3/10/10, `in_square` and height range) and the biome modifiers. The jar's own `bigreactors:oregen_*` modifier types are rewritten to `neoforge:add_features` (the only type the pin reads; upstream's `OreBiomeModifier` appends the placed feature to `UNDERGROUND_ORES`), so yellorite and deepslate yellorite generate in the overworld, benitoite in the nether and anglesite in the end. The jar's `c:end_stones` / `c:netherracks` targets become `minecraft:block_match` on end_stone / netherrack (the NeoForge tags hold exactly those blocks) and the three-anchor height objects are normalized to the `absolute` anchor the pin resolves. No Rust change. In game a fresh overworld chunk holds yellorite and deepslate yellorite ore, a nether chunk benitoite and the end island anglesite, and `/place feature bigreactors:yellorite_ore` places its blob in a stone cube; the inverted `SELFTEST=worldgen` leg expects no yellorite and fails as it must.

## 0.2.35 — 2026-12-22

The anglesite and benitoite ores. `anglesite_ore` and `benitoite_ore` join the carried content with the jar's blockstates, models, animated textures, item definitions, English names, creative-tab entries, pickaxe and `needs_iron_tool` tags, block declarations (coal-ore template; both are strength 3.0 upstream) and loot tables: without silk touch they drop `anglesite_crystal` / `benitoite_crystal` (fortune's `ore_drops` formula, explosion decay), with silk touch the block itself. No Rust change; worldgen placement stays not ported as its own family. In game both ores are placed, read back, and broken in survival with an iron pickaxe, each dropping at least one of its crystal, while a second stone control drops cobblestone and no crystal; the inverted `SELFTEST=ores2` leg expects no anglesite crystal and fails as it must.

## 0.2.34 — 2026-12-22

The yellorite ores. `yellorite_ore` and `deepslate_yellorite_ore` join the carried content with the jar's blockstates, models, animated textures, item definitions, English names, creative-tab entries, pickaxe and `needs_iron_tool` tags, block declarations (coal-ore template; both are strength 3.0 upstream) and loot tables: without silk touch they drop `raw_yellorium` (fortune's `ore_drops` formula, explosion decay), with silk touch the block itself. The jar's smelting/blasting `yellorium_from_ore` recipes are carried now that their input exists. No Rust change; worldgen placement stays not ported as its own family. In game both ores are placed, read back, and broken in survival with an iron pickaxe, each dropping at least one raw yellorium, while a stone control drops cobblestone and no raw yellorium; the inverted `SELFTEST=ore` leg expects no raw yellorium and fails as it must.

## 0.2.33 — 2026-12-21

The mod's ten fluids exist in the world. Each of yellorium, cyanite, blutonium, magentite, verderium, rossinite, cryomisi, tangerium, redfrigium and steam is declared with `declare_world_fluid` — the fluid, its flowing form, its world block and its bucket — with the jar's tint look files, so a bucket places a fluid, an empty bucket collects it, and a tank, pipe and bucket speak the same fluid. The pin derives the world block's id from the fluid, so the placed block reads `bigreactors:yellorium` where the jar names its blockstate `yellorium_fluid`. In game a yellorium bucket places its fluid on a stone face, an empty bucket collects it back (and places nothing on stone), and every one of the ten buckets places its own fluid block; the inverted `SELFTEST=fluids` leg fails as it must.

## 0.2.32 — 2026-12-19

The reactor's fluid access port. `reinforced_reactorfluidaccessport` joins the carried content (the jar carries no basic one) with its jar blockstate, block and item models and texture, item definition, block declaration, loot table, English name, creative-tab entry, pickaxe tag and the jar's steel-free crafting recipe, and registers as a reinforced reactor shell part. The port holds two 8,000 mB tanks: its input face exposes the fuel tank, which the reactor drains 1:1 as fuel, and its output face exposes the waste tank, which receives the reactor's ejected waste and pushes it to a neighbour. Right-click toggles input/output and `/bigreactors status` on the port reads both tanks. A water bucket is refused (water is not a fuel fluid). The 177-test baseline covers the port's membership, the interior refusal and the two-tank pull/emit rules; in game the port forms in a reinforced passive 3x3x3, refuses water, passes 1,000 mB of seeded yellorium fuel to the reactor and moves the reactor's 3,000 mB of waste out to an adjacent tank.

## 0.2.30 — 2026-12-18

The reactor's redstone port. `reactorredstoneport` joins the carried content in both variants (blockstates, models, textures, item definitions, loot tables, English names, creative-tab entries, pickaxe tags and the two steel-free crafting recipes) and its part is registered on both variants' block entities. The port carries the jar's whole `ReactorSensorType` list through the same sensor/behaviour model as the turbine port: the inputs `inputActive` (set or toggle), `inputSetControlRod` (set from the signal or its level, set/augment/reduce on a pulse) and `inputEjectWaste` (force an ejection on a pulse), and the outputs `outputFuelTemperature`, `outputCasingTemperature`, `outputFuelRichness`, `outputFuelAmount`, `outputWasteAmount`, `outputEnergyAmount`, `outputCoolantAmount` and `outputVaporAmount`, each with the above/below/between behaviours. An output sensor drives the block's redstone signal (15 while its test passes) and wakes its neighbours on change; an input sensor samples the power at the port and applies its action to the reactor's master controller at the end of the tick. The waste-ejection setting is now part of the reactor's state (`wasteeject`, Automatic by default, as upstream), set with `/bigreactors waste <pos> <automatic|manual>` because the jar sets it only through its controller GUI: the refuel cycle ejects waste only in Automatic mode, and the port's eject pulse forces it either way. `/bigreactors status` prints the setting.

## 0.2.29 — 2026-12-18

The redstone port's remaining sensors. The port's sensor set is now the jar's whole turbine list: the inputs `inputActive`, `inputEngageCoils` (engage or toggle the rotor bearing's inductor) and `inputFlowRegulator` (set the maximum steam intake from the signal, from its level, or by a pulse's set/augment/reduce), and the outputs `outputRotorSpeed`, `outputEnergyAmount` (the FE buffer as a percentage), `outputCoolantAmount` (the liquid tank) and `outputVaporAmount` (the gas tank). Each sensor takes exactly the behaviours upstream declares for it, and the flow regulator's rate is saved in the turbine's own data (`maxintake`) and clamped to the variant's hard limit, so it caps the steam a tick takes. One upstream defect is corrected: the flow regulator's pulse behaviours ran on any neighbour change, both edges, although they are the mod's OnPulse category - the port runs them on the rising edge only, as `ToggleOnPulse` already did upstream. `/bigreactors status` on the turbine now prints its maximum intake rate.

## 0.2.28 — 2026-12-17

The redstone port's sensor surface. The carried turbine redstone port (both variants) now behaves: its block entity keeps a sensor setting (sensor, behaviour, values), set with `/bigreactors redstone <pos> <sensor> <behavior> <value> [value2]` because the jar sets it only through a GUI this port has no screen for. The expressible subset is upstream's own list for two sensors: `outputRotorSpeed` with `ActiveWhileAbove`, `ActiveWhileBelow` and `ActiveWhileBetween`, and `inputActive` with `SetFromSignal` and `ToggleOnPulse`. An output sensor drives the block's redstone signal - 15 on every face while upstream's `outputTest` passes, 0 otherwise, with `is_signal_source` true so wire connects - and an input sensor samples the power reaching the port each tick, applying `setMachineActive` or toggling on the rising edge. The remaining sensors (inputEngageCoils, inputFlowRegulator, outputEnergyAmount, outputCoolantAmount, outputVaporAmount) and the reactor's redstone port stay recorded gaps. `/bigreactors status` on the port prints its setting. The 141-test baseline grows with the redstone tests.

## 0.2.27 — 2026-12-17

The reinforced turbine variant and the remaining turbine parts. The reinforced turbine's eight blocks join the carried content (housing, glass, controller, rotor bearing, rotor shaft, rotor blade, active fluid port, active FE power tap) with their jar models and textures, loot tables, English names, creative-tab entries and pickaxe tags, plus one obtainable crafting recipe each; the turbine charging port, redstone port and creative steam generator join in both variants. The turbine gains a variant model (`TurbineVariant`): the reinforced shell forms a box up to 32x32x32 at the config defaults (the basic stays 5x10x5), holds 20,000 FE a part at 1.0 generation efficiency and drains through a 50,000,000 FE/t power tap (the basic: 10,000 x 0.8, 50,000), takes 2,000 mB of steam a tick, 25 mB a blade, a 500 mB a part tank capped at 300,000 mB, and a rotor of mass 10 blades and 10 shafts. The charging port charges its input item from the turbine's buffer at the variant's rate (basic 500, reinforced 25,000 FE/t) and ejects to its output slot; the creative steam generator fills the input tank every tick. The redstone port's block is carried, but its sensor type and threshold are set only through its GUI, which this port has no screen for: recorded as a gap rather than an invented fixed sensor. `/bigreactors status` now reads the turbine's variant, extraction rate and charging-port count. The 135-test baseline grows with the reinforced variant's runtime tests.

## 0.2.26 — 2026-12-16

The turbine and the reactor's active (steam) mode. The basic turbine's eight blocks join the carried content (housing, glass, controller, rotor bearing, rotor shaft, rotor blade, active fluid port, active FE power tap) with their jar models and textures, loot tables, English names, creative-tab entries and pickaxe tags, plus their eight crafting recipes; the reinforced reactor active fluid port joins the reactor with its jar recipe. The turbine is the jar's 3..5 x 3..10 x 3..5 box: a shell of its parts with exactly one controller and one rotor bearing, a rotor of shafts and blades running from the bearing to the far shell, and coil blocks (vanilla iron/gold/copper/netherite storage blocks) around it forming the inductor. Steam enters through the fluid port, spins the rotor (lift from the blades and steam, drag from the rotor's mass and the inductor), and the engaged inductor converts the rotor's kinetic energy into FE, buffered in the controller (10,000 FE per part x 0.8 efficiency) and drained through the power tap. The reactor's active mode is the other half: a reinforced fluid port in a formed reactor's shell makes it boil water into steam instead of making FE, sharing the water/steam tank pool with the port (water in, steam out). The turbine can be switched on and off at its controller and its inductor engaged or disengaged at the bearing; `/bigreactors status` reads every part. No change to the earlier machines; the 135-test baseline (120 in 0.2.25) grows with the turbine and steam tests.

## 0.2.25 — 2026-12-16

The fluidizer. The jar's seven fluidizer blocks join the carried content (casing, glass, controller, solid injector, fluid injector, output port, power port) with their jar models and textures, loot tables, English names, creative-tab entries and pickaxe tags, plus their seven crafting recipes. The machine is the jar's 3..16 block box (config defaults): a shell of fluidizer parts around an air interior with exactly one controller, at least one output port and power port, and the injector rule (one or two solid injectors, or two fluid injectors). The controller owns on/off, a 50,000 FE buffer (the power port answers it, one insert call capped at 1,000 FE), and an output tank sized interior x 4,000 mB (the output port answers it, output only). The eight solid rows run (ingot -> 1,000 mB, block -> 9,000 mB of the matching fluid at 40 ticks x 25 FE x the result's multiplier) and the four distinct solid mixing rows (80 ticks); the mod's own fluids are declared so the tank can hold them. The four fluid mixing rows are not carried: no fluid container item exists in this port for the mod's fluids, so nothing could feed the fluid injectors in game. No change to the reactor, energizer or reprocessor; the 109-test baseline grows with the fluidizer's tests.

## 0.2.24 — 2026-12-16

The reprocessor. The jar's eight reprocessor blocks join the carried content (casing, glass, controller, waste injector, fluid injector, output port, power port, collector) with their jar models and textures, loot tables, English names, creative-tab entries and pickaxe tags, plus their eight crafting recipes. The machine is the jar's fixed 3x7x3 box: a shell of reprocessor parts around an air interior with exactly one controller, waste injector, fluid injector, output port, power port and collector (the collector on the bottom face). The controller owns the machine state: on/off, a 5000 FE input buffer (the power port answers it), a 5000 mB input tank (the fluid injector answers it, bucket interaction included), a 40-tick operation at 25 FE a tick, one waste input slot and one output slot. The water reprocessing row is carried (2 cyanite ingots + 1000 mB water -> 1 blutonium ingot); the jar's other four rows need the fluids the fluidizer makes and are recorded blocked(fluidizer-fluids) rather than carried untested. The turbine and the fluidizer are their own machines slices. No change to the reactor or energizer; the 99-test baseline grows with the reprocessor's runtime tests.

## 0.2.23 — 2026-12-16

Anglesite and benitoite crystals, the energy core, and the energizer cell/core recipes. anglesite_crystal, benitoite_crystal and energycore join the carried items (diamond template, jar generated models and textures, English names, creative-tab entries). The jar's two shaped energizer recipes are now carried with direct ids for their common tags: the energy core (anglesite, redstone blocks, magentite blocks, ender eye) and the energizer cell (benitoite, gold blocks, iron blocks, energy core) — the cell recipe the jar carries against the previously recipe-less cell block, craftable now that every ingredient is carried. No Rust logic changes; the 99 baseline tests and every earlier reactor and energizer behaviour are unchanged. The anglesite/benitoite ore blocks and their worldgen are gated separately (configured/placed features and biome modifiers need their own surface decision; no placement is invented), and the computer ports remain blocked(computer-peripheral-surface), re-gated short this slice.

## 0.2.22 — 2026-12-16

The remaining reactant metals. ludicrite, ridiculite, inanite and insanite ingots join the carried items (diamond template, jar generated models and textures, English names, creative-tab entries) and their four storage blocks join the carried blocks on the coal block template with jar cube models and textures, loot tables (dropping themselves), English names, creative-tab entries and pickaxe tags, following the storage pattern of 0.2.15 to 0.2.21 part for part — except that no crafting recipes are carried for these four metals, because the jar has none: its only ludicrite/ridiculite/inanite/insanite recipes are turbine recipes (the turbine is not ported) and reprocessor recipes (also not ported). Inventing storage recipes would be dead data of a new kind, so the pairs are give-able only, like the energizer cell. No Rust logic changes; the 99 baseline tests and every earlier reactor and energizer behaviour are unchanged. The reprocessor/fluidizer/turbine machines, fluids and ores stay gaps, and the computer ports remain blocked(computer-peripheral-surface), re-gated short this slice.

## 0.2.21 — 2026-12-16

The magentite storage pair. magentite_ingot joins the carried items (diamond template, jar generated model and texture, English name, creative-tab entry) and magentite_block joins the carried blocks on the coal block template with its jar cube model and texture, loot table (dropping itself), English name, creative-tab entry and pickaxe tag, following the storage pattern of 0.2.15 to 0.2.20. Its two jar shapeless recipes are carried: nine magentite ingots craft one magentite block and one magentite block unpacks to nine magentite ingots. No Rust logic changes; the 99 baseline tests and every earlier reactor and energizer behaviour are unchanged. The magentite ingot is obtainable only by give until the reprocessor/fluidizer are ported (the energizer-cell precedent); the magentite fluid and bucket and the fluidizer magentite recipes stay gated, ludicrite stays unported (the jar carries no ludicrite storage recipes to prove), and the computer ports remain blocked(computer-peripheral-surface), re-gated short this slice.

## 0.2.20 — 2026-12-16

The blutonium storage pair. blutonium_ingot joins the carried items (diamond template, jar generated model and texture, English name, creative-tab entry) and blutonium_block joins the carried blocks on the coal block template with its jar cube model and texture, loot table (dropping itself), English name, creative-tab entry and pickaxe tag, following the storage pattern of 0.2.15 to 0.2.19. Its two jar shapeless recipes are carried: nine blutonium ingots craft one blutonium block and one blutonium block unpacks to nine blutonium ingots. No Rust logic changes; the 99 baseline tests and every earlier reactor and energizer behaviour are unchanged. The blutonium ingot is obtainable only by give until the reprocessor is ported (the energizer-cell precedent); the reprocessor and fluidizer blutonium recipes and the blutonium fluid stay gated, and the computer ports remain blocked(computer-peripheral-surface), re-gated short this slice.

## 0.2.19 — 2026-12-16

The raw yellorium family. raw_yellorium joins the carried items (diamond template, jar generated model and texture, English name, creative-tab entry) and raw_yellorium_block joins the carried blocks on the coal block template with its jar cube model and texture, loot table (dropping itself), English name, creative-tab entry and pickaxe tag, following the storage-block pattern of 0.2.15 to 0.2.18. Its four jar recipes are carried: nine raw yellorium craft one raw block and one raw block unpacks to nine (both shapeless), and one raw yellorium smelts in a furnace and blasts in a blast furnace into one yellorium ingot. No Rust logic changes; the 99 baseline tests and every earlier reactor and energizer behaviour are unchanged. Yellorite ore and worldgen are not carried (no ore invented), the reprocessor cyanite-to-yellorium loop stays gated on the fluid/reactant surface, and the computer ports remain blocked(computer-peripheral-surface), re-gated short this slice.

## 0.2.18 — 2026-12-16

The yellorium storage block. yellorium_block joins the carried content on the coal block template with its jar cube model and texture, loot table (dropping itself), English name, creative-tab entry and pickaxe tag, following the cyanite storage block of 0.2.17 part for part. Its two jar shapeless recipes are carried: nine yellorium ingots craft one yellorium block and one yellorium block unpacks to nine yellorium ingots. No Rust logic changes; the 99 baseline tests and every earlier reactor and energizer behaviour are unchanged. The reprocessor cyanite-to-yellorium loop is not carried (it needs the fluid/reactant surface), and the computer ports stay blocked(computer-peripheral-surface), re-gated short this slice.

## 0.2.17 — 2026-12-15

The cyanite storage block. cyanite_block joins the carried content on the coal block template with its jar cube model and texture, loot table (dropping itself), English name, creative-tab entry and pickaxe tag, following the graphite storage block of 0.2.15 part for part. Its two jar shapeless recipes are carried: nine cyanite ingots craft one cyanite block and one cyanite block unpacks to nine cyanite ingots, so the cyanite the reactor ejects in 0.2.16 stores and unpacks nine-to-one. No Rust logic changes; the 99 baseline tests and every earlier reactor and energizer behaviour are unchanged. The reprocessor cyanite-to-yellorium loop and the computer ports stay gaps (the computer ports remain blocked on a missing pin surface, re-gated short this slice).

## 0.2.16 — 2026-12-15

Waste ejection. The solid access port gains its output slot: the controller tick now ejects waste before taking fuel (upstream refuel cycle, automatic by default), whole cyanite ingots at 1000 mB each into the port output slot, deducting exactly 1000 mB per ingot the slot really took. An output slot holding a full stack or any other item emits nothing and the waste stays in the tank, as upstream emitReactant does. The port status line gains the output contents. bigreactors:cyanite_ingot is carried (diamond template, jar model and texture, lang, creative tab); the cyanite storage block and its recipes are not carried yet. A reactor whose shell holds no access port ejects nothing: its waste stands intact however long it burns, and putting the port back resumes ejection at exactly 1000 mB per ingot with the burn frozen.

## 0.2.15 — 2026-12-15

Re-cut to the current campaign pin (Horizon 7ec3f5b) and the graphite storage block. graphite_block joins the carried content on the coal block template with its jar cube model and texture, loot table (dropping itself), English name, creative-tab entry and pickaxe tag. Its four jar recipes are carried: nine graphite ingots craft one graphite block and one graphite block unpacks to nine graphite ingots (both shapeless), and a coal block smelts in a furnace and blasts in a blast furnace into one graphite block, the two coal-block cooking recipes dropped as dead data in 0.2.2 because their result was not carried. The computer ports stay blocked: the new pin's surface has no computer or peripheral trait or capability, re-gated this slice. No Rust logic changes; the reactor and energizer behaviour is unchanged at the new pin.

## 0.2.14 — 2026-12-13

The energizer status display. energizerstatus joins the energizer shell as a status-display part (upstream EnergizerPartType.StatusDisplay): a 3x3x3 energizer with a status display in place of a casing block still holds 26 shell parts and one cell at the unchanged capacity (683212743470724 FE), a status display inside the shell is refused (the interior is energy cells only), and a reactor part in the shell is refused as a hole, since the energizer has the one variant and every part must be an energizer part. The display is a plain part upstream (an empty block entity with no tick, container or energy capability, and no dedicated model or recipe in the jar; the energizer model builder falls back to the casing model), so this port carries it on the beacon template with the already-carried casing model and no slots, and its readout goes through /bigreactors status: the display line reads the master controller exact energy, capacity and active state, before a charge (0 FE) and after one frozen by cutting the tap and switching the machine off. The block carries its jar loot table (dropping energizerstatus, as the jar declares), English name, creative-tab entry and pickaxe tags.

## 0.2.13 — 2026-12-13

The energizer charging port. energizerchargingportfe joins the energizer shell as a charging-port part (upstream EnergizerPartType.ChargingPortFE): a 3x3x3 with a charging port in place of a casing block still holds 26 shell parts and one cell at the unchanged capacity (683212743470724 FE), a charging port inside the shell is refused (the interior is energy cells only), and a reactor charging port in the energizer shell is refused as a hole, since the energizer has the one variant and every part must be an energizer part. The port carries an input slot and an output slot: while the energizer is active its master tick offers the input item the gate charger rate through the item energy capability and spends only the FE the item actually took, a full item ejects to the output slot, a right-click ejects by hand, and an item with no energy handler is left alone. The gate rate is EnergizerVariant.getChargerMaxRate, which returns the maximum extraction rate (WideAmount.MAX_VALUE, identical in the jar tag 2.4.9 and the 2.4.27 line, so there is no finite per-tick cap and no tag discrepancy on this machine); upstream never calls it, and the port applies it saturated as the per-port cap, so the buffer and the item's own receive limit bound the offer. The block carries its jar cube model and texture, loot table (dropping the energizerchargingport_fe item, as the jar declares), English name, creative-tab entry and pickaxe tags, plus the jar charging recipe (energizer casing, iron ingots, a redstone block and a lapis block) with direct ids in place of the common tags. Exact fill increments are proven in game on a harness battery item (upstream ships no FE item for an energizer alone to charge; the harness copy registers one and the shipped package does not).

## 0.2.12 — 2026-12-13

The reactor charging ports. basic_reactorchargingportfe and reinforced_reactorchargingportfe join the shell as same-variant charging-port parts (upstream ReactorPartType.ChargingPortFE, counted among the attached power taps): a 3x3x3 with a charging port in place of the tap still holds 27 parts at the unchanged capacity (216,000 FE basic, 810,000 FE reinforced), wrong-variant charging ports refuse the shell and restore, and a charging port inside the shell or as a fuel-assembly base is refused. Each port carries an input slot and an output slot: the master controller offers the input item the variant charger rate (250 FE/t basic, 25,000 FE/t reinforced) through the item energy capability and spends only the FE the item actually took, a full item ejects to the output slot, a right-click ejects by hand, and an item with no energy handler takes nothing and stays. Two upstream defects are fixed rather than copied: the variant charger rate is defined but never called upstream (the port applies it as the per-port cap, which the briefed rates name), and the upstream handler deducts the offered transfer instead of the accepted one near a full item. Both ports carry their jar cube models and textures, loot tables, English names, creative-tab entries and pickaxe tags, plus the jar charging recipes (lapis-redstone-glass around the own-variant active tap) with direct ids in place of the c:glass_blocks tag. Exact charge increments are proven in game on a harness battery item (upstream ships no FE item for a reactor alone to charge; the harness copy registers one and the shipped package does not).

## 0.2.11 — 2026-12-13

The reactor glass blocks. basic_reactorglass and reinforced_reactorglass join the shell as same-variant glass parts (upstream ReactorPartType.Glass): the formation scan counts a glass shell block as a part like casing, so a 3x3x3 with a glass panel still holds 27 parts at the unchanged capacity (216,000 FE basic, 810,000 FE reinforced) and steadies at the same predicted rates (126.8 FE/t basic, 158.5 FE/t reinforced). Glass is exterior-only: a glass block strictly inside the shell is refused, wrong-variant glass refuses the shell as upstream isPartCompatible does, and glass is not a valid fuel-assembly base (only casing ends an assembly, upstream validateFuelAssembly). Both blocks carry their jar single-variant model and texture, loot table, English name, creative-tab entry and pickaxe tags, plus the jar glass recipes (glass-casing-glass shaped, and the shapeless casing recycle) with direct ids in place of the c:glass_blocks tag. The connectivity model variants (the facings glass_c* models) are carried as the single glass_c0 form, the same simplification the casing already uses.

## 0.2.10 — 2026-12-13

The reinforced reactor variant. Six more blocks (reinforced casing, controller, fuel rod, control rod, solid access port and active FE power tap) join the basic set, with their jar models and textures, loot tables, English names and creative-tab entries. The shell's variant is read from its blocks: a mixed basic/reinforced shell does not form, as upstream's isPartCompatible refuses the other variant's parts. Design and the shape scan are parameterised by variant instead of the basic constants: reinforced parts hold 30,000 FE at generation efficiency 1.0 (basic: 10,000 at 0.8) and extract at 50,000,000 FE/t (basic: 50,000); the reinforced tap buffers one tick of that rate. Max size follows the gated config defaults (maxReactorSize 32, maxReactorHeight 48, so Reinforced's Builder.create(1000) resolves to 32x48x32; basic stays 5x5x5). A reinforced 3x3x3 at 4,000 mB holds 810,000 FE (30,000 x 27 x 1.0) and steadies at the predicted 158.50 FE/t burning the same 11 mB in 400 ticks as basic (the heat trajectory is efficiency-independent; only generated FE scales), heats 426.3 and 2084.8. The basic 3x3x3 still reproduces 126.8 FE/t in the same run, and status gains a variant field. Two reinforced recipes are carried (controller and active tap, the steel-free jar patterns); the steel-gated casing/fuel-rod/control-rod/access-port recipes are not carried until the steel chain exists, so those blocks are give-able like the energizer cell. The glass, fluid ports, passive tap and charging/redstone/computer ports stay gaps, as do fluids and active cooling.

## 0.2.9 — 2026-12-13

Solid moderators. The formation scan now reads the block in every interior cell the radiation crosses, and a registered moderator contributes its own upstream constants per crossed cell: absorption, heat efficiency and moderation in the irradiation walk, and heat conductivity on the fuel-rod faces in the fuel-to-reactor coefficient. The status line gains a moderators count. The vanilla members of the registered storage-block tags are mapped by direct block id (iron, gold, diamond, emerald, copper and netherite blocks, ice and glass) with the constants upstream registers for their tags; other mods blocks in those tags and fluid moderators are not wired. On a 5x3x5 reactor with one rod at 4,000 mB the air-only steady rate is the predicted 145.80 FE/t, and filling the eight crossed interior cells with iron blocks moves it to the predicted 295.37 FE/t at the same fuel burn (measured 292.5 FE/t in game, heats 216.4 and 401.6 against predicted 216.6 and 402.0); the book 3x3x3 still reproduces 126.8 FE/t air-only. A 3x3x3 cannot hold a moderator arrangement (its only interior cell is the fuel rod), which is why the proof geometry is 5x3x5.

## 0.2.8 — 2026-12-13

Control-rod insertion. The command bigreactors insertion at a controller takes a value from 0 to 100 (clamped, operator level 2, like status) and sets it on the reactor's master controller, for every assembly together — upstream's set-all setter, in place of its GUI slider. The simulation scales both the heat-effective radiation and the raw intensity that drives fuel use by (100 - insertion) / 100, exactly as upstream ReactorLogic does, so fuel burn falls with the same factor. On the book's 3x3x3 at 4,000 mB: insertion 50 steadies at the unit-test-predicted 90.29 FE/t (not half of 126.8, because the heat penalties ease as the reactor cools to about 309 degrees) and burns 5 mB in 400 ticks instead of 11; insertion 100 burns no fuel at all while the stored heat radiates away as FE and both heats fall toward ambient; insertion 0 reproduces 126.8 FE/t. Status gains an insertion field. Differing insertion values per assembly are not ported (blocked on a per-fuel-rod control-rod link the port's aggregated tick does not have).

## 0.2.7 — 2026-12-12

One master per reactor. A reactor whose shell holds several controllers used to simulate once per controller, each in its own saved compound, so two controllers made about 253.6 FE/t and burnt fuel twice as fast from a second tank. Now the reactor runs the rule the energizer already runs: the lowest controller of the shell is the master, only it ticks, and every other controller is the same control surface (a click on any of them switches the one machine, and status and the receive face read the master's state). The two-controller 3x3x3 therefore stays at one simulation, about 126.8 FE/t and 0.028 mB/t, read from both controllers.

## 0.2.6 — 2026-12-12

Re-cut to Horizon pin 11cd4438 (mixins e59da909 unchanged) from the retired 0a875da pin, whose SDK assets answer 404. Version and pin only: runtime and glue unchanged, gaps stay open verbatim.

## 0.2.5 — 2026-11-21

Council review findings on PR #1501 (one record, one visit, membership on access; plus the
0.2.1 partial-fuel follow-up). All four were real and are fixed.

- **One formation record per machine.** The cache stored `Result<T, String>` and cloned the whole
  record for **every controller** of a machine (`Formations::insert`); a 32³ energizer's shell can
  be 5,768 controller/port blocks, so 0.2.4 held 5,768 × 5,768 coordinates ≈ **381 MiB**. The
  answer is now `Result<Arc<T>, Arc<str>>` and the hand-written `Proven::clone` copies two `Arc`s:
  one record per machine, shared by every controller and every port it answers through. A port's
  capability lookup is the same cache hit a controller's tick gets, because a scan now registers
  for the machine's controllers **and** its ports.
- **Ports are visited once per machine per tick.** Every controller used to walk every port (and
  wrote `cx/cy/cz` into each one even while the machine was off): a controller/port split cost
  N × P visits — over 8 million on a 32³ shell. The machine's tick now runs on one **master
  controller** (the lowest coordinate) and `visit_machine_ports` claims the machine once per level
  tick, so the cost is P; a switched-off machine walks nothing. `announce_port` is deleted.
  Status gains `visits=`, the ports the machine served in the last tick.
- **Membership on port access.** A port answered from the controller coordinates it remembered plus
  the controller's `formed` byte, so after a machine was rebuilt smaller around the same controller
  a detached old port still reached the energy buffer. The port now floods the formation **from its
  own position** and must be in the current shape: not a member → 0 capacity, 0 accepted. The saved
  coordinates, the `formed` bit and the saved `capacity` are gone; an off machine reports 0 both
  ways, as upstream's inactive machine refuses both.
- **Partial fuel take (0.2.1 follow-up).** The access port cleared its whole stack and the reactor
  dropped what did not fit. `Reactor::ingots_that_fit` now bounds the take to whole ingots of the
  tank's remaining room and `take_fuel` writes the remainder back into the slot with
  `ItemStack::split`.
- **Any controller is the control surface**: a click toggles the machine's master, so a second
  controller shows and switches the same machine.
- **Verified**: 62 tests (the two unit reds: 4 deep copies → 0, and 8 visits → 2);
  `fits` against the pin (`made for`) and against `0b14f8a` (`fits`); in game a 4-ingot stack into
  3,000 mB of room leaves three ingots in the port, a 5³ → 3³ rebuild leaves the old port
  `not formed` and the buffer at 0 while the tap beside it offers 15,470 FE (the new port then
  charges 1,109 → 25,910), and a two-controller machine reads `visits=2` on and `visits=0` off.
  The same three phases against the delivered 0.2.4 package fail.

## 0.2.4 — 2026-11-20

The tick's scan budget now covers capability scans (registry review finding).

- **A capability call made inside a level tick is charged to the tick.** An
  energizer's push asks each neighbour for its `capacity`, and a reactor's receive
  face asks for its own when it accepts FE; both went through the one-scan path and
  never touched `SCANS_PER_TICK`, so a tick could run one fresh box walk per
  neighbour on top of its bounded share. `level_tick_pre` now opens the tick's
  window and `level_tick_post` closes it after the tap pushes, and `ScanBudget`
  charges an in-tick capability scan to the same share as the machines' own ticks.
- **Nothing changed outside a tick**: a click, a command and a capability call
  still cost one scan, so a player's readout is never refused.
- **A budget refusal is a pause**: the capability answers 0 capacity / 0 accepted
  (nothing moves into an unproven shape) and the machine is re-proven on a later
  tick; the machine's own tick does not simulate either.
- **The status readout gains `scans=`**: the busiest level tick's fresh-scan count
  since the last read (a diagnostic like `t=`). A paused machine and a broken one
  answer a capability call the same way, so this is how the game leg proves the
  bound.
- **Verified in game**: five machines invalidated in one tick run four fresh scans
  with the fix and **seven** with only the policy reverted (the counterfactual leg);
  an energizer serves two adjacent reactors; five status reads outside a tick are
  still free; all five machines recover.

## 0.2.3 — 2026-11-20

Bounded tick cost for the formation scan (registry review finding).

- **A block change no longer drops every machine's formation.** Each controller
  keeps the proof of its machine's shape with the box that proof depends on; a
  committed block change drops only the proofs it can touch — a change inside the
  box (the shell or the interior) always, a machine part in the one-block ring
  because it can join the connected component and grow the box, and nothing
  further out. An unrelated break now leaves every controller's scan standing, so
  a busy world no longer makes every reactor and energizer re-walk its box every
  tick.
- **One scan answers a whole machine.** The scan names every controller of the
  component, so a reactor with two controllers is scanned once, not once per
  controller.
- **Total work per tick is bounded.** At most four fresh formation scans run in a
  level tick (`SCANS_PER_TICK`), refilled at `level_tick_post`; a scan that
  starts always finishes. A machine the budget cannot reach reports "not formed
  (the shape is waiting to be re-checked)" for that tick instead of running on a
  shape nothing re-checked — a pause, never stale energy.
- **A world change clears the proofs** (`world_lifecycle`), not only the tap
  queue.
- **Verified in game**: the energizer's readout is unchanged by a break two blocks
  outside its shell, and a broken casing is re-proven as "not formed (the shell
  has a hole in it)" and forms again when the casing is replaced (phases E8/E8b).

## 0.2.2 — 2026-11-20

The energizer, plus the recipe, tag and loot defects the parity rule exposed.

- **The energizer**: `energizercasing`, `energizercell`, `energizercontroller` and
  `energizerpowerportfe` (the jar's item id is `energizerpowerport_fe`) form a 3..32
  block box of casing around an interior of energy cells, with at least one
  controller. Capacity is the jar's `u64::MAX / 30³` per interior block (a 3×3×3
  holds 683,212,743,470,724 FE; a 5×5×5 holds 27×). The controller's right-click
  switches it on or off; the power port's right-click toggles input/output. An
  input port accepts a neighbour's FE into the machine, an output port pushes it
  out; an off machine refuses both. No GUI (upstream's two buttons are the
  right-clicks).
- **The reactor's controller is a receive face**: another machine's port can push
  FE into the reactor's buffer (upstream exposes the buffer on every part);
  extraction stays on the active tap. The tap no longer pushes into the reactor's
  own parts.
- **The nine carried shaped recipes now craft in game** with their declared id and
  count, and consume their ingredients; the four graphite smelting/blasting
  recipes cook. The `c:` common tags the jar's recipes name never resolve in
  Horizon (it mounts only the package's own namespace), so the recipes use direct
  item ids. The two `graphite_from_coalblock` recipes are dropped: their result
  block is not carried.
- **The ten blocks drop themselves**: they were not in
  `minecraft:mineable/pickaxe`, so `requires_tool` made every break harvest
  nothing; the vanilla tags are now declared.
- **Verified in game** end to end: content, all recipes, loot, the reactor's
  phases and the energizer's formation/charge/output, with a control leg and both
  counterfactuals (`SELFTEST=1`, `NEGATIVE=1`).

## 0.2.0 — 2026-11-18

The SDK package. Horizon's mod-API merge (#16941, launcher ≥ 0.2.70) retired the
`.hnmod` container, so this release republishes the same slice as one flat
`.hmod` — code and content in the same package.

- **Supersedes 0.1.0, submitted as PR #796 and closed by the 2026-11-18 format
  purge** ("republish this as a native `.hmod` with the SDK from the next
  Nightly"). This is a new version, not a patch of that submission.
- `src/runtime.rs` is **byte-identical** to the 0.1.0 file
  (sha256 `ffac1b95…05da8`): the simulation, the formation rule and their 20
  tests carry over unchanged.
- The glue is rewritten against the SDK's typed hooks: three `BlockEntityPart`s,
  `Registrar::block_container` for the access port, `Registrar::block_energy` for
  the power tap, `Hooks::right_click_block`, `Hooks::register_commands` /
  `run_mod_command`, `Hooks::level_tick_post` and `Hooks::world_lifecycle`.
- The embedded-content helper is gone: `assets/` and `data/` live in the package,
  so one install carries the six blocks, the two ingots and the code.
- **No in-game run for this version**: the SDK compiles code mods only through
  `horizon-launcher native-build`, and no launcher binary is installed on this
  machine. `tools/e2e.sh` is rewritten for that flow and refuses to start without
  `GAME`; the 0.1.0 run is the behaviour evidence (same `runtime.rs`, same glue).

## 0.1.0 — 2026-11-10

First release: the basic passive reactor (6 blocks, 2 items, the upstream
simulation, the energy tap, `/bigreactors status`), submitted as PR #796 in the
retired `.hnmod` format.
