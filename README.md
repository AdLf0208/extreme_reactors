# Extreme Reactors for Horizon — slice 1

A native Horizon port of **Extreme Reactors 2.4.28** (`ZeroNoRyouki/ExtremeReactors2`,
MIT), the mod ATM10 ships as `bigreactors`. This is a **partial port**: it
implements the basic passive **Reactor** and the **Energizer** end to end and
records the rest as gaps.

Local-only for now: MIT allows derivatives, but publishing needs the maintainer's
approval (`ARCHITECTURE.md` §8).

## The package

One flat **`.hmod`** (`bigreactors.hmod`), the SDK format of 2026-11-18: content and
code in one package, so nothing else has to be installed.

```text
horizon-mod.toml     the only manifest: id, version 0.2.38, api 0.2, the [native] pins
Cargo.toml           one crate; the only dependency is horizon-mod-api from .horizon/sdk/
src/lib.rs           the one #[mod_api::horizon_mod] impl Hooks (glue and Parts)
src/runtime.rs       the pure reactor, energizer, turbine, reprocessor, fluidizer and redstone logic, 147 tests
assets/bigreactors/  carried blockstates, models, textures, item definitions and lang
data/bigreactors/    carried block/item declarations, loot, recipes, a creative tab
data/c/              the c:ingots/yellorium and c:ingots/graphite item tags
LICENSE, LICENSE-NOTICE.md, icon.png
```

## What works

- **Build the book's first reactor**: a 3×3×3 (3 to 5 on each side) box of
  `basic_reactorcasing` with `basic_reactorcontroller`, `basic_reactorfuelrod`,
  `basic_reactorcontrolrod` on the top face above the rod,
  `basic_reactorsolidaccessport` and `basic_reactorpowertapfe_active`.
- **Right-click the controller** to switch the reactor on or off (upstream's GUI
  button). A shape that does not form tells you why. A shell with several
  controllers still simulates once, on its master (the lowest controller);
  every controller reads and switches that one machine.
- **Fuel** goes in through the Solid Access Port: one yellorium ingot is
  1,000 mB. The port's slot is a real container, so hoppers work.
- **The reactor runs the upstream simulation**: radiation, fuel heat, reactor
  heat, passive cooling and the FE buffer, with the mod's own constants. A 3×3×3
  with one fuel rod settles at **≈126.8 FE/t** and **≈0.028 mB of fuel per tick**
  (one ingot is about 35,700 ticks) at **≈426 °C**.
- **The power tap** is a real `horizon:energy` block buffer (the SDK's energy
  capability), filled from the reactor and pushed to whatever is beside it,
  50,000 FE/t.
- **Build an energizer**: a 3 to 32 block box of `energizercasing` around an
  interior filled with `energizercell`, with `energizercontroller` and at least
  one `energizerpowerportfe`. Its capacity is the jar's per-block amount times the
  interior volume: a 3×3×3 (one cell) holds **683,212,743,470,724 FE**, a 5×5×5
  (27 cells) 27× that.
- **Charge and discharge it**: right-click the controller to switch it on or off;
  right-click the power port to toggle **input** (a neighbour pushes FE in) and
  **output** (the port pushes FE out). An off energizer refuses both. The
  reactor's controller is also a receive face, so one machine can feed the other.
- `/bigreactors status <pos>` prints a read-only view of any of the blocks
  (upstream has no command; this is the harness and player view).
- `/bigreactors redstone <pos> <sensor> <behavior> <value> [value2]` sets a redstone
  port's sensor as its GUI would, for every sensor the jar declares: the inputs
  `inputActive`, `inputEngageCoils` and `inputFlowRegulator`, and the outputs
  `outputRotorSpeed`, `outputEnergyAmount`, `outputCoolantAmount` and
  `outputVaporAmount`, each with the behaviours upstream offers it
  (`SetFromSignal`/`ToggleOnPulse` for active and coils,
  `SetFromSignal`/`SetFromSignalLevel`/`SetOnPulse`/`AugmentOnPulse`/`ReduceOnPulse`
  for the flow regulator, `ActiveWhileAbove`/`ActiveWhileBelow`/`ActiveWhileBetween`
  for the outputs). The setting lives in the port's own block entity; an output
  sensor drives the block's redstone signal (15 while its test passes, on every
  face) and an input sensor reads the power reaching the port.
- **The creative water generator**: `reinforced_reactorcreativewatergenerator`
  is a reinforced shell part that keeps the reactor's coolant tank filled -
  1,000 mB of water a tick, bounded by the shared water/steam capacity, while
  the reactor is switched on.
- **Control-rod insertion**: `/bigreactors insertion <controller> <0-100>` sets
  every assembly's insertion (upstream's GUI slider, set-all). Radiation and
  fuel use both scale by (100 - insertion) / 100: at 50% the book's reactor
  steadies at about 90.3 FE/t burning half as much fuel, at 100% it burns
  nothing while its stored heat radiates away, at 0% it is the 126.8 FE/t above.
- **Solid moderators**: a registered storage block inside the reactor (iron, gold, diamond,
  emerald, copper or netherite block, ice, glass) moderates the radiation that crosses its cell
  with the upstream constants for its tag — absorption, heat efficiency, moderation and heat
  conductivity. A 5x3x5 with one rod and an iron-filled interior steadies near 296 FE/t where
  the same reactor air-only makes about 146 FE/t; status counts the moderator cells.
- **The reinforced variant**: the same six-part reactor from `reinforced_reactor*`
  blocks — 30,000 FE per part at generation efficiency 1.0, a 50,000,000 FE/t tap,
  at most 32x48x32 (the config defaults). A reinforced 3×3×3 at 4,000 mB holds
  810,000 FE and steadies at about 158.5 FE/t; a mixed basic/reinforced shell does
  not form. Status prints `variant basic|reinforced`.
- **Reactor glass**: `basic_reactorglass` and `reinforced_reactorglass` are shell
  parts of their own variant — a glass panel in a 3x3x3 forms at the same 27 parts
  and unchanged capacity (216,000 FE basic, 810,000 FE reinforced) at the same
  steady rates. Glass is exterior-only: wrong-variant glass or glass inside the
  shell refuses the formation, and only casing ends a fuel assembly.
- **Charging ports**: `basic_reactorchargingportfe` and
  `reinforced_reactorchargingportfe` are shell parts of their own variant with an
  input slot (the item being charged) and an output slot. Each tick the master
  controller offers the input item the variant's charger rate (250 FE/t basic,
  25,000 FE/t reinforced) through the item's `horizon:item_energy` handler and
  spends only what the item took; a full item ejects to the output slot, a
  right-click ejects by hand, and an item with no energy handler is left alone.
- **Energizer charging port**: `energizerchargingportfe` is a shell part of the
  energizer (its item is `energizerchargingport_fe`, as in the jar) with the same
  input/output slots. While the energizer is active its master tick offers the
  input item the gate charger rate — upstream's `WideAmount.MAX_VALUE`, so no
  finite per-tick cap; the buffer and the item's own receive limit bound it —
  spends only what the item took, and ejects a full item to the output slot. A
  charging port in the interior or a reactor charging port in the shell refuses
  the formation.
- **Energizer status display**: `energizerstatus` is a shell part of the
  energizer with no slots, energy capability or tick of its own (upstream's
  part is an empty block entity and the jar carries no dedicated model or
  recipe for it, so it reuses the casing model upstream falls back to).
  `/bigreactors status` on the display reads the machine master's exact
  energy, capacity and active state; a status display in the interior or a
  reactor part in its shell refuses the formation.
- **The turbine** (0.2.26, reinforced set 0.2.27): a 3..5 by 3..10 by 3..5 box
  of `basic_turbine*` parts (housing, glass, controller, rotor bearing, rotor
  shaft, rotor blade, active fluid port, active power tap, charging port) with
  exactly one controller and one bearing; the `reinforced_turbine*` set is the
  same machine with its own numbers and a 32x32x32 box at the config defaults
  (20,000 FE a part at 1.0 efficiency, a 50,000,000 FE/t extraction rate). A
  rotor of shafts runs from the bearing to the far shell, blades beside its
  first cell and coil blocks (iron, gold, copper or netherite storage blocks)
  around the next make the inductor. Right-click the controller for on/off and
  the bearing to engage or disengage the inductor; steam through the fluid port
  spins the rotor, and the engaged inductor turns the rotor's kinetic energy
  into FE, drained through the power tap (a charging port charges items from
  the same buffer). A creative steam generator fills the tank with no reactor
  at all. A redstone port publishes a redstone signal from its configured
  sensor (rotor speed, energy percentage, coolant or vapor amount, above,
  below or between a value) or drives the turbine from an input signal (the
  active switch, the induction coils, the flow regulator); the sensor is set
  by command because the jar's GUI is not ported.
- **The reactor's active (steam) mode** (0.2.26): a reinforced active fluid
  port in a formed reactor's shell switches it from making FE to boiling water
  into steam. The port takes water in and gives steam out (right-click toggles
  its direction), and the water/steam tanks share the reactor's fluid capacity.
  A turbine beside it turns that steam into FE.
- **The reactor's fluid access port** (0.2.32): `reinforced_reactorfluidaccessport`
  is the reactor's fuel-injection port (the jar carries no basic one). It holds
  an 8,000 mB fuel tank and an 8,000 mB waste tank: the input face takes the
  mod's fuel fluid (yellorium) into the fuel tank, which the reactor drains 1:1
  as fuel; the output face gives the waste (cyanite) the reactor ejects into it.
  Right-click toggles input/output. A water bucket is refused (water is not a
  fuel fluid). The package carries no container item for its own fluids, so the
  fuel tank is filled by a pipe or the `/data` command in the harness.
- **The mod's ten fluids as blocks and buckets** (0.2.33): `yellorium`, `cyanite`,
  `blutonium`, `magentite`, `verderium`, `rossinite`, `cryomisi`, `tangerium`,
  `redfrigium` and `steam` each register a fluid block (named after the fluid,
  `bigreactors:<name>` - the jar calls its block `<name>_fluid`), its flowing form
  and its `<name>_bucket`. A filled bucket places the fluid on a face; an empty
  bucket collects a source back; an empty bucket on stone places nothing. The
  fluids draw water's textures in the jar's own tint per fluid
  (`ReactorFluidType.of`; steam is untinted), recorded in
  `data/bigreactors/horizon/fluid/<name>.json`.
- **The reprocessor** (0.2.24, all five rows 0.2.38): the fixed 3×7×3 machine
  runs every `bigreactors:reprocessor` row the jar carries — the tank takes
  water or the mod's cyanite, magentite and rossinite fluids (right-click the
  fluid injector with a bucket to fill it) and each 40-tick operation spends
  1,000 FE and consumes the waste stack (2 cyanite -> blutonium, 2 blutonium ->
  ludicrite, 2 ludicrite -> ridiculite, 2 ridiculite -> inanite, 16 benitoite
  crystals -> insanite; the last row takes 2,000 mB of rossinite).
- **The yellorite ores** (0.2.34): `yellorite_ore` and `deepslate_yellorite_ore`
  are carried with the jar's blockstates, models, animated textures and loot
  tables: broken without silk touch they drop `raw_yellorium` (fortune scales
  it by the jar's `ore_drops` formula, explosions decay it), with silk touch
  the block itself. Both are tagged `minecraft:needs_iron_tool`, as the jar
  tags them. One raw yellorium smelts or blasts into one yellorium ingot.
- **The anglesite and benitoite ores** (0.2.35): `anglesite_ore` and
  `benitoite_ore` are carried with the jar's blockstates, models, animated
  textures and loot tables: broken without silk touch they drop
  `anglesite_crystal` / `benitoite_crystal` (fortune scales them by the jar's
  `ore_drops` formula, explosions decay them), with silk touch the block
  itself. Both are tagged `minecraft:needs_iron_tool`, as the jar tags them.
- **The ores generate** (0.2.36): the jar's four ore worldgen families are
  carried as 26.3 configured features (`worldgen/feature/`), placed features
  (`worldgen/placed_feature/`, the jar's count 5/3/10/10, `in_square` and height
  range) and biome modifiers. The jar's own `bigreactors:oregen_*` biome
  modifier types are rewritten to `neoforge:add_features` (the type the pin
  reads; upstream's modifier appends the feature to the `underground_ores`
  step), so yellorite and deepslate yellorite generate in the overworld,
  benitoite in the nether and anglesite in the end.
- Carried content: the blocks with their own models and textures, the metal
  ingots and crystals, sixteen shaped block recipes plus two shapeless glass
  recycles, graphite smelting/blasting from
  coal/charcoal, loot tables, the vanilla `minecraft:mineable/pickaxe` and
  tool-tier tags, a creative tab and English names.

A crafted chain exists: coal → graphite ingot; casing, controller, control rod,
fuel rod, access port and power tap from iron/graphite/yellorium ingots
(yellorium ingots come from yellorite ore, smelted or blasted from the ore or
its raw drop, or crafted from a raw yellorium block's nine; the ore generates
since 0.2.36, and `give` still works).

## What does not (see `notes.md` for the full gap list)

- **Fluid mixing rows and fluid moderators**: the fluidizer's four fluid mixing
  rows are not carried, and a fluid inside the reactor does not moderate (only
  the registered solid blocks do). The reinforced
  variant's passive tap and port recipes are steel-gated;
  the energizer's computer port and its cell
  recipe (it needs the ore chain's crystals).
- **Per-assembly insertion values** (one insertion for the whole reactor, as
  upstream's set-all; differing values per assembly are a gap), **fluid
  moderators** and other mods' blocks in the moderator tags, **waste ejection**,
  every **GUI**, the guide book.
- The reactor's energy buffer lives in the controller and is exposed through the
  tap only; upstream exposes it on every part.

## Build

The build is **hosted**: `ports/tools/gh-slice.sh prepare bigreactors` pushes the
slice bytes to the author repo's `test/github-actions-bigreactors` branch, the
workflow there runs the ladder (`cargo fmt --check`, clippy `-D warnings`, tests,
the package build and a repeat build compared with `cmp`, `cargo horizon-mod
check`/`fits`) and the in-game e2e, and `ports/tools/gh-slice.sh mirror` brings the
logs back and deploys the `hmod-package-<runid>` artifact to `ports/bigreactors/bigreactors.hmod`.
No local cargo/build/test/e2e runs on the dev host (owner ruling 2026-12-17);
the shared build-slot registry is retired (`build-slot.sh`/`remote-slot.sh` are
exit-77 stubs). Canonical procedure:
`ports/_shared/github-actions-pipeline.md`; the workflow template is
`ports/_shared/github-actions/template-pipeline.yml`.

The in-game scenario runs inside that hosted workflow (`tools/e2e.sh`,
`--offscreen`): the workflow builds the game with the package through the
launcher and the script drives it with `horizon-ctl`
(`SELFTEST=1` flips its trajectory assertion so it must fail).

## Evidence

`VALIDATION.md` has the ladder, the artifact's hash and the in-game logs
(`ports/_shared/evidence/bigreactors/`). `FINDINGS.md` has the jar inventory, the
upstream files read and every number with the file it came from.

## Licence

MIT, as the original. The original copyright and licence are the upstream
project's; this port is a clean-room Rust rewrite written from the mod's observed
behaviour, its own data files and its public source as an analysis aid.
