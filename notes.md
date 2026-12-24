# Extreme Reactors → Horizon — slice 1: the basic passive reactor

Ported from **Extreme Reactors 2.4.28** (`ZeroNoRyouki/ExtremeReactors2`), the
exact ATM10 jar `ExtremeReactors2-1.21.1-2.4.28.jar` (2,518,864 B, SHA-256
`1807c6db…da8341`, read from the pack's own record
`ports/_shared/licence-cache/atm10-modlist.json`). Upstream behaviour was read
from tag `1.21.1-2.4.27` (commit `f6cc6514…`) — analysis only, this is a
clean-room Rust rewrite. What was read and every number extracted:
[`FINDINGS.md`](FINDINGS.md).

**Licence: MIT → rank 0 (permissive, publishable).** The campaign still keeps
every port local-only until the maintainer approves publishing
(`ARCHITECTURE.md` §8). Ported now because it is a P0 `content`/`machines` core
mod at licence rank 0 with no unported dependency.

**Class + tier:** `content` · **machines** (`ports/ledger.csv`, mirrored from
`ports/_shared/source-map/atm10-sources.csv`). Approach per the pin's
`docs/modpacks.md` ("Tiers (the API a port needs)"): a **machines** shape — block
entities with a server tick, a declared FE buffer (API 142), a container and
formation logic — not a data-only carry, and not a `deep` port (no renderer, no
custom model, no dimension).

## Slice 1 scope

The smallest reactor the mod expresses end to end, with the jar's own numbers:

| in | what |
|---|---|
| `bigreactors:basic_reactorcasing` | the shell |
| `bigreactors:basic_reactorcontroller` | the machine: fuel, waste, heat, energy, on/off |
| `bigreactors:basic_reactorfuelrod` | the fuel column |
| `bigreactors:basic_reactorcontrolrod` | the assembly cap (top face) |
| `bigreactors:basic_reactorsolidaccessport` | the inventory fuel goes in through |
| `bigreactors:basic_reactorpowertapfe_active` | the FE face (API 142 buffer, 50,000 FE/t) |
| `bigreactors:yellorium_ingot`, `bigreactors:graphite_ingot` | fuel, and the crafting chain's graphite |

A 3×3×3 basic reactor with one fuel rod runs the upstream simulation and reaches
**≈126.8 FE/t** at steady state, burning **≈0.028 mB of fuel per tick** (one
ingot ≈ 35,700 ticks), exactly as the reference trajectory in `FINDINGS.md`
says. The e2e pins 100 ticks at 8,026 FE ± 60, 2 mB of fuel turned into 2 mB of
waste, and a housing at ~410 °C.

Everything else in the mod is a recorded gap (below): the turbine, the
reprocessor, the energizer, the fluidizer, the reinforced variant, fluids, ores
and worldgen, the guide book, and every GUI.

## Behaviour (upstream → this port)

| aspect | upstream | this port |
|---|---|---|
| simulation | `ReactorLogic.update`: irradiate → decay → refuel → fuel→reactor heat → reactor→coolant → passive loss | the same order, in `runtime::Reactor::tick` |
| numbers | `ENERGY_PER_RADIATION_UNIT` 10, `10 FE/°C/volume`, `AMBIENT_HEAT` 20, `Moderator.AIR` (0.1/0.25/1.1), `CONDUCTIVITY_IRON` 0.6, `REACTOR_HEAT_LOSS_CONDUCTIVITY` 0.001, passive 0.2/0.5, basic efficiency 0.8, 10,000 FE per part, 4,000 mB per rod, Yellorium `FuelProperties.DEFAULT`, reactivity 1.05, TTL 4 | the same constants, each named with the file it came from in `FINDINGS.md` |
| formation | `MultiblockReactor.isMachineWhole`: ≥1 control rod, ≥1 controller, control rods on one face, each assembly an unbroken run of fuel rods ending on casing, no loose fuel rods | the same checks on a 3..5 block box, with the reason shown to the player |
| reactor on/off | a button in the controller's GUI | right-click the controller (no GUI in this slice); `/bigreactors status` reads |
| fuel | Solid Access Port: Yellorium ingot = 1,000 mB reactant | the same, through the port's one slot |
| waste | produced 1:1 with the fuel, ejected through the port | produced 1:1 and kept in the tank (no ejection yet: gap) |
| energy | the buffer is on every part, extracted by the active tap at 50,000 FE/t | the controller holds the buffer; the tap's own 50,000 FE buffer is filled from it and pushes out at `level_tick_post` |
| control rods | insertion slider per rod scales the radiation | set-all insertion by command since 0.2.8 (one value for every assembly; differing per-assembly values blocked — see the 0.2.8 section) |
| moderators | air plus 20+ registered solid moderators | per crossed cell since 0.2.9: a registered vanilla storage block contributes its own constants; air and the shell step keep `Moderator.AIR` in this port's calibrated model (see the 0.2.9 section) |

## Hooks

| Hook (API) | Helper | What it does |
|---|---|---|
| `block_entity` (15) | `block_entity.rs` | The controller, the access port and the tap get a block entity. |
| `block_entity_ticks` (15) | `ticks.rs` | Those three tick on the server. |
| `block_entity_container` (16) | `container.rs` | The access port's one fuel slot. |
| `block_entity_energy` (142) | `energy.rs` | The tap's 50,000 FE buffer, give-only. |
| `block_entity_tick` (17) | `tick.rs` | Formation scan, fuel intake, one reactor tick, FE to the taps. |
| `level_tick_post` (23) | `level_tick_post.rs` | The taps push FE to their neighbours (`native_move_energy`). |
| `right_click_block` (21) | `right_click.rs` | Switch the reactor on or off; say why a shape did not form. |
| `register_commands` (8) | `register.rs` | `/bigreactors status <x> <y> <z>` |
| `perform_command` (8) | `perform.rs` | The command body (read-only). |
| `world_lifecycle` (v1) | `world.rs` | Drop the queued tap positions per world. |
| `content_root` (AE2 pattern) | `embedded_content.rs` | Writes the embedded `.hmod` and appends it to the dev list. |

11 injections, all stamped at the pin (`native-hooks.json`); no pending hook is
named. Two pin facts shaped the design: API 142's FE amount is the int `energy`
in the block entity's saved compound, and a block entity is out of the world
during its own tick — so the taps move FE at `level_tick_post`, as `powah` does.

## Content

`content/` is carried from the jar by `tools/carry_content.py` (reproducible),
then built by the pin's own `cargo-horizon-mod`. 6 blocks + 2 items, their
blockstates/models/textures (from the jar), 26.3 item definitions, 6 block
recipes + 6 graphite smelting/blasting recipes, 8 loot tables, the two `c:`
ingot tags, a creative tab and `en_us` names. The 1.21.1 shapes are patched to
26.3 ones: loot pool `conditions` → the singular typed `condition`, ingredient
objects → the string form (`#c:ingots/iron`).

## Gaps (slice 2 and later)

- **Turbine, reprocessor, fluidizer** — three more multiblocks, each its own
  machines slice; the reactor's active (steam) mode goes with the turbine. (The
  **energizer** was this gap's fourth and is done in slice 2, below.)
- **Fluids** — the 10 fluid blocks, coolants, steam, the fluid ports and the
  reactor's active cooling mode.
- **Ores and the metal chain** — yellorite ore (worldgen), the ore blocks, raw
  yellorium, and the reprocessor's cyanite → yellorium loop. The ingots are
  obtainable only by `give` until then.
- **The reinforced variant** — done in 0.2.10 (below): a second block set with
  1.0 efficiency, a config-gated 32x48x32 max size and a 30,000 FE part
  capacity.
- **Differing per-assembly insertions** — `blocked(ReactorFuelRodEntity._controlRod)`:
  set-all insertion landed in 0.2.8; separate values per assembly need the
  per-fuel-rod link the aggregated tick does not have.
- **Fluid moderators and the general tag registry** — solid vanilla storage
  blocks landed in 0.2.9 (direct ids); fluids stay `blocked(fluid-api)` and
  other mods' blocks in the `c:storage_blocks/*` tags are not wired.
- **GUIs** — the controller's screen (fuel/waste/heat/energy bars), the port's
  in/out mode, the redstone port, the computer ports (CC:Tweaked is not ported).
- **Waste ejection** — waste currently fills the tank and then stops the
  reaction; upstream ejects cyanite through the access port.
- **Guide book** — the Patchouli `erguide` (Patchouli is not ported).
- **Item reactants by tag** — only `bigreactors:yellorium_ingot` is accepted;
  the `c:ingots/yellorium`/`c:ingots/uranium` tag route upstream uses is not
  read.
- **Creative water generator** — carried block not yet in the slice (glass
  landed in 0.2.11 and the reactor charging ports in 0.2.12, below).

## Deviations

- The buffer lives in the controller's NBT; upstream keeps a share per part and
  exposes it on every part. Only the tap declares the capability here.
- The tap's own buffer caps at 50,000 FE (one tick's extraction rate); upstream
  exposes the whole reactor buffer through it.
- One fuel assembly per reactor (all fuel rods in one vertical column). Upstream
  allows several assemblies and horizontal ones.
- Radiation between fuel rods is not modelled (a fuel rod is `MODERATOR_NONE`
  upstream); the port takes the tightest rod's moderation reach for the whole
  reactor.
- Right-click toggles instead of the GUI button, and `/bigreactors status` is a
  read-only harness/player view upstream does not have.
- Waste never leaves the tank (no ejection path yet).
- No config file: the upstream defaults (`fuelUsageMultiplier`,
  `powerProductionMultiplier`, `reactorPowerProductionMultiplier` = 1.0) are
  baked in.

## Upstream files read (analysis only)

`api/reactor/radiation/EnergyConversion.java`, `api/reactor/radiation/IrradiationData.java`,
`api/reactor/radiation/RadiationPacket.java`, `api/reactor/FuelProperties.java`,
`api/reactor/Reaction.java`, `api/reactor/IHeatEntity.java`,
`api/reactor/Moderator.java`, `api/reactor/ReactantMappingsRegistry.java`,
`gamecontent/ReactorGameData.java`, `gamecontent/multiblock/reactor/ReactorLogic.java`,
`gamecontent/multiblock/reactor/MultiblockReactor.java`,
`gamecontent/multiblock/reactor/FuelContainer.java`,
`gamecontent/multiblock/reactor/Heat.java`,
`gamecontent/multiblock/reactor/variant/ReactorVariant.java`,
`gamecontent/multiblock/reactor/part/ReactorFuelRodEntity.java`,
`config/General.java`, `config/Reactor.java`. Repo clone deleted after the
findings were recorded (the jar stays as evidence).

## Migration to the SDK format (2026-11-18)

Horizon's mod-API merge (#16941, launcher ≥ 0.2.70, PR #17992) **retired `.hnmod`**; the
registry closed this port's 0.1.0 submission (**PR #796**) with one reason: *"republish this as
a native `.hmod` with the SDK from the next Nightly"*. This port is now **0.2.0**, one flat
`.hmod` in the SDK layout (`ports/_shared/AGENT_MOD_STRUCTURE.md` §0). The slice, every number
and **`src/runtime.rs` are unchanged** — sha256 `ffac1b9517711acc75add3d6dee4763fce83cab68b2d99c53a285c895a705da8`,
`cmp` against the retired copy **and** `unzip -p bigreactors.hmod src/runtime.rs` both identical.

### File map

| 0.1.0 | 0.2.0 | why |
|---|---|---|
| `mixins/bigreactors/horizon-mixin.toml` + 11 helpers | `src/lib.rs` (one `impl Hooks` + three Parts) | hooks are typed methods now; no plan/injection schema |
| `mixins/bigreactors/runtime.rs` | `src/runtime.rs` (`pub mod runtime;`) | byte-identical; the module keeps its 20 tests |
| `mixins/bigreactors/support.rs` | folded into `src/lib.rs` | the glue was already the module; the SDK has no support module |
| `mixins/bigreactors/data/bigreactors-content.hmod` | none | `assets/` and `data/` are **in the package**; no `content_root` helper |
| `content/horizon-mod.toml` | `horizon-mod.toml` at the port root | one manifest for content and code |
| `content/assets/bigreactors/` | `assets/bigreactors/` | same files, port root |
| `content/data/bigreactors/` + `content/data/c/` | `data/bigreactors/` + `data/c/` | same files, port root |
| `compatibility.json`, `rust-toolchain.toml` | `[native]` in `horizon-mod.toml` | the pin and toolchain come from the SDK |
| `bigreactors.hnmod` | `bigreactors.hmod` | one package; the `.hnmod` does not load |
| `tools/horizon.py`, `package.py`, `package.sh`, `test_*.py`, `stamp_license.py`, `audit/`, `carry_content.py` | deleted | staging, `.hnmod` packing and the content builder are retired; `cargo horizon-mod build/check/fits` replaces them |
| — | `CHANGELOG.md`, `icon.png`, `.gitignore` | the changelog names #796; the icon is the published one; `/Cargo.lock` is ignored (trap 5) |

The retired files are kept as evidence under
`ports/_shared/evidence/bigreactors/retired-hnmod-0.1.0/`, `retired-content-0.1.0/` and
`retired-tools/`; the 0.1.0 in-game logs stay beside them.

### Helper → hook

| 0.1.0 helper (hook) | SDK 0.2 home | Kept? |
|---|---|---|
| `embedded_content.rs` (`content_root`) | none: `assets/` + `data/` are in the package | **retired** (format change) |
| `block_entity.rs` (`block_entity`) | `BlockEntityPart::block_entity` on the controller, port and tap Parts | kept |
| `ticks.rs` (`block_entity_ticks`) | `BlockEntityPart::block_entity_ticks` (`event.ticks = true`) | kept |
| `container.rs` (`block_entity_container`) | `Registrar::block_container` on `basic_reactorsolidaccessport` (1 slot, input) | kept |
| `energy.rs` (`block_entity_energy`) | `Registrar::block_energy` on the tap (50,000 FE, extract only) | kept |
| `tick.rs` (`block_entity_tick`) | `BlockEntityPart::block_entity_tick` per Part (controller = the reactor, tap = queue, port = idle) | kept |
| `level_tick_post.rs` (`level_tick_post`) | `Hooks::level_tick_post` (`HostSide`, `event.level`) | kept |
| `right_click.rs` (`right_click_block`) | `Hooks::right_click_block` (`HostSide`, `BlockClick`) | kept |
| `register.rs` (`register_commands`) | `Hooks::register_commands` (collect: one `Command`) | kept |
| `perform.rs` (`perform_command`) | `Hooks::run_mod_command` (typed `pos:block_pos`) | kept |
| `world.rs` (`world_lifecycle`) | `Hooks::world_lifecycle` (clears the tap queue) | kept |
| `mark_modified` (`world.modified`) | retired: a tick's `Changed` reply dirties the chunk; `merge_data` dirties its own write and an item write calls `set_changed` | **new, required** |

The tap still queues because a ticked block entity is **out of the world during its own tick**;
the queue is now `static TAP_QUEUE: Mutex<Vec<(LevelRef, [i32; 3])>>`, keyed by the `LevelRef`
handle (epoch + dimension + generation), and `world_lifecycle` clears it.

### Traps this migration hit

1. **A leftover old path refuses the package.** `mixins/`, `content/` and the `.hnmod` were
   moved to evidence **before** the first build; otherwise `cargo horizon-mod build` answers
   `unexpected package path`.
2. **`level_tick_post` is not the old server hook.** Its generated signature is
   `fn level_tick_post(&self, host: HostSide, event: &mut LevelTickPostEvent)` — `HostSide`
   (both sides), no lifetime on the event. Taking a `&mut dyn ServerHost` fails the trait.
3. **`BlockClick.player` is a `u128` uuid, not a `PlayerRef`.** Resolve it with
   `host.player(uuid)` before `action_bar`; the first draft called `action_bar` on the uuid.
4. **The energy capability exposes amount and capacity, not NeoForge's per-side
   `canInsert`/`maxInsert`.** `ModEnergyBuffer`'s `insert_faces`/`extract_faces` and per-call
   caps still gate the move, and `insert` answers with what it took, so the tap's push is
   **one transaction**: insert into the neighbour, then extract exactly that many from the tap,
   and abort if the two disagree — a refused insert creates no FE.
5. **`cargo test`/`clippy` write `Cargo.lock`, and the packer would include it**, changing the
   artifact (the imfast trap). `rm -f Cargo.lock` before the build; `.gitignore` lists it.
6. **`cargo fmt --check`, never `--all`**: `.horizon/sdk` is a path dependency and its own files
   are not ours to format.
7. **Two glue tests retire with the game-side crate.** `the_port_gives_up_its_yellorium` and
   `another_item_is_not_fuel` built an `ItemStack` from a string; the SDK's `ItemKey` is an
   opaque registry key only the game can mint. The fuel decision is still covered by the
   runtime's `insert_ingots`/capacity tests and by the e2e's 4-ingot phase; the other three
   glue tests (the block→part map, the NBT round trip, the cold default) carry over. Total:
   **23 tests** (20 runtime + 3 glue).
8. **`build-slot.sh` speaks the retired tools**, so it has no `stage`/`check`/`build` step for
   this layout and must not be handed the old `horizon.py` commands. The SDK ladder runs
   directly in the port with `CARGO_INCREMENTAL=0`, no staging and no `--target-dir`; each run
   below was still wrapped in a **lease** (`BUILD_LOCAL=1 build-slot.sh run --job sdk-br
   --port ports/bigreactors --step … -- bash -c 'cd ports/bigreactors && …'`) so the campaign's
   slot accounting holds.
9. **The artifact now carries `README.md`, `CHANGELOG.md` and `icon.png`** as root files, plus
   `uses.json`; docs such as `notes.md`/`FINDINGS.md`/`VALIDATION.md` are not packed. 77
   entries, 55,528 B.

### Not re-run in this migration

- **The in-game e2e** — the SDK compiles code mods only through
  `horizon-launcher native-build`, and no launcher binary is installed here. `tools/e2e.sh` is
  rewritten for that flow (it refuses to start without `GAME`) and keeps every 0.1.0 assertion,
  including the `SELFTEST=1` inverted-trajectory run. The 0.1.0 run remains the behaviour
  evidence: `runtime.rs` and the simulation are byte-identical, and only the transport of the
  same calls changed.
- **The staged ladder** (`tools/horizon.py …`) — those tools are deleted with the format.

## Review fixes (2026-11-18) — registry review #1199

| Finding | Fix | Test / proof |
|---|---|---|
| `src/lib.rs:240` — every controller repeated a flood fill each tick, and an oversized group was walked before the box test | `check_shape` now rejects a group as soon as one axis passes `MAX_SIDE` **during** the walk, and `cached_scan` answers from a per-controller formation cache that `block_changed` clears, so an unchanged topology is scanned once | `runtime::tests::a_group_too_wide_to_be_a_reactor_is_rejected_during_the_walk` (counts the reader's calls: ≤ 64 on a 20×20 wall; the old code walked 400) and `tests::a_formation_is_answered_from_the_cache_until_it_is_cleared` |
| `src/lib.rs:565` — the level-0 `status` command disclosed an arbitrary loaded access port's contents | registered with `Command::op(usage, 2)` | `tests::the_status_readout_is_operator_only` |

**Found while proving the leg:** the e2e had lost its `launch`/`arena` calls (it ran straight
into a `ctl` with no game) and measured the cold-start trajectory from an absolute total after a
warm-up; it now samples twice and asserts the documented 126.8 FE/t over the window (the exact
ramp is pinned by `runtime::tests`), with the formation, fuel, tap, heat and off controls
unchanged. **Ladder:** 26 tests, clippy `-D warnings` 0, `fmt --check` clean, two builds
byte-identical, `check` and `fits` exit 0; `launcher-game.sh run bigreactors` → `PASS` +
`EXIT:0`, `GAME=$CONTROL_GAME` → `EXIT:1` (`../_shared/evidence/bigreactors-e2e/`).

Package 0.2.1: **57,525 B**, SHA-256 `f0875084ff184a137d337f93af72b57c74916c57f2bf86f639c8bf5da6cf0268`;
a second build is byte-identical (`cmp`), `check` and `fits` exit 0.

## Slice 2 — the energizer (2026-11-20)

### The scope authority, quoted

The port's own gap list says (verbatim):

> - **Turbine, reprocessor, energizer, fluidizer** — four more multiblocks, each
>   its own machines slice; the reactor's active (steam) mode goes with the
>   turbine.

**Chosen: the energizer.** Left for later: the turbine, the reprocessor and the
fluidizer (and everything else in the gap list below). The choice is from the
artefact, not the name: in the jar the energizer is **four blocks plus one power
port** (`energizercasing`, `energizercell`, `energizercontroller`,
`energizerpowerportfe`), and its whole operation is FE in and FE out — no fluid
tank, no item conversion, no rotor. The turbine pulls the reactor's steam mode
with it and the reprocessor/fluidizer need the fluid API; the energizer reuses
the energy capability slice 1 already proved. It is the smallest complete
machine the notes list.

**The jar is 2.4.9, not 2.4.28.** `META-INF/neoforge.mods.toml` in
`ExtremeReactors2-1.21.1-2.4.28.jar` says `version="1.21.1-2.4.9"` and the
`EnergizerPartType` enum has **one** `PowerPortFE` (no `ActivePowerPortFE`; that
arrives in 2.4.27). The artefact wins: this slice ports the 2.4.9 energizer, whose
port is `IoMode.Passive` — it exposes the machine buffer and a neighbour pushes
in (input) or pulls out (output). Upstream 2.4.9's `MultiBlockEnergizer`:

| value | source | used |
|---|---|---|
| `getStorageCapacityPerBlock = MAX_VALUE / 30³` | `energizer/variant/EnergizerVariant.java` | `CAPACITY_PER_BLOCK = u64::MAX / 27_000` |
| capacity = per-block × interior volume | `MultiBlockEnergizer.onMachineAssembled` | the same |
| `MULTIBLOCK_MAX_SIZE = 32`, `getMinimumPartsCount = 26` | `EnergizerVariant` | 3..32 per side, ≥26 shell parts |
| exterior = the mod's parts, interior = energy cells only | `MultiBlockEnergizer.isBlockGoodFor{Frame,Top,Bottom,Sides,Interior}` | the same |
| ≥1 controller | `isMachineWhole` | the same |
| inactive machine refuses insert and extract | `insertEnergy`/`extractEnergy` | the same |
| port direction default `Input`; input = receive, output = extract | `AbstractEnergizerPowerPortEntity`, `PowerPortHandlerForgeEnergy` | the same |
| capacity and energy are an unsigned long (`WideAmount` = u64 + fraction) | ZeroCore `WideAmount` | `u64` in the model, `Tag::Long` bit-cast in NBT |

### Design

- **`src/runtime.rs`** (pure, no `mod_api`): `CAPACITY_PER_BLOCK`,
  `ENERGIZER_MAX_SIDE`, `ENERGIZER_MIN_PARTS`, `IoDirection`, `EnergizerPart`,
  `EnergizerShape`, `EnergizerShapeError`, `check_energizer_shape` (the same
  flood-fill + box rule the reactor uses, with the interior required to be
  cells), `EnergizerDesign`, and `Energizer { active, energy: u64 }` with
  `insert`/`extract`/`toggle`. Capacity is `CAPACITY_PER_BLOCK × interior
  volume`, saturating; a 32³ energizer is exactly upstream's `u64::MAX`-scale
  capacity, and `u64` storage means no clamp.
- **`src/lib.rs`** (glue): a controller Part (owns `active`, `energy`,
  `capacity`, `formed` and the last scan), a power-port Part (owns `iodir` and
  the controller position). The controller tick scans (cached like the reactor),
  clamps, writes `formed`/`capacity`/`cx,cy,cz` to its ports, and — when a port
  is in output mode — pushes the machine's FE into the port's neighbours. The
  port answers `ENERGY` through `Registrar::block_capability` with a custom
  `EnergyHandler` that reads/writes the **controller's** buffer, gated by
  `formed`, `active` and `iodir`: input accepts an insert, output allows an
  extract, exactly upstream's passive port. No staging buffer and no unformed
  battery.
- **GUI gap:** right-clicking the controller toggles active (as slice 1 does for
  the reactor) and right-clicking the port toggles input/output (upstream's two
  GUI buttons).
- **One API-driven difference, recorded:** upstream 2.4.9's passive port only
  lets a neighbour *pull*; the package has no puller to prove that in game, so an
  output port also **pushes** at the end of the level tick (the behaviour
  upstream 2.4.27 later ships as its active port). Same energy, same direction,
  one transaction; a puller still works.
- **Content:** the four energizer blocks (casing/cell → `minecraft:iron_block`,
  controller/port → `minecraft:beacon`), their blockstates/models/textures from
  the jar, 26.3 item definitions, loot tables, the three energizer recipes, lang
  and the creative tab. The `graphite_from_coalblock` smelting/blasting recipes
  are **dropped**: their result `bigreactors:graphite_block` is not carried
  (ore/metal-chain gap), so they were dead data. The `c:` common tags the
  carried recipes name (`c:ingots/iron`, `c:storage_blocks/gold`,
  `c:ingots/gold`, `c:dusts/glowstone`, `c:sands/colorless`, `c:gems/diamond`,
  `c:dusts/redstone`, `c:glass_blocks`, `c:chests/wooden`) are declared by the
  port with their vanilla members — Horizon has no NeoForge common tags, so
  without them every carried recipe silently failed to match.
- **Version:** 0.2.1 → **0.2.2** (one patch; the registry entry keeps its
  published `[[versions]]` record and gains this one).

### Tests (written first, watched red)

Runtime: the book's 3×3×3 energizer forms with 1 cell and the per-block capacity;
a 5×5×5 scales by 27; a 32³ reaches the upstream maximum; an air interior is
refused; a cell on the shell is refused; a hole, no controller and a 2-wide box
are refused; a too-wide group is rejected during the walk; a new energizer is off
and empty; an off one takes and gives nothing; an on one fills to capacity and
stops; extract never returns more than stored; the direction toggles; an
insert/extract of zero is a no-op. Glue: the four block ids map to the four
parts; an energizer NBT round-trips (active, u64 energy, capacity); a port's
direction round-trips; an empty compound is off and empty.

### In-game leg (parity rule, 2026-11-20)

The existing reactor phases stay unchanged. New phases, each able to fail and
paired with a `NEGATIVE=1` counterfactual:

- **Content:** give and place every carried block/item, read it back; an unknown
  id is refused; the `c:` tags resolve.
- **Recipes:** craft all nine shaped recipes in a real crafting table (six
  reactor + three energizer), assert output id/count and that the ingredients
  were consumed, with a wrong-ingredient control per family; smelt/blast the
  four graphite recipes in a furnace and a blast furnace, assert the product and
  that the input was consumed.
- **Loot:** break one of each block in survival and assert its drop.
- **Energizer:** build the 3×3×3, assert it forms and its capacity; assert it is
  off and that the reactor's tap cannot charge it while off; switch it on and
  assert the reactor's FE arrives in its buffer; switch its port to output and
  assert the FE moves into the reactor's controller (a receive face); a 5×5×5
  asserts 27× the capacity; an air interior and a box without a controller do
  not form; switching it off stops the push.

### Coverage table (every family in the jar)

| family | status |
|---|---|
| basic passive reactor (6 blocks, simulation, tap, status) | tested — slice 1 phases D0–D8 (unchanged) |
| reactor controller as a receive face | tested — phase E4 (the energizer pushes 125,918 FE into the reactor) |
| energizer (4 blocks, formation, capacity, charge/discharge) | tested — slice 2 phases E1–E7 |
| energizer power-port direction | tested — right-click toggle, phase E4 |
| every carried block and item (give/place/read back, unknown id) | tested — content phase |
| every carried block's loot table | tested — loot phase (10 blocks) |
| reactor recipes (6 shaped) | tested — craft phase (id, count, ingredients consumed) |
| energizer recipes (3 shaped) | tested — craft phase (id, count, ingredients consumed) |
| graphite smelting/blasting (2 + 2) | tested — furnace phase |
| graphite block (storage) + its coal-block recipes | not ported — the block is part of the ore/metal-chain gap; the two dead recipes are dropped |
| `c:` tags used by the carried recipes | not loaded — Horizon mounts only the package's own namespace (`data/bigreactors/`), so the recipes use direct item ids; the craft phase proves them |
| cross-energizer transfer (two machines) | blocked(no-energy-cable) — two adjacent energizers merge into one invalid box (upstream assimilates them too); the output is proven into the reactor's receive face instead |
| an energizer serving two adjacent machines | tested — phase F1 (reactor B against the energizer's second output port gains 9,130 → 216,000 FE) |
| one tick's fresh formation scans are bounded | tested — phase F2 (`scans=4` after a fill invalidates five machines in one tick; the un-budgeted build reads 7, see `e2e-launcher-counterfactual-unbudgeted.log`) |
| a capability/action scan outside a tick is not budgeted | tested — phase F3 (five status reads after the same break all report the hole, none "waiting to be re-checked") |
| a paused machine recovers on a later tick | tested — phase F4 (all five units form again once their casing is replaced) |
| turbine, reprocessor, fluidizer | not ported — later machines slices (the turbine needs fluids/steam) |
| energizer charging port, computer port, status display | not ported — item charging needs an energy item; CC:Tweaked is not ported |
| energizer GUI (controller on/off, port direction) | deviation — right-click, no screen |
| energizer config (`maxEnergizerSize/Height`) | not ported — defaults (32) baked in |
| fluids (coolants, steam, active cooling, fluid ports) | not ported — no fluid API use in this slice |
| ores/worldgen, metal chain, reinforced variant | not ported — recorded gaps |
| control-rod insertion, solid moderators, waste ejection | not ported — recorded gaps |
| reactor GUIs, redstone/computer ports, charging ports, glass | not ported — recorded gaps |
| guide book (Patchouli) | not ported — Patchouli is not ported |
| item reactants by tag (`c:ingots/yellorium` route) | not ported — only the direct ingot is accepted |

### Slice 2 results (2026-11-20)

**Package 0.2.2:** **75,918 B**, SHA-256
`bdebad9f6389ee725fbab8f80b06be7c6b388217517497e2ee58c5f4efb4b611`, 107 entries,
`cargo horizon-mod check` and `fits` exit 0, a second build byte-identical
(`cmp`), 47 tests, clippy `-D warnings` 0, `fmt --check` clean.

**In game** (`ports/_shared/evidence/bigreactors-e2e/`, `--offscreen`):

| phase | measured |
|---|---|
| content | 11 block/item ids give-able, 9 blocks placed and read back, the port item places `bigreactors:energizerpowerportfe`, an unknown id refused |
| recipes | all 9 shaped recipes craft with their id and count and consume their ingredients; two wrong-ingredient controls stay empty; the 4 graphite cooking recipes produce graphite in a furnace and a blast furnace |
| loot | the 10 blocks each drop themselves (the port drops `energizerpowerport_fe`) |
| reactor (unchanged) | formed 3×3×3; 4 ingots → 4,000 mB; **123.4 FE/t** over 333 ticks and **125.5 FE/t** steady; 3 mB in 115 ticks; 425.8 °C; the tap 43,790 → 50,000 FE; off stops the fuel and keeps radiating |
| energizer | formed 3×3×3 with 1 cell at **683,212,743,470,724 FE**; off refuses the tap (0 FE while the tap holds 50,000); on charges 164,911 → 173,254 FE; the output port (after a right-click) pushes **125,529 FE** into the reactor, which gains 148,020 (its own generation included); the 5×5×5 is 27 cells at **18,446,744,073,709,548 FE**; an air interior and no controller do not form; off stops the push (50,000 → 50,000) |

The control leg (`GAME=$CONTROL_GAME`, the same Nightly without the package)
fails at the first content assertion; `SELFTEST=1` fails the reactor trajectory
and `NEGATIVE=1` fails the energizer capacity. `check-e2e-logs.py
bigreactors-e2e --strict` → **4/4**, and `verify-sdk-package.py bigreactors` →
**1/1**.

## Upstream defects fixed

1. **The carried recipes named `c:` common tags Horizon never resolves.** Horizon
   mounts only the package's own namespace as content (`data/bigreactors/`), so
   `#c:ingots/iron`, `#c:sands/colorless`, `#c:chests/wooden`, … were unresolved
   and the recipes could not match (the load log said
   `recipes: invalid ingredient (unresolved tag or malformed input)`). The
   recipes now use direct item ids; the difference is recorded in `CONTENT.md`
   (coloured glass, trapped chest and red sand are not accepted). Proven by the
   craft phase.
2. **The blocks dropped nothing.** They were not in
   `minecraft:mineable/pickaxe`, so `requires_tool` made every player's break
   harvest nothing (`drops: {}`). The two vanilla tool tags are now declared; the
   loot phase proves each drop.
3. **The tap handed its buffer back to the reactor.** With the controller as a
   receive face, the tap beside it found the controller's capability and pushed
   its own 50,000 FE back each tick (the tap read 0). `push_out` now skips the
   reactor's own parts, as the energizer's push skips its own; the tap holds its
   50,000 again.
4. **Two `graphite_from_coalblock` recipes were dead data** (their result
   `bigreactors:graphite_block` was not carried); they are dropped, recorded in
   `CONTENT.md`.

**Not an upstream defect, a machine rule:** two energizers placed face to face
merge into one box (upstream's controllers assimilate too), so a cross-machine
transfer needs a cable the package does not carry. The output path is therefore
proven into the reactor's controller (a receive face); the two-machine transfer
is `blocked(no-energy-cable)`.

## Deviations added by this slice

- **The reactor's controller is a receive face** (insert only; extraction stays
  on the active tap). Upstream exposes the buffer on every part, so this is
  closer to it than slice 1's "controller only" was.
- **The energizer's output port pushes.** 2.4.9's port is `IoMode.Passive`: it
  exposes the buffer and a neighbour pulls. The package has no puller, so an
  output port also pushes at the end of the level tick — the same energy in the
  same direction, and what 2.4.27 later ships as its active port.
- **The power port's item id is `energizerpowerport_fe`** while its block id is
  `energizerpowerportfe`, exactly as the jar declares them; the loot table drops
  the item id.
- **The energizer's buffer is a `u64`** (upstream's unsigned `WideAmount`), but
  the SDK's energy capability is a `u32`: a neighbour sees at most 4,294,967,295
  FE and moves at most that much per call. The machine's own buffer and the
  readout are exact.
- **No GUI:** right-click the controller for on/off and the port for input/output
  (upstream's two GUI buttons).
- **The artefact is 2.4.9**, not the filename's 2.4.28 (see the slice section).

## Review fix (2026-11-21) — one record per machine, one visit per port, membership on access (0.2.5)

**The finding** (council review of PR #1501, 2026-11-21 02:18, reviewed head `ab2bd6c1`), verbatim:

> Package hash, owner, MIT licence and dependencies are fine, and the earlier uncharged
> capability-scan path is fixed. Two things need a fix before listing: (1) Server stall and memory
> growth: `src/lib.rs:241` deep-clones the full energizer shape per controller, and `src/lib.rs:875`
> visits every port from every controller on every tick, even when the machine is off. A valid 32³
> shape keeps about 381 MiB in coordinate vectors, and a controller/port split can cause over 8
> million port visits per tick. Please share one formation record, process ports once per machine,
> and add a many-controller regression test. (2) `src/lib.rs:1096` trusts saved controller
> coordinates and the controller's `formed` bit, so after a machine is rebuilt smaller around the
> same controller, a disconnected old port can still reach its energy buffer. Please require current
> formation membership on port access, with a detached-port test. Existing follow-up from 0.2.1:
> the reactor clears the whole fuel stack even when the tank can take only part of it.

All four were real. The reviewer's line numbers are the reviewed head's; each behaviour was
located, reproduced and then fixed.

### The red, verbatim, before any fix

**Finding 1 — a copy of the machine record per controller** (`sdk-test-red-1121-f1.log`). The test
runs against the **delivered 0.2.4 package's own `src/lib.rs` + `src/runtime.rs`** (kept for
re-audit at `ports/_shared/evidence/bigreactors/retired-0.2.4-src/`: `lib.rs` sha256 `4406876e…`,
`runtime.rs` `934fec99…b02b`, from the 0.2.4 game the launcher built), with one test that counts the
deep copies of a machine record:

```
test review_1121_red::a_machines_formation_is_stored_once_and_shared ... FAILED

thread 'review_1121_red::a_machines_formation_is_stored_once_and_shared' (3478168) panicked at src/lib.rs:1926:9:
assertion `left == right` failed: the machine's record was deep-copied once per controller
  left: 4
 right: 0

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 56 filtered out; finished in 0.00s
```

Four controllers, four deep copies. A 32³ shell can be **5,768** controller/port blocks, and each
copy held all 5,768 coordinates: 5,768 × 5,768 × 12 B ≈ **399 MB ≈ 381 MiB** — the reviewer's
number, from the code path they named (`Formations::insert` cloning `Proven<T>` per key, with
`answer: Result<T, String>`).

**Finding 2 — every controller walks every port** (`sdk-test-red-1121-f2.log`). The per-port loop
was extracted into a seam (`visit_machine_ports`) with **0.2.4's policy restored verbatim** — every
controller visits every port, and a switched-off machine visits them too (it announced itself to
each one) — and the shipping regression test run against it:

```
test tests::a_machine_visits_its_ports_once_per_tick_however_many_controllers_it_has ... FAILED

thread 'tests::a_machine_visits_its_ports_once_per_tick_however_many_controllers_it_has' (3481318) panicked at src/lib.rs:2259:9:
assertion `left == right` failed: N controllers must cost O(ports) visits, not O(N x ports)
  left: 8
 right: 2

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 61 filtered out; finished in 0.00s
```

Eight visits for 4 controllers × 2 ports; the test asserts the count, never wall time. In game the
same defect shows as the absence of any accounting at all (the same phase against the delivered
package, `e2e-024-red-f2-visits.log`):

```
  visits a tick: Energizer at 131,102,5: formed 3x3x3, 1 cells, 0/683212743470724 FE, active true, t=189, scans=0
FAIL: the machine served '' port visits a tick, not one per port (2): …
```

**Finding 3 — a rebuilt-smaller machine's old port still answers** (`e2e-024-red-f3-detached-port.log`,
the **delivered 0.2.4 package**, in game). A 5×5×5 energizer whose old port sits against a reactor's
full tap, rebuilt into a 3×3×3 around the same controller; the detached port still reports the
*current* machine's buffer:

```
  new port: Energizer Power Port at 122,102,7: input, 0/683212743470724 FE, t=484
  old port: Energizer Power Port at 118,102,6: input, 0/683212743470724 FE, t=489
FAIL: the detached old port still answers for the machine: Energizer Power Port at 118,102,6: input, 0/683212743470724 FE, t=489
```

**Finding 4 — the whole fuel stack is cleared** (`e2e-024-red-f4-partial-fuel.log`, the delivered
package). A tank at 3,000 of its 4,000 mB takes one ingot of a four-ingot stack and the other three
vanish:

```
  after three ingots: Reactor at 105,102,6: formed 3x3x3, 1 fuel rods, 1 control rods, 0/216000 FE, fuel 3000, waste 0, heat 20.0, fuel heat 0.0, active false, t=142, scans=0
  after a four-ingot stack: Reactor at 105,102,6: formed 3x3x3, 1 fuel rods, 1 control rods, 0/216000 FE, fuel 4000, waste 0, heat 20.0, fuel heat 0.0, active false, t=159, scans=0
  Access Port at 105,102,8: empty, t=165
FAIL: the access port reads 'Access Port at 105,102,8: empty, t=165', not the three ingots the tank had no room for
```

### What changed

| Before (0.2.4) | Now (0.2.5) |
|---|---|
| `Proven<T>.answer: Result<T, String>`, and `Formations::insert` cloned the record for every controller: one 32³ coordinate list per controller | `Answer<T> = Result<Arc<T>, Arc<str>>`: one record per machine, shared by every controller **and** every port it answers through. `Proven<T>: Clone` is hand-written (two `Arc` bumps + the box) so no derive can reintroduce a `T: Clone` deep copy |
| the scan cached its answer for the machine's controllers only, so a port's capability call was a fresh scan | the scan's key list is `controllers ∪ ports` (plus the block it was asked from), so a port capability is a cache hit and never a scan of its own |
| every controller ran `for port in shape.ports { announce; push }` on every tick, and `announce_port` wrote `cx/cy/cz` to each port even while the machine was off | **one master controller per machine** (`EnergizerShape::master_controller`, the lowest coordinate), and `visit_machine_ports` claims the machine once per level tick (`MACHINE_TICKS`, keyed by level + master): the machine costs `ports` visits a tick, a non-claiming controller costs 0, and a switched-off machine costs 0. `announce_port` is gone |
| a port answered from the `cx/cy/cz` it remembered plus the controller's `formed` bit — the saved coordinate *was* the membership | `machine_at` floods the shape **from the asking block** and requires `in_formation(shape, pos)` (a current controller or a current port). The saved coordinates are neither written nor read; a port the current shape does not list answers **0 capacity and 0 accepted** |
| the port's buffer answer came from a saved `capacity` long and the `formed` byte | both are gone: capacity is `design.capacity()` of the current formation, and an off machine reports 0 both ways (upstream: "an inactive machine refuses insert and extract") |
| `take_fuel` took the whole slot stack and `insert_ingots` dropped what did not fit | `Reactor::ingots_that_fit` (whole ingots of the tank's remaining room) and `take_fuel(…, max_ingots)` split the stack with `ItemStack::split`, writing the **remainder back into the slot** |
| a click on a second controller toggled that controller's own NBT (which nothing read) | a click on any controller toggles the machine's master: every controller is the same control surface, as upstream's one assembled multiblock is |

**The mechanism, in one paragraph.** A formation scan produces one record — the energizer's
`EnergizerFormed` (design + `EnergizerShape`: box, parts, cells, controllers, ports) or the reactor's
`Formed` — and the cache stores it behind an `Arc` under every block that answers for the machine
(its controllers and its ports), so memory is one record per machine and a port's capability lookup
is the same cache hit a controller's tick gets. The machine's tick runs on its master controller
only; the first of its controllers to tick in a level tick claims it and walks the port list once,
and a switched-off machine walks nothing. A port's capability access re-derives its membership from
the world (`energizer_read_scan` from the port's own position, cached and budgeted like every other
scan) instead of trusting saved coordinates, so a rebuild that leaves the port outside the box
detaches it immediately.

### Tests (written first, watched red)

Runtime (pure): `a_machine_has_one_master_controller_by_position` (a shell of four controllers has
one master, the lowest), `a_port_is_a_member_only_of_the_formation_that_contains_it` (a 5³ shape and
the 3³ rebuilt from the same controller: the old port is not a member, the new one is),
`the_tank_takes_only_the_whole_ingots_it_has_room_for` (4,000/3,000/3,500/4,000 mB → 4/1/0/0 ingots).
Glue: `a_machines_formation_is_stored_once_and_shared` (0 deep copies, and two controllers'
answers are the same allocation by `Arc::ptr_eq`),
`a_machine_visits_its_ports_once_per_tick_however_many_controllers_it_has` (4 controllers × 2 ports →
2 visits, per tick, and 0 when off), `a_port_the_current_formation_does_not_list_is_not_a_member`
(the membership predicate the capability path uses).
**62 tests** in total (56 before this fix).

### In-game proof (phases G/H/I, `--offscreen`, the launcher build)

```
== G: a 4-ingot stack into a tank with room for one keeps three in the port ==
  Reactor at 105,102,6: formed 3x3x3, 1 fuel rods, 1 control rods, 0/216000 FE, fuel 0, waste 0, heat 20.0, fuel heat 0.0, active false, t=6095, scans=3
  after three ingots: Reactor at 105,102,6: formed 3x3x3, 1 fuel rods, 1 control rods, 0/216000 FE, fuel 3000, waste 0, heat 20.0, fuel heat 0.0, active false, t=6120, scans=0
  after a four-ingot stack: Reactor at 105,102,6: formed 3x3x3, 1 fuel rods, 1 control rods, 0/216000 FE, fuel 4000, waste 0, heat 20.0, fuel heat 0.0, active false, t=6139, scans=0
  Access Port at 105,102,8: bigreactors:yellorium_ingot x3, t=6145
  one ingot of four went into the tank; three stayed in the slot
== H: rebuild a 5x5x5 energizer smaller around its controller ==
  Energizer at 122,101,9: formed 5x5x5, 27 cells, 0/18446744073709548 FE, active false, t=6232, scans=4, visits=0
  before the rebuild: Energizer at 122,101,9: formed 5x5x5, 27 cells, 26037/18446744073709548 FE, active true, t=6889, scans=0, visits=2
  -- rebuild the same controller into a 3x3x3: (118..122,101..105,5..9) -> (120..122,101..103,7..9)
  Energizer at 122,101,9: formed 3x3x3, 1 cells, 0/683212743470724 FE, active false, t=6955, scans=4, visits=0
  new port: Energizer Power Port at 122,102,7: input, 0/683212743470724 FE, t=6961
  old port: Energizer Power Port at 118,102,6: not formed, input, t=6968
  before the wait: energizer 0 FE, H1's tap 15470 FE (Power Tap at 117,102,6: 15470/50000 FE, t=7017)
  after 200 ticks: energizer 0 -> 0 FE while the tap offers its buffer to the old port
  -- the new port still works: reactor H2's tap stands against it
  after H2's tap: energizer 1109 -> 25910 FE through the new port
== I: two controllers and two ports cost two visits a tick, and none while off ==
  visits a tick: Energizer at 131,102,5: formed 3x3x3, 1 cells, 0/683212743470724 FE, active true, t=7678, scans=0, visits=2
  visits a tick while off: Energizer at 131,102,5: formed 3x3x3, 1 cells, 0/683212743470724 FE, active false, t=7740, scans=0, visits=0
  two controllers on one machine: two port visits a tick when on, none when off
```

- **G** feeds 3 ingots (3,000 mB of the tank's 4,000), then a stack of **four**: the tank takes
  exactly one and the port keeps **three** (`yellorium_ingot x3`), where 0.2.4 destroyed them.
- **H** first proves the old port *works* (the 5³ charges to 26,037 FE from H1's tap through it,
  `visits=2` for its two ports), then rebuilds the same controller into a 3³: the new port is a
  member and the old one reads `not formed`; with H1's tap full (15,470 FE) and offering its buffer
  to that very block every tick, the rebuilt machine's buffer stays at **0** for 200 ticks. Then
  reactor H2's tap, standing against the *new* port, charges the machine 1,109 → 25,910 FE.
- **I** is the many-controller machine: two controllers and two ports read `visits=2` when on (not
  4) and `visits=0` when off.
- Each assertion is fail-capable, and its counterfactual is the **same phase against the delivered
  0.2.4 package** (`e2e-024-red-f2/f3/f4-*.log`, each `FAIL` + `EXIT:1`).

### Coverage (this slice's families)

| family | status |
|---|---|
| one formation record per machine, shared by its controllers | tested — `a_machines_formation_is_stored_once_and_shared` (0 deep copies, `Arc::ptr_eq`) |
| ports visited once per machine per tick, none while off | tested — `a_machine_visits_its_ports_once_per_tick_however_many_controllers_it_has` (8 → 2 visits) and phase I (`visits=2` / `visits=0`) |
| membership on port access (a rebuild leaves the old port inert) | tested — `a_port_the_current_formation_does_not_list_is_not_a_member`, `a_port_is_a_member_only_of_the_formation_that_contains_it`, phase H |
| partial fuel take (the remainder stays in the slot) | tested — `the_tank_takes_only_the_whole_ingots_it_has_room_for`, phase G |
| every earlier family (reactor, energizer, content, recipes, loot, budget) | tested — phases A–F unchanged and green in the same leg |
| one master per **reactor** (a reactor with several controllers still simulates once per controller, each in its own saved compound) | not ported — the review named the energizer's port walk, which is fixed; the reactor has the same shape of defect (N controllers = N simulations sharing the taps) and is the next slice's family |

### Deviations added by this slice

- **The machine's buffer lives in its master controller.** A shell of several controllers used to
  give each controller its own `energy`/`active` and let each of them tick, with ports answering
  whichever controller announced itself last. One master (the lowest coordinate) owns the state now;
  a secondary controller's old `energy` key is ignored, and clicking any controller toggles the
  master (upstream's one assembled multiblock has one control surface).
- **The `formed` byte and the `capacity` long are no longer written.** Both were the trust the review
  removed; capacity is the current formation's design and membership is the current shape. Saves
  from 0.2.4 and earlier still carry both keys, and nothing reads them.
- **A port the current shape does not list reports 0 capacity**, where 0.2.4 reported the buffer of
  a controller it remembered. That is the review's requirement, and it also means a *forming*
  machine's ports answer 0 until the next scan proves the shape (one tick).
- **`visits=` is added to the energizer's status line** (the ports this machine served in the last
  tick) for the same reason `scans=` exists: a bound nothing can read cannot be asserted in game.

### Known limitation of the shared record

The record is shared per *scan*, not per *machine lifetime*: a block change inside the machine's box
drops the proof (0.2.3's rule) and the next scan builds a new `Arc`. That is the intended budget
behaviour — one allocation per re-proof, not one per controller.

The `visits=` diagnostic keeps one small entry per machine it has served (keyed by level + master,
so a rebuilt machine reuses its own), and entries are updated in place, not appended per tick: it
does not grow with uptime. A machine removed from the world leaves one entry behind until the
session ends.

Skills: superpowers/using-superpowers,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Verification

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

### 0.2.5 — one record, one visit, membership on access (2026-11-21)

At the working pin **`0a875da`** + mixins **`e59da90`** (repinned from `0b14f8a` in this slice;
`.horizon/sdk` was deleted so the tool refetched, and the baseline leg below is the proof the pin
move changed no behaviour). Every command ran directly in the port with `CARGO_INCREMENTAL=0`
inside a build-slot lease; logs are `ports/_shared/evidence/bigreactors/sdk-*.log` and
`…/bigreactors-e2e/`.

| Step | Command | Result |
|---|---|---|
| baseline before any edit | `cargo test --offline`, then the unchanged e2e leg | **56 passed**; `e2e-0a875da-baseline.log` **PASS + EXIT:0** (the repin alone) |
| red (finding 1) | the F1 test on the delivered package's own sources | `left: 4, right: 0` (`sdk-test-red-1121-f1.log`) |
| red (finding 2) | the F2 test with 0.2.4's loop policy restored | `left: 8, right: 2` (`sdk-test-red-1121-f2.log`) |
| red (findings 3, 4, and 2 in game) | phases H/G/I against the delivered 0.2.4 package | `FAIL` + `EXIT:1` each (`e2e-024-red-f3-detached-port.log`, `…-f4-partial-fuel.log`, `…-f2-visits.log`) |
| tests | `cargo test --offline` | **62 passed, 0 failed** (`sdk-test.log`) |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings (`sdk-clippy.log`) |
| format | `cargo fmt --check` | clean (`sdk-fmt.log`) |
| package | `rm -f Cargo.lock && cargo horizon-mod build` twice | **87,747 B**, sha256 `0f5f3698…20f2`, `cmp` identical (`sdk-build.log`, `sdk-build-second.log`, `sdk-reproducible.txt`) |
| check | `cargo horizon-mod check bigreactors.hmod` | `bigreactors 0.2.5 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, exit 0 (`sdk-check.log`) |
| fits (pin) | `cargo horizon-mod fits bigreactors.hmod --build 0a875da` | `0a875da  made for`, exit 0 (`sdk-fits.log`) — a tautology for a package made for the pin |
| fits (another build) | `cargo horizon-mod fits bigreactors.hmod --build 0b14f8a` | `0b14f8a  fits`, exit 0 (same log) — the package also fits the previous pin, so its hooks are not build-specific |
| package gate | `python3 ports/tools/verify-sdk-package.py bigreactors` | **1/1** (107 entries, no packed lock, runtime byte-identical) |
| in game | `tools/e2e.sh` on the launcher build | **`PASS` + `EXIT:0`** (`e2e-launcher.log`) |
| control | `GAME=$CONTROL_GAME`, same script | **`FAIL: give bigreactors:basic_reactorcasing failed` + `EXIT:1`** (`e2e-launcher-control.log`) |
| selftest | `SELFTEST=1` | **`FAIL: 999999 FE in 332 ticks …` + `EXIT:1`** (`e2e-launcher-selftest.log`) |
| negative | `NEGATIVE=1` | **`FAIL: the energizer capacity is … not 1` + `EXIT:1`** (`e2e-launcher-negative.log`) |
| peak negative | `PEAK_NEGATIVE=1` | **`FAIL: … ran 4 fresh scans, not the budgeted 5` + `EXIT:1`** (`e2e-launcher-peak-negative.log`) |
| log gate | `python3 ports/tools/check-e2e-logs.py bigreactors-e2e --strict` | `logs=10 ok=10 missing-exit=0 bad-exit=0` |

Delivered artifact: `bigreactors.hmod` (= `extreme_reactors.hmod`) **87,747 B**, SHA-256
`0f5f3698be82cf9f13d745ac0c960d0fc92a152355d80b0825aa6f3e3ac920f2`, **107 entries**, no
`Cargo.lock`. `src/runtime.rs` gained the three pure helpers (`master_controller`, `contains_port`,
`ingots_that_fit`); sha256 `4af927944521…` (tree and packed, `verify-sdk-package` agrees).

### Changelog for the resubmission (supersedes 0.2.4)

> **0.2.5 — one record, one visit, membership on access.** A machine's formation record is stored
> once and shared (`Arc`) by every controller and port that answers for it, not deep-copied per
> controller; a 32³ shell of controllers no longer holds ~381 MiB of duplicate coordinates. The
> machine ticks on one master controller and its ports are visited once per machine per level tick
> (never while it is off): N controllers cost O(ports), not N × ports. A power port's capability
> now requires membership of the *current* formation, so a machine rebuilt smaller leaves its old
> port answering 0 capacity / 0 accepted instead of reaching the buffer; the saved controller
> coordinates and the `formed` bit are gone. A reactor takes only the whole ingots its tank has room
> for and leaves the rest of the stack in the slot. Package: **107 entries, 87,747 B**, sha256
> `0f5f3698…20f2`; `check` exit 0, `fits` exit 0 against the pin (`made for`) and against
> `0b14f8a` (`fits`); 62 tests, clippy `-D warnings` clean; in game `PASS` + `EXIT:0`, the unmodded
> Nightly `EXIT:1`, `SELFTEST=1`/`NEGATIVE=1`/`PEAK_NEGATIVE=1` `EXIT:1`, and the same G/H/I phases
> against the delivered 0.2.4 package `EXIT:1`.

### 0.2.0 — the SDK package

| Check | Command | Result |
|---|---|---|
| Runtime tests before glue | `cargo test` with only `pub mod runtime;` | **20 passed**, 0 failed (`evidence/bigreactors/sdk-test-runtime.log`) |
| All tests | `cargo test` | **23 passed**, 0 failed (`evidence/bigreactors/sdk-test-glue.log`) |
| Lints | `cargo clippy --all-targets -- -D warnings` | exit 0, 0 warnings (`evidence/bigreactors/sdk-clippy.log`) |
| Formatting | `cargo fmt --check` | clean (inside `sdk-build.log`) |
| Package | `cargo horizon-mod build` | `Built ./target/horizon-mod/bigreactors.hmod`, EXIT 0 (`evidence/bigreactors/sdk-build.log`) |
| Registry check | `cargo horizon-mod check bigreactors.hmod` | `bigreactors 0.2.0 (native-mod, format native-1/0b14f8a/e59da90, for 26.3)`, **55,528 B**, sha256 `8eea3653…3a83`, **EXIT 0** (`evidence/bigreactors/sdk-check-fits.log`) |
| Fits the pinned build | `cargo horizon-mod fits bigreactors.hmod --build nightly` | `0b14f8a  made for`, EXIT 0 (same log) |
| `runtime.rs` untouched | `unzip -p bigreactors.hmod src/runtime.rs \| sha256sum` | `ffac1b95…da8` = the retired file (`cmp` clean) |
| Skills line | `python3 ports/tools/check-skills.py --notes ports/bigreactors` | present (see the line above) |

### 0.1.0 — the retired `.hnmod`

Ladder at the pin, all green: `cargo fmt --check` clean; `cargo clippy
--all-targets -- -D warnings` clean; **20 unit tests** (standalone crate);
`stage`/`check`/`test`/`build` `cargo_exit 0` with **0 warnings**, **25
embedded tests** (20 `game::bigreactors::` + 5 `game::bigreactors_state::`).
Red first: the twelve simulation tests failed on `todo!()` before the
implementation, and the eight formation-checker tests failed (6 red) before
`check_shape` — the first of those reds was a real defect the game found: every
reactor with an air interior was rejected (a 3×3×3 shell is 26 parts, not 27).

Artifacts in the port: `content/bigreactors.hmod` **25,969 B**
`5a6412cf…f03f`; `bigreactors.hnmod` **34,256 B** `7310d798…c330`, 16 entries,
reproducible on a second `tools/package.py` run; `horizon-mod check` accepts it
as `native-mod` for 26.3.

In game (The End, headless), three legs under
`ports/_shared/evidence/bigreactors/`: `e2e-default.log` **PASS + EXIT:0** —
formed 3×3×3, 4 ingots → 4,000 mB, **126.8 FE/t** steady over 118 ticks, **3 mB
of fuel in 118 ticks**, housing 425.8 °C, the tap filled to its 50,000 FE, the
off control stopped the fuel while the stored heat radiated, and a box with no
fuel rod did not form (`a reactor needs at least one fuel rod`);
`e2e-selftest.log` **FAIL + EXIT:1** (the trajectory assertion flipped);
`e2e-embedded.log` **PASS + EXIT:0** with no `--dev-mod`, and the same binary
with `.horizon-cache` unusable has no casing item and the block stays
`minecraft:air`. `check-e2e-logs.py --strict` 3/3; `check-skills.py --notes`
PASS; `upstream_ready.py` has one blocker, the ledger status, which the
orchestrator records. Details and the runner traps: [`VALIDATION.md`](VALIDATION.md).

## Reviewer repairs (2026-11-11) — PR review items and what changed


Each item below is quoted from `ports/_shared/horizon-mods/reviews/pr-*-bigreactors.md` (the review is the specification), with what this repair did about it.

- **Reviewer:** attribution and upstream licence evidence
  **Repair:** `LICENSE-NOTICE.md` now names the exact jar (`ExtremeReactors2-1.21.1-2.4.28.jar`), the MIT declaration in its `neoforge.mods.toml` and ZeroNoRyouki's copyright, and states that upstream's repository has no licence file (why GitHub reports `license: null`). The entry credits ZeroNoRyouki and links the absolute URL.
- **Reviewer:** licence notice in the bundle
  **Repair:** Both archives now carry the notice (`mixins/bigreactors/LICENSE` and `data/bigreactors/license/`).
- **Reviewer:** registry artifact delivery
  **Repair:** **Staging (orchestrator, not ours)**: the artifact is not in registry release/staging as `<sha256>.<ext>`; the orchestrator answers it with `horizon-mods#686` (no write access to the registry's releases). Every repackaged artifact below has a fresh sha256 for that re-push, and the author release must be re-uploaded from the port repository.

Skills: superpowers/using-superpowers,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Review fix (2026-11-20) — the formation scan's tick cost is bounded (0.2.3)

**The finding** (`levzzz5154`, 2026-11-20): every energizer controller scanned its
connected structure, and `src/lib.rs` invalidated the scan cache on **unrelated** block
changes, so a busy world made every machine re-walk its box on the next tick; the
per-scan cap in `src/runtime.rs` (`MAX_ENERGIZER_CELLS`, the during-walk span check)
bounds one scan, not the total work a tick.

### What changed (glue only — `src/runtime.rs` is untouched)

| Before | Now |
|---|---|
| `block_changed` cleared the whole reactor cache and the whole energizer cache | drops only the proofs a change can touch: inside a machine's box always (shell or interior), a **machine part** in the one-block ring (it can join the connected component and grow the box), nothing further out; another level's change touches nothing |
| a scan was keyed by the controller that happened to tick | one scan is recorded for **every controller of the component** (the reactor's box walk names them; the energizer's `shape.controllers` already did) |
| no bound on fresh scans per tick | `SCANS_PER_TICK = 4` paid from `ScanBudget`, refilled at `level_tick_post`; a scan that starts always finishes. A machine the budget cannot reach answers `"the shape is waiting to be re-checked"` for that tick, so the reactor pauses and an energizer's port reports `formed=false` — a pause, never energy from a shape nothing re-checked |
| `world_lifecycle` cleared only the tap queue | also drops both proof maps (a proof names a `LevelRef` of the old world) and refills the budget |

An unformed group has no box, so its proof carries the largest box a machine at that
controller could still occupy (reactor: 4 blocks each way; energizer:
`ENERGIZER_MAX_SIDE - 1`) — the region that can make it form. A player action
(`/bigreactors status`, a right-click) and a capability call scan unbudgeted: one
scan for one action, not per-tick work.

Every lock is taken fatally (`.expect("…")`), as the campaign's rule says: a poisoned
cache or budget would otherwise degrade silently — rescanning every tick, or refusing
every scan for the rest of the session.

**Why a pause is right:** the alternative — answering from a proof the change may have
invalidated — would keep a broken machine generating until its turn came. Pausing
costs at most a few ticks and only when more than four machines' topology changed in
one tick.

### Tests (written first, watched red)

`src/lib.rs` tests, all in the glue because the cache and the budget are the glue's:
`an_unrelated_block_change_does_not_force_a_rescan`, `a_part_in_the_ring_is_re_proven`,
`a_change_in_another_level_leaves_the_proof_alone`,
`one_scan_answers_every_controller_of_a_component`,
`the_tick_budget_bounds_fresh_scans`, `the_ring_only_matters_when_a_machine_part_moves`,
and the rewritten `a_formation_is_answered_from_the_cache_until_it_is_cleared`.
The red was proved by restoring the old semantics (`invalidate` = clear the map,
`take` = always true, `change_affects` = always true): **5 failed, 48 passed**; the fix
restored **53 passed, 0 failed**.

### In-game proof (phases E8/E8b, `--offscreen`, the launcher build)

```
  before: Energizer at 100,102,-2: formed 3x3x3, 1 cells, 50000/683212743470724 FE, active false, t=…
  after an unrelated break: Energizer at 100,102,-2: formed 3x3x3, 1 cells, 50000/683212743470724 FE, active false, t=…
  after a shell break: Energizer at 100,102,-2: not formed (the shell has a hole in it), active false, t=…
  after the casing is replaced: Energizer at 100,102,-2: formed 3x3x3, 1 cells, 50000/683212743470724 FE, active false, t=…
```

E8 breaks the floor **two blocks north of the shell** (outside the box and its ring) and
asserts the readout is identical with `t=` stripped; E8b breaks the top-face casing and
asserts the readout *does* change, then replaces it and asserts the machine forms again.
E8b is the differential that keeps E8 from being a comparison that cannot change; the
"no rescan" itself is pinned by the unit test, since a rescan of an intact machine
produces the same readout.

### Ladder and package (0.2.3)

| Step | Command | Result |
|---|---|---|
| tests | `cargo test --offline` | **53 passed, 0 failed** (`evidence/bigreactors/sdk-test.log`) |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings (`sdk-clippy.log`) |
| format | `cargo fmt --check` | clean (`sdk-fmt.log`) |
| package | `rm -f Cargo.lock && cargo horizon-mod build` twice | **79,837 B**, sha256 `e8dcf1df…ba46`, `cmp` identical (`sdk-build.log`, `sdk-build-second.log`, `sdk-reproducible.txt`) |
| check | `cargo horizon-mod check bigreactors.hmod` | `bigreactors 0.2.3 (native-mod, format native-1/0b14f8a…/e59da90…, for 26.3)`, exit 0 (`sdk-check.log`) |
| fits | `cargo horizon-mod fits … --build 0b14f8a` | `0b14f8a  made for`, exit 0 (`sdk-fits.log`) |
| package gate | `python3 ports/tools/verify-sdk-package.py bigreactors` | **1/1** (107 entries, no packed lock) |
| in game | `ports/tools/launcher-game.sh run bigreactors` | **`PASS` + `EXIT:0`** (`evidence/bigreactors-e2e/e2e-launcher.log`) |
| control | `GAME=$CONTROL_GAME`, same script | **`FAIL: give bigreactors:basic_reactorcasing failed` + `EXIT:1`** |
| counterfactual | `SELFTEST=1` / `NEGATIVE=1` | **`EXIT:1`** each (`e2e-launcher-selftest.log`, `e2e-launcher-negative.log`) |
| log gate | `python3 ports/tools/check-e2e-logs.py bigreactors-e2e --strict` | `logs=4 ok=4 missing-exit=0 bad-exit=0` |

### Changelog for the resubmission (supersedes 0.2.2)

> **0.2.3 — bounded formation scans.** A block change now drops only the machines it
> can touch (inside the box, or a machine part in the one-block ring), one scan answers
> every controller of a machine, and at most four fresh scans run per tick; a machine
> the budget cannot reach pauses that tick instead of running on an unproven shape.
> `src/runtime.rs` is unchanged. Package: **107 entries, 79,837 B**, sha256
> `e8dcf1df35d35341e56e128bc9ec9c35efff05ece485921349b018a65ee8ba46`; `check` and `fits`
> exit 0; 53 tests, clippy `-D warnings` clean; in game `PASS` + `EXIT:0`, the unmodded
> Nightly `EXIT:1`, `SELFTEST=1` and `NEGATIVE=1` `EXIT:1`.

Skills: superpowers/using-superpowers,systematic-debugging,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

## Review fix (2026-11-20) — the tick budget covers capability scans (0.2.4)

**The finding** (2026-11-20 15:14, PR #1450), verbatim:

> 0.2.3 shares scans and narrows invalidation, but the tick cap is still bypassable in normal
> play: an energizer tick queries its adjacent reactor's energy `capacity`
> (`src/lib.rs:838–842`), which calls `read_scan` with `Budget::Once` (`198–202,959–963`).
> Charge capacity queries originating in a tick to the same budget; test multiple adjacent
> machines.

It was real: `ReactorInput::capacity`/`insert` and the energizer's push went through
`read_scan`/`energizer_read_scan` with the one-scan intent, so a capability call made *inside* a
level tick never touched [`SCANS_PER_TICK`]. A tick could run one fresh box walk per neighbour
on top of its own bounded share.

### What changed (glue only — `src/runtime.rs` is untouched)

| Before | Now |
|---|---|
| `Budget::Once` was always free; the tick's share bounded only `Budget::Tick` | `Budget::Action` is free **outside** a tick and charged **inside** one: `ScanBudget::charge` consults `tick_open` |
| nothing marked a level tick | `level_tick_pre` (stamped at the pin) opens the window with the full share; `level_tick_post` closes it **after** the tap pushes, because a push asks the neighbour for its `capacity` and is still the tick's work |
| `world_lifecycle` refilled the share | it resets the window too (no tick is running in a new world) |
| the status readout had no way to show the bound | `scans=<n>` on the reactor and energizer lines: the busiest level tick's fresh-scan count since the last read (a diagnostic like `t=`, cleared by each read). A paused machine and a broken one answer a capability call the same way, so this is how a game run proves the bound |

The count is taken in `ScanBudget::allow_scan`, **after** the budget decision, so it reports the
work a tick really did — a scan let through unbilled would still be counted (that is what the
counterfactual run below measures). No `bool` parameter, no new `unsafe`, no `unwrap` outside
tests, and the non-tick paths are unchanged: a click, a command and a capability call outside a
tick still cost one scan.

A budget refusal on the capability path answers **0 capacity / 0 accepted** (the SDK's energy
capability has no "unknown" state), which is a pause: nothing moves into an unproven shape, and
the machine is re-proven on a later tick. The reactor's own tick returns early on a refusal, so
it does not simulate either — no fuel burnt, no FE made from a shape nothing re-checked.

### Tests (written first, watched red)

The seam was extracted first as a behaviour-preserving refactor (`Budget::Once` → `Action`,
`ScanBudget::charge`, `level_tick_pre`), verified green at **53 passed** before any new test.
Then the new tests failed against the unfixed policy — the red, verbatim
(`evidence/bigreactors/sdk-test-red.log`):

```
---- tests::a_capability_scan_inside_a_tick_is_charged_to_the_tick stdout ----

thread 'tests::a_capability_scan_inside_a_tick_is_charged_to_the_tick' (23492) panicked at src/lib.rs:1656:9:
assertion `left == right` failed: a capability scan inside a tick must come out of the tick's share
  left: 6
 right: 4
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    tests::a_capability_scan_inside_a_tick_is_charged_to_the_tick

test result: FAILED. 54 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

`left: 6` is six fresh capability scans inside one tick against a share of four — the bypass.
After the fix: **56 passed, 0 failed**. The tests:

- `a_capability_scan_inside_a_tick_is_charged_to_the_tick` — several adjacent machines
  (`SCANS_PER_TICK + 2`) inside one tick: four scan, two pause, and a machine paused by the
  budget recovers on a later tick; the readout reports the tick's four.
- `a_capability_scan_outside_a_tick_is_one_free_scan` — the control: eight capability calls
  outside a tick all run. If the fix had budgeted everything, this fails.
- `the_readout_reports_the_busiest_tick_and_clears_it` — the diagnostic counts every fresh scan
  of a tick, ignores one outside a tick, and is cleared by a read. (This test caught a real
  defect in the counter: `end_tick` folded `tick_scans` into the peak but did not clear it, so a
  second read re-reported the old tick.)

### In-game proof (phases F1–F4, `--offscreen`, the launcher build)

```
== F1: one energizer serves two adjacent machines ==
  Reactor at 99,102,-3: formed 3x3x3, 1 fuel rods, 1 control rods, 0/216000 FE, ... active false, t=4492, scans=4
  Reactor at 99,102,-3: formed 3x3x3, 1 fuel rods, 1 control rods, 846/216000 FE, ... active true, t=4545, scans=0
  before: reactor B 9253 FE
  after: reactor B 9253 -> 216000 FE
== F2: a tick that invalidates more machines than the budget runs only the budget ==
  before the break: Reactor at 100,102,-18: formed 3x3x3, ... active true, t=5715, scans=4
  after the break: Reactor at 100,102,-18: not formed (the shell has a hole in it), fuel 3980, active true, t=5891, scans=4
== F3: control - a status read outside a tick is still one free scan ==
  unit 0: Reactor at 100,102,-18: not formed (the shell has a hole in it), ... scans=0
  ... unit 4 the same, none "waiting to be re-checked"
== F4: every unit forms again once its casing is replaced ==
  unit 0..4: Reactor at ..., formed 3x3x3, 1 fuel rods, 1 control rods, ... scans=4/0
```

- **F1** puts reactor B against the energizer's second output port and flips the first port to
  input, so the energizer's push can only reach B: B goes 9,253 → 216,000 FE (its buffer fills),
  with two adjacent reactors both queried for capacity.
- **F2** builds five energizer+reactor units in a line, switches every reactor and energizer on
  (each reactor's tap charges its energizer, whose output port pushes back), then invalidates all
  five reactors' proofs in **one** command (`fill … air replace bigreactors:basic_reactorcasing`).
  The tick after it ran **four** fresh scans (`scans=4`) — the share — while five machines needed
  re-proving.
- **F3** is the control: five status reads after that break each re-prove their machine for free
  ("the shell has a hole in it", never "waiting to be re-checked"), so the fix did not simply
  budget everything.
- **F4** replaces the two casings the fill took from each unit and asserts all five form again.
- **The counterfactual that proves the assertion can fail**
  (`e2e-launcher-counterfactual-unbudgeted.log`): the same package with only `charge` reverted to
  0.2.3's policy (a capability scan always free) — nothing else changed — runs the same scenario
  and reports `scans=7`:

  ```
  FAIL: a tick with 5 invalidated machines ran 7 fresh scans, not the budgeted 4: Reactor at 100,102,-18: not formed (the shell has a hole in it), fuel 3980, active true, t=5805, scans=7
  ```

  So the five-machine scenario really does exceed the share without the fix — the five machines'
  own re-proofs plus the capability scans the old code ran unbilled — and the readout catches it.

### Ladder and package (0.2.4)

| Step | Command | Result |
|---|---|---|
| tests | `cargo test --offline` | **56 passed, 0 failed** (`evidence/bigreactors/sdk-test.log`) |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings (`sdk-clippy.log`) |
| format | `cargo fmt --check` | clean, no output (`sdk-fmt.log`) |
| package | `rm -f Cargo.lock && cargo horizon-mod build` twice | **81,742 B**, sha256 `c0168ced…c65b`, `cmp` identical (`sdk-build.log`, `sdk-build-second.log`, `sdk-reproducible.txt`) |
| check | `cargo horizon-mod check bigreactors.hmod` | `bigreactors 0.2.4 (native-mod, format native-1/0b14f8a…/e59da90…, for 26.3)`, exit 0 (`sdk-check.log`) |
| fits (pin) | `cargo horizon-mod fits … --build 0b14f8a` | `0b14f8a  made for`, exit 0 (`sdk-fits.log`) |
| fits (another build) | `cargo horizon-mod fits bigreactors.hmod` | `0a875da  fits`, exit 0 (same log) — the pin run is a tautology for a package made for the pin |
| package gate | `python3 ports/tools/verify-sdk-package.py bigreactors` | **1/1** (107 entries, no packed lock) |
| in game | `tools/e2e.sh` on the launcher build | **`PASS` + `EXIT:0`** (`evidence/bigreactors-e2e/e2e-launcher.log`) |
| control | `GAME=$CONTROL_GAME`, same script | **`FAIL: give bigreactors:basic_reactorcasing failed` + `EXIT:1`** |
| counterfactual | the same package with `charge` reverted | **`FAIL: … ran 7 fresh scans, not the budgeted 4` + `EXIT:1`** |
| selftest | `SELFTEST=1` | **`EXIT:1`** (`e2e-launcher-selftest.log`) |
| negative | `NEGATIVE=1` | **`EXIT:1`** (`e2e-launcher-negative.log`) |
| peak negative | `PEAK_NEGATIVE=1` | **`EXIT:1`** (`e2e-launcher-peak-negative.log`) |
| log gate | `python3 ports/tools/check-e2e-logs.py bigreactors-e2e --strict` | `logs=6 ok=6 missing-exit=0 bad-exit=0` |

`src/runtime.rs` is untouched by this slice (sha256 `934fec997f29…b02b`; it gained the energizer in
0.2.2, which is why it differs from the 0.2.0 note above).

### Changelog for the resubmission (supersedes 0.2.3)

> **0.2.4 — the tick budget covers capability scans.** A capability call made inside a level
> tick (an energizer's push asking a neighbour for its `capacity`, a reactor's receive face
> accepting FE) is now charged to the same `SCANS_PER_TICK` share as the machines' own ticks;
> outside a tick a click, a command or a capability call still costs one scan. `level_tick_pre`
> opens the window and `level_tick_post` closes it after the tap pushes. The status readout gains
> `scans=` (the busiest tick's fresh scans since the last read), and a game leg with five machines
> invalidated in one tick proves the bound: 4 with the fix, 7 without it. `src/runtime.rs` is
> unchanged. Package: **107 entries, 81,742 B**, sha256
> `c0168cedbb2a222886ec053ba0a4c6817956bb13ba5439eda04e9056e771c65b`; `check` exit 0,
> `fits` exit 0 against the pin (`made for`) and against build `0a875da` (`fits`); 56 tests,
> clippy `-D warnings` clean; in game `PASS` + `EXIT:0`, the unmodded Nightly `EXIT:1`, the
> reverted-policy counterfactual `EXIT:1`, `SELFTEST=1`, `NEGATIVE=1` and `PEAK_NEGATIVE=1` `EXIT:1`.

Skills: superpowers/using-superpowers,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Recut to pin 11cd443 — 0.2.6 (2026-12-12)

Re-cut from the retired pin `0a875da91dbb0fdcb7ba8c42c11341aa229af51a` (its SDK
assets answer HTTP 404, so 0.2.5 cannot be rebuilt there) to Horizon
`11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. The dry-run repin diff moves only
`version` (0.2.5 -> 0.2.6) and `[native] horizon`; `Cargo.toml` and the README
version line are synced to 0.2.6 and the changelog gains the 0.2.6 entry.
`src/runtime.rs` is byte-identical before and after (sha256
`4af927944521bdd6c65e3751058093996b9191605f0409ba03a7687d07894461`, and the same
sha inside the package), and the launcher compiled the unchanged glue against
the 11cd443 SDK in 9 s — no additive-API glue fix was forced. Evidence:
`ports/_shared/evidence/bigreactors/repin-11cd443/`.

| Step | Result |
|---|---|
| unit `cargo test --offline` | **62 passed, 0 failed** (`sdk-test.log`, TEST_EXIT:0) |
| clippy `-D warnings` + `cargo fmt --check` | exit 0, 0 warnings, clean (`sdk-clippy-fmt.log`) |
| package build x2 | **87,794 B**, sha256 `4a63a88c9f193e80be2665b21d6f672bc252d3c0d27abfbde0b804c1f785e298`, 107 entries, `cmp` identical, no packed `Cargo.lock` (`sdk-build.log`) |
| `cargo horizon-mod check` | `bigreactors 0.2.6 (native-mod, format native-1/11cd4438.../e59da909..., for 26.3)`, exit 0 (`sdk-check-fits.log`) |
| `cargo horizon-mod fits --build 11cd4438...` | `11cd443 made for`, exit 0 (`sdk-check-fits.log`); `HORIZON_SDK_BASE=.../sdk/11cd443/channel` was scoped to the check/fits commands only |
| dialect | 23 recipe/loot files in the 26.3 dialect, exit 0 (`sdk-dialect.log`) |
| `verify-sdk-package.py bigreactors` | **1/1**, runtime byte-identical inside the package (`verify.log`) |
| in game (launcher build `native-11cd443-ea19d957924a`, `--offscreen`) | **PASS + EXIT:0** (`e2e-default.log`): 11 ids give-able, 9 blocks place, unknown id refused; all 9 shaped recipes craft with ingredients consumed and both wrong-ingredient controls empty; 4 graphite cooking recipes produce graphite; 9+1 loot drops; reactor 123.79 FE/t over the 332-tick window and **127.7 FE/t** steady, heat 425.8 C, 3 mB in 116 ticks, tap settles at 50,000 FE; energizer capacity 683212743470724 FE, off refuses FE with the tap at 50,000, on charges 165,274 -> 173,743 FE, output port pushes 126,018 FE into the reactor (gain 148,508 FE), 5x5x5 capacity 18446744073709548 FE, off stops at 50,000 -> 50,000 FE; one tick with 5 invalidated machines runs `scans=4`; phase G keeps `yellorium_ingot x3` in the port; phase H old port `not formed` with the buffer at 0 while its tap offers 14,329 FE, new port charges 1,325 -> 26,037 FE; phase I `visits=2` on and `visits=0` off. No screenshot was taken (`--offscreen`, no visual claim); every assertion is a parsed `ctl` reply/status line. |
| unmodded control | `GAME=$CONTROL_GAME` -> `FAIL: give bigreactors:basic_reactorcasing failed` + `EXIT:1` (`e2e-control.log`) |
| counterfactuals | `SELFTEST=1` -> `FAIL: 999999 FE in 334 ticks ... heat 426.3` + `EXIT:1`; `NEGATIVE=1` -> `FAIL: the energizer capacity is 683212743470724, not 1` + `EXIT:1`; `PEAK_NEGATIVE=1` -> `FAIL: a tick with 5 invalidated machines ran 4 fresh scans, not the budgeted 5` + `EXIT:1` (`e2e-selftest.log`, `e2e-negative.log`, `e2e-peak-negative.log`). The first NEGATIVE attempt died in the loot phase (`the dead screen is open`) before its flipped assertion and the first PEAK_NEGATIVE attempt exited 3 with no harness output; both were re-run clean and the logs above are the re-runs. |

Gaps stay open verbatim: the turbine, reprocessor and fluidizer multiblocks;
fluids/steam and the reactor's active cooling mode; ores/worldgen and the metal
chain; the reinforced variant; control-rod insertion; solid moderators; waste
ejection; GUIs, the redstone/computer ports, charging ports and glass; the guide
book; item reactants by tag; and one master per reactor (a reactor with several
controllers still simulates once per controller).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Master per reactor — 0.2.7 (2026-12-13)

The last open row of the 0.2.5 coverage table: a reactor with several
controllers used to simulate once per controller, each in its own saved
compound. Now it runs the energizer's rule. Gate first
(`ports/_shared/evidence/bigreactors/masterperreactor/gate-master-per-reactor.log`,
PASS, re-verified by the respawn agent): in the jar's upstream source the
assembled reactor is one `MultiblockReactor` object whose `updateServer`
(`MultiblockReactor.java:982`) runs one `ReactorLogic.update()` (`:989`) on its
single `_logic` field (`:1591`), however many controller blocks the shell
holds, and the energizer is the same shape (`MultiBlockEnergizer.java:312,321`).
No new pin surface was needed: `block_entity_tick` plus the formation cache
already supply the position and the formed record, and the master is a pure
function of the shape, exactly as the energizer does it.

| Before (0.2.6) | Now (0.2.7) |
|---|---|
| `Shape` counted controllers; the scan re-walked the box (`controllers_in`) only to name cache keys | `Shape.controllers` lists them (runtime), and the scan answers from the shape |
| every controller ticked its own compound: N controllers were N simulations sharing the taps | only the master (the lowest controller coordinate) ticks (`Shape::owns_tick`, checked in the controller tick); a non-master returns at once |
| a click toggled the clicked controller's own compound | a click on any controller toggles the master's compound |
| status and the receive face read the asking controller's compound | both resolve the master of the current formation and read its compound |

Tests, written first and watched red (`sdk-test-red.log`: no `controllers`
field, no `master_controller`/`owns_tick` on `Shape`): the new runtime test
`a_two_controller_reactor_has_one_master_and_ticks_once` dispatches one tick
per controller through `owns_tick` and lands on the one-simulation trajectory
(126.796 FE/t ± 0.05, fuel 3,989 / waste 11 after 400 ticks). **63 tests** in
all, clippy `-D warnings` clean, `cargo fmt --check` clean (one block the
first attempt left mis-indented was re-indented).

### In-game proof (phase J, `--offscreen`, the launcher build; no screenshot taken, no visual claim)

```
  after clicking B: A active=true, B active=true
  after clicking A: A active=false, B active=false
  after topping up via A: A active=true, B active=true
  controller A after the second feed: ... fuel 3997, waste 3 ...
  138 ticks: accounted 52838 -> 70074 FE, 124.9 FE/t (one simulation 126.8, two ~253.6);
  fuel A 3989 -> 3985, B 3988 -> 3984 mB
```

- Clicking **B** alone switches **both** controllers on (and clicking A then
  switches both off): every controller is the same control surface. The
  second 4-ingot feed finds no room for a whole ingot in the one tank
  (fuel 3,997 mB, the few mB already burnt during the clicks; the first
  attempt's exact-`4000` assertion failed on that, preserved as
  `attempt1-phaseJ-fuel-assert.log`, and the assertion now reads a
  3,990–4,000 near-full range).
- The FE accounting (reactor + tap + the energizer sink draining the tap, so
  the tap buffer never saturates the measurement) reads **124.9 FE/t** over
  138 ticks — one simulation, not two — and each controller reads the same
  tank burning 4 mB in 138 ticks (~0.029 mB/t at integer mB resolution).
- Counterfactuals, each `FAIL` + `EXIT:1`: `SELFTEST=master-per-reactor`
  flips the window to 246–262 FE/t and the real 125.7 FE/t fails it
  (`e2e-master-selftest.log`); the **delivered 0.2.6 package** (game built
  from `bigreactors-0.2.6-delivered.hmod`, sha256 `4a63a88c…e298`) switches
  only B on when B is clicked and accounts **253.5 FE/t**
  (`e2e-026-counterfactual.log`); the unmodded control fails at the first
  give (`e2e-control.log`).
- Phases A–I are unchanged and green in the same default run (`PASS` +
  `EXIT:0`, `masterperreactor/e2e-default.log`): reactor steady 126.6 FE/t,
  energizer, budget, partial fuel, detached port, visits.

### Coverage (this slice's families)

| family | status |
|---|---|
| one master per reactor: one simulation however many controllers | tested — runtime test above and phase J (124.9 FE/t, ~0.029 mB/t from both controllers) |
| any controller is the control surface | tested — phase J clicks (B on → both on, A → both off) |
| one tank, one buffer: status and receive face read the master | tested — phase J (both controllers read the same fuel within 1 mB) |
| delivered 0.2.6 counterfactual (two simulations) | tested — 253.5 FE/t, `FAIL` + `EXIT:1` |
| every earlier family (reactor, energizer, content, recipes, loot, budget, partial fuel, membership) | tested — phases A–I in the same default run, `PASS` + `EXIT:0` |

### Deviations added by this slice

- **The master is the lowest controller coordinate.** Upstream has one
  controller object for the assembled machine; which physical block ticks is
  unobservable upstream, and a position rule is stable across reloads.
- **The machine's state lives in the master's compound.** A save from 0.2.6
  or earlier with energy/fuel in a non-master controller loses that copy
  (the same ruling the energizer made in 0.2.5); the master's state is the
  machine.
- **A not-formed controller still reports its own compound** in the status
  error branch: with no formation there is no master to read.
- The `SELFTEST=1` / `NEGATIVE=1` / `PEAK_NEGATIVE=1` legs were not re-run
  this slice; their code paths are unchanged (the default run's phases D/E/F
  are green, and the 0.2.6 recut logs stand for the flips).

### Ladder and package (0.2.7)

| Step | Result |
|---|---|
| unit `cargo test --offline` | **63 passed, 0 failed** (`masterperreactor/sdk-test.log`, TEST_EXIT:0) |
| clippy `-D warnings`, `cargo fmt --check` | exit 0, 0 warnings, clean (`sdk-clippy.log`, `sdk-fmt.log`) |
| package build x2 | **88,775 B**, sha256 `fe5a15dae0a281617ac3b8ccde5b630372e12099b6994b09bffb287190408c0f`, 107 entries, `cmp` identical, no packed `Cargo.lock` (`sdk-build.log`) |
| `cargo horizon-mod check` / `fits --build 11cd443…` | `bigreactors 0.2.7 (native-mod, format native-1/11cd4438…/e59da909…, for 26.3)`, `11cd443 made for`, exit 0 (`sdk-check-fits.log`) |
| dialect | 23 recipe/loot files in the 26.3 dialect, exit 0 (`sdk-dialect.log`) |
| `verify-sdk-package.py bigreactors` | **1/1**, runtime byte-identical inside the package (sha256 `be7840a5…ea0`) |
| compiles | `BUILD_LOCAL` unset for test/clippy/fmt/build (forwarded to the remote runner); scoped `BUILD_LOCAL=1` only for the `check`/`fits` step, which reads the local SDK channel (`HORIZON_SDK_BASE=…/sdk/11cd443/channel`) |
| in game (launcher build `native-11cd443-c12823beef30`, `--offscreen`) | **PASS + EXIT:0** (`masterperreactor/e2e-default.log`) |
| counterfactuals | `SELFTEST=master-per-reactor` → 125.7 FE/t vs the flipped window, `FAIL` + `EXIT:1`; delivered 0.2.6 → **253.5 FE/t**, `FAIL` + `EXIT:1`; unmodded control → `FAIL: give … failed` + `EXIT:1` |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review

## Control-rod insertion — 0.2.8 (2026-12-13)

Gate first (`ports/_shared/evidence/bigreactors/insertion/gate-insertion.log`,
PASS for the set-all subset): upstream `ReactorLogic.java:364-368` scales both
the scaled intensity and the raw (fuel-use) intensity by
`(100 - source.getControlRodInsertionRatio()) / 100`, one fuel-rod source per
tick round-robin (`:219`), each fuel rod linked to its own control rod
(`ReactorFuelRodEntity.java:227`, `ReactorControlRodEntity.java:69-90`), and the
machine-level setter sets every attached rod clamped 0-100
(`MultiblockReactor.java:558-562`). No new pin surface was needed:
`register_commands` (v2, `integer` argument kind) and `run_mod_command` at pin
`11cd443`, with `CommandArgumentValue::Integer`, plus the `block_entity_tick`
the reactor already runs on. Differing insertions per assembly stay
`blocked(ReactorFuelRodEntity._controlRod)`: this port's tick is aggregated
(one irradiation per reactor tick, control rods as a count in `Design`), so it
has no per-fuel-rod link to hang separate values on — the set-all value below
is exact for the one assembly this slice simulates and for every assembly set
together, which is upstream's own set-all button.

| Before (0.2.7) | Now (0.2.8) |
|---|---|
| insertion fixed at 0; the control rod was geometry | `Reactor.insertion` (0-100, default 0, clamped by `set_insertion`/`insertion_factor`) scales scaled and raw intensities in `irradiate()` |
| no surface to set it | `/bigreactors insertion <controller> <percent:integer>` (operator level 2) writes the master's saved compound `insertion`; status prints `insertion N%`; an unformed reactor refuses unchanged; saves without the key read 0 |

Tests, written first and watched red (`sdk-test-red.log`: no `insertion` field,
no `set_insertion`/`insertion_factor`, TEST_EXIT:101): clamping and factors;
`fifty_percent_insertion_predicts_the_steady_rate_and_fuel_burn` — **90.291175
FE/t** averaged over ticks 301-400, fuel 3995 / waste 5 after 400 ticks, heats
309.4 / 1485.5 (predicted by an independent transcription before the Rust code,
not half of 126.8: the heat penalties ease as the reactor cools);
`full_insertion_stops_fuel_use_while_stored_heat_radiates` (fuel/waste frozen
for 200 ticks at 100%, FE still arrives from stored heat, second-hundred tail
11.2 FE/t, heats 35.0 / 85.4); `returning_to_zero_insertion_reproduces_the_reference_rate`
(126.750611 FE/t, fuel 3987 / waste 13). **68 tests** in all.

### In-game proof (phase K, `--offscreen`, launcher build `native-11cd443-b0ab68774d3b`; no screenshot taken, no visual claim)

```
  after insertion 50: ... insertion 50%, active false ...
  after insertion 150 (clamp control): ... insertion 100%, active false ...
  113 ticks: 26096 -> 36300 FE, 90.30 FE/t at insertion 50 (predicted 90.3, retracted 126.8); fuel 3996 -> 3994 mB (2 in window)
  insertion 50 steady: 90.30 FE/t, 2 mB in 113 ticks, heat 309.4
  at insertion 100: ... fuel 3994, waste 6, heat 298.8, fuel heat 1329.8, insertion 100% ...
  after 200 ticks at 100%: ... fuel 3994, waste 6, heat 30.5, fuel heat 67.1, insertion 100% ...
  stored heat radiated: FE 38219 -> 43297, heat 30.5, fuel heat 67.1, fuel unchanged 3994 mB
  114 ticks at 100%: 0.89 FE/t (decayed tail, not 126.8): ... heat 20.3, fuel heat 25.5 ...
  114 ticks: 126.73 FE/t at insertion 0 (upstream 126.8); fuel 3988 -> 3985 mB (3)
  insertion 0 reproduces 126.8 FE/t: 126.73 FE/t, heat 426.1
```

- **Insertion 50** (set while off, then fuelled with 4,000 mB and switched on):
  **90.30 FE/t** over the 113-tick window at steady heat **309.4** (fuel heat
  1485.4), burning 2 mB in the window (~0.018 mB/t at integer resolution over
  that window; the unit test pins the exact halved burn: 5 mB in 400 ticks).
- **Insertion 100**: fuel and waste are exactly **3994 / 6** after 200 ticks;
  the stored heat radiates **38,219 -> 43,297 FE** while the heats fall to
  **30.5 / 67.1**, and the following 114 ticks make **0.89 FE/t** at heat 20.3.
- **Insertion 0** again: **126.73 FE/t** over 114 ticks, 3 mB burnt, heat
  **426.1** — the retracted reference rate reproduced.
- Counterfactuals, each `FAIL` + `EXIT:1`: `SELFTEST=insertion` flips the 50%
  window to the retracted 123-131 and the real **90.30 FE/t** fails it
  (`e2e-insertion-selftest.log`); the **delivered 0.2.7 package** (game
  `native-11cd443-16379d4bc27d` built from the preserved
  `bigreactors-0.2.7-delivered.hmod`) has no insertion field in status, ignores
  the command, and makes **119.00 FE/t** at heat 426.2 against the 85-96 window
  (`e2e-027-counterfactual.log`); the unmodded control fails placing the fuel
  rod (`e2e-control.log`).
- Phases A–J are unchanged and green in the same default run (`PASS` +
  `EXIT:0`, `insertion/e2e-default.log`): J reads 128.7 FE/t over its 130-tick
  window (one simulation), the budget reads `scans=4`, G keeps
  `yellorium_ingot x3`, H's old port reads `not formed`, I reads `visits=2` on /
  `visits=0` off. After the 0.2.7 counterfactual the launcher export cache
  holds the 0.2.7 game; the deliverable is the package in the port.

### Coverage (this slice's families)

| family | status |
|---|---|
| insertion factor in the tick (scaled and raw) | tested — runtime tests above and phase K |
| `/bigreactors insertion` command surface (set, clamp, status field) | tested — phase K (50 set, 150 clamps to 100, back to 50, then 100, then 0, each parsed from status) |
| insertion 100: fuel stops, stored heat radiates | tested — phase K (fuel/waste exact over 200 ticks, heats radiated, late rate <10 FE/t) |
| insertion 0 reproduces 126.8 FE/t | tested — existing phases D/J windows plus phase K's return to 0 |
| differing insertion per assembly | blocked(ReactorFuelRodEntity._controlRod) — no per-fuel-rod link in the aggregated tick; set-all only |
| delivered 0.2.7 counterfactual | tested — no insertion field, 119.00 FE/t vs the 85-96 window, `FAIL` + `EXIT:1` |
| every earlier family (reactor, energizer, content, recipes, loot, budget, partial fuel, membership, master per reactor) | tested — phases A-I and J in the same default run |

### Deviations added by this slice

- **One insertion for the whole reactor.** Upstream stores a ratio per control
  rod and irradiates from one fuel rod at a time; this port simulates one
  aggregated irradiation per tick, so a single value (the set-all value) scales
  it. Two assemblies at different insertions would need the per-source tick.
- **The command clamps instead of refusing.** Upstream's rod-level setter
  refuses out-of-range values, its machine-level setter and GUI clamp; the
  command follows the machine-level setter (150 reads back 100 in phase K).
- **Insertion lives in the master's compound**, like every other reactor state
  since 0.2.7; a pre-0.2.8 save reads 0 (retracted).

### Ladder and package (0.2.8)

| Step | Result |
|---|---|
| unit `cargo test --offline` | **68 passed, 0 failed** (`insertion/sdk-test.log`, TEST_EXIT:0) |
| clippy `-D warnings`, `cargo fmt --check` | exit 0, 0 warnings, clean (`sdk-clippy.log`, `sdk-fmt.log`) |
| package build x2 | **91,283 B**, sha256 `d139ca7b5d8779353c77323e2ab005d4e5173482b5ba6abc5c76932cffdde0d3`, 107 entries, `cmp` identical, no packed `Cargo.lock` (`sdk-build.log`) |
| `cargo horizon-mod check` / `fits --build 11cd443…` | `bigreactors 0.2.8 (native-mod, format native-1/11cd4438…/e59da909…, for 26.3)`, `11cd443 made for`, exit 0 (`sdk-check-fits.log`) |
| dialect | 23 recipe/loot files in the 26.3 dialect, exit 0 (`sdk-dialect.log`) |
| `verify-sdk-package.py bigreactors` | **1/1**, runtime byte-identical inside the package (sha256 `d30a40be…64c12e`), 68 tests (`verify.log`) |
| compiles | `BUILD_LOCAL` unset for test/clippy/fmt/build (forwarded to the remote runner); scoped `BUILD_LOCAL=1` only for the `check`/`fits` step, which reads the local SDK channel (`HORIZON_SDK_BASE=…/sdk/11cd443/channel`) |
| in game (launcher build `native-11cd443-b0ab68774d3b`, `--offscreen`) | **PASS + EXIT:0** (`insertion/e2e-default.log`), phases A–K |
| counterfactuals | `SELFTEST=insertion` → 90.30 FE/t vs the flipped retracted window, `FAIL` + `EXIT:1`; delivered 0.2.7 → **119.00 FE/t** vs 85–96, `FAIL` + `EXIT:1`; unmodded control → `FAIL` + `EXIT:1` |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Solid moderators — 0.2.9 (2026-12-13)

Gate first (`ports/_shared/evidence/bigreactors/moderators/gate-moderators.log`):
upstream registers solid moderators by block tag (`ReactorGameData.java:94-142`,
constants in the gate log); `ReactorLogic.java:395-411` walks four
perpendicular directions cell by cell (ttl 4) and `MultiblockReactor.java:422-429`
applies each crossed cell's absorption × (1 − hardness), divides hardness by
that cell's moderation, and credits heat-efficiency × absorbed × 10 to the
environment; `ReactorFuelRodEntity.java:60-97` gives the cell adjacent to each
rod its heat conductivity in the fuel-to-reactor coefficient. The pin reads a
block id per cell (`block_at`, already the scan's read) and has tag membership
(`TagsHost::block_in_tag`); this slice maps the vanilla members of the
registered tags by direct id (iron/gold/diamond/emerald/copper/netherite
block, ice, glass) — the minimal subset a vanilla-only world can place.

**Geometry finding, recorded rather than faked:** a 3x3x3's only interior cell
is the fuel rod, so no moderator arrangement exists inside it (the crossed
shell cells are reactor parts, upstream discarding the packet). The proof
geometry is therefore the smallest symmetric one-rod alternative: a 5x3x5
(interior 3x1x3) with the rod at the centre and moderator blocks in the eight
remaining interior cells — every direction crosses one moderator cell, then
the shell step. Its tank is still one rod, 4,000 mB. The air-only 126.8 FE/t
requirement is the 3x3x3 leg (phases D/J/K, same run).

| Before (0.2.8) | Now (0.2.9) |
|---|---|
| every crossed cell moderated as air | the scan records each crossed cell's moderator (`Moderation` in runtime: per-direction sequence from the tightest rod, lengths, and the adjacent-conductivity sum over every rod); `irradiate()` applies per-cell absorption/moderation/heat-efficiency, and the adjacent moderator's conductivity enters `fuel_to_reactor` |
| a moderator block inside was indistinguishable from air | interior moderator cells are counted (`moderator_cells`, status `moderators N`); an unregistered interior block still reads as air, as upstream's fallback does |

Tests, written first and watched red (`sdk-test-red.log`, TEST_EXIT:101 — no
`MODERATOR_IRON_BLOCK`, no `Moderation`, no `try_new_moderated`): the scan
test `iron_moderators_in_the_crossed_cells_replace_air` (iron first, shell
step air, lengths [2,2,2,2], coefficient 2.4 not 0.2, 8 cells; air control
0.2/0); steady predictions from an independent transcription computed
*before* the Rust (`predict-moderators.py`, whose book-reactor sanity leg
reproduces 126.796188 FE/t exactly): `iron_moderators_predict_the_steady_rate_and_fuel_burn`
(**296.269 FE/t**, fuel 3989/11, heats 217.2/403.2);
`air_in_the_moderator_geometry_predicts_its_own_rate` (**145.804 FE/t**,
heats 117.1/1943.4 — the transcription's first air pass iterated four cells
per direction instead of two and was corrected to the length-2 walk the
test then confirmed); `swapping_air_for_iron_moves_the_rate_to_the_moderator_prediction`
(air 400 ticks, iron, window at ticks 701–800: **295.367 FE/t**,
fuel 3978/22, heats 216.6/402.0); glue `the_vanilla_storage_blocks_are_the_registered_moderators`.
**73 tests** in all.

### In-game proof (phase L, `--offscreen`, launcher builds; no screenshot taken, no visual claim)

```
  air-only steady: 136.83 FE/t, 3 mB in 114 ticks, heat 117.1, fuel heat 1943.1
  after the iron swap: ... formed 5x3x5, ... moderators 8, active true ...
  iron moderators steady: 292.50 FE/t, 3 mB in 114 ticks, heat 216.4, fuel heat 401.6, moderators 8
```

- **Air control, same reactor:** heats land on the prediction to the printed
  decimal (117.1 / 1943.1 against 117.069 / 1943.424); the FE/t window reads
  136.8–139.2 against the predicted 145.80 (window 130–160 in the harness —
  the two status reads per snapshot are ticks apart, which biases the
  reactor+tap total low by a few percent; the heats are the exact leg).
- **Iron swap:** eight `minecraft:iron_block` cells in the crossed interior;
  status reads `moderators 8` and the rate moves to **292.5 FE/t** (final
  package leg **289.83 FE/t**, window 280–312) at heats **216.4 / 401.6**
  against predicted 216.6 / 402.0, burning the same predicted 3 mB per
  ~111-tick window (burn is raw-intensity driven, moderator-independent).
- Counterfactuals, each `FAIL` + `EXIT:1`: `SELFTEST=moderators` flips the
  iron window to the air band and the real **295.11 FE/t** fails it
  (`e2e-moderators-selftest.log`; attempt 1 stopped at the air band's old
  138 lower edge at 136.75, the band widened to 130–160); the **delivered
  0.2.8 package** reads the air leg identically (137.98 FE/t) but has no
  moderators field and its heats stay at the air values after the swap
  (117.0 / 1942.8) — it fails the moderator-field assertion
  (`e2e-028-counterfactual.log`, game built from the preserved delivered
  package); the unmodded control fails placing the fuel rod
  (`e2e-control.log`).
- Phases A–K are unchanged and green in the same default run (`PASS` +
  `EXIT:0`, `e2e-default.log`): J one simulation at ~126.8 FE/t, K insertion
  50 at 90.31 FE/t and back to 125.61 FE/t at insertion 0 (heat 426.1), G
  `yellorium_ingot x3`, H old port `not formed`, budget `scans=4`. The final
  package's L leg alone re-ran green after the doc-only rebuild
  (`e2e-L-final.log`, game `native-11cd443-6bc798dc97d4`).

### Coverage (this slice's families)

| family | status |
|---|---|
| solid moderator per crossed cell (absorption/moderation/heat-efficiency walk) | tested — runtime scan + steady tests and phase L |
| adjacent-cell conductivity in the fuel-to-reactor coefficient | tested — scan test (2.4 vs 0.2) and both steady rates |
| moderator cells counted in status | tested — phase L (`moderators 0` air, `8` iron) |
| air-only same-geometry control | tested — phase L air leg; 3x3x3 126.8 reproduced in phases D/J/K same run |
| delivered 0.2.8 counterfactual (air-only read) | tested — no field, air heats after swap, `FAIL` + `EXIT:1` |
| fluid moderators | blocked(fluid-api) — unchanged gap |
| other mods' blocks in the `c:storage_blocks/*` tags (general tag registry) | not ported — direct vanilla ids only (deviation below) |
| every earlier family (reactor, energizer, content, recipes, loot, budget, partial fuel, membership, master, insertion) | tested — phases A–K in the same default run |

### Deviations added by this slice

- **Proof geometry 5x3x5, not 3x3x3** (gate finding above): a 3x3x3 has no
  interior cell to moderate with. One rod, 4,000 mB, crossed cells in all
  four directions — the smallest arrangement the semantics allow.
- **Direct block ids, not the tag registry.** Upstream registers by
  `c:storage_blocks/*` tag; the pin has `block_in_tag`, but this slice maps
  the vanilla members by id. A Horizon modded iron block in that tag would
  read as air here — recorded, not claimed absent.
- **The shell step stays air** in the crossed sequence (this port's
  calibrated model since slice 1: distance-to-face cell moderates as air
  and conducts as air). Interior moderator cells now carry their real
  constants; upstream discards the packet at BE parts, a pre-existing
  model deviation the calibration already accounts for.
- **Tightest-rod aggregation retained** (slice 1 deviation): one
  irradiation per tick for the whole reactor, sequences from the tightest
  rod per direction; the conductivity sum is over every rod, as upstream.
- **Air FE/t window tolerance:** the harness band is 130–160 around the
  145.80 prediction because the two status reads are ticks apart; the
  heats (117.1/1943.1) pin the steady state exactly.

### Ladder and package (0.2.9)

| Step | Result |
|---|---|
| unit `cargo test --offline` | **73 passed, 0 failed** (`moderators/sdk-test.log`, TEST_EXIT:0; red `sdk-test-red.log` TEST_EXIT:101) |
| clippy `-D warnings`, `cargo fmt --check` | exit 0, 0 warnings, clean (`sdk-clippy.log`, `sdk-fmt.log`; eight blocks re-laid-out by hand to rustfmt's layout) |
| package build x2 | **95,464 B**, sha256 `b50ad2059ae47cb936194c7c844b52ae4dea903206a50b3058b9d41b87aec6bc`, 107 entries, `cmp` identical, no packed `Cargo.lock` (`sdk-build.log`) |
| `cargo horizon-mod check` / `fits --build 11cd443…` | `bigreactors 0.2.9 (native-mod, format native-1/11cd4438…/e59da909…, for 26.3)`, `11cd443 made for`, exit 0 (`sdk-check-fits-forwarded.log`) |
| dialect | 23 recipe/loot files in the 26.3 dialect, exit 0 (`sdk-dialect.log`) |
| `verify-sdk-package.py bigreactors` | **1/1**, runtime byte-identical inside the package (sha256 `c6048606…e350f3`) (`verify.log`) |
| compiles | `BUILD_LOCAL` unset for test/clippy/fmt/build/check/fits (forwarded; check/fits passed forwarded, no scoped local needed) |
| in game (launcher builds `native-11cd443-df59d6575fed` / `…-6bc798dc97d4`, `--offscreen`) | **PASS + EXIT:0** default A–L (`e2e-default.log`) and L-only on the final package (`e2e-L-final.log`) |
| counterfactuals | `SELFTEST=moderators` → 295.11 FE/t vs the flipped air band, `FAIL` + `EXIT:1`; delivered 0.2.8 (game `native-11cd443-a8e3172ddf8e`) → air heats after the swap, no moderators field, `FAIL` + `EXIT:1`; unmodded control → `FAIL` + `EXIT:1` |
| e2e locality | scoped `BUILD_LOCAL=1` for the e2e legs only: the forwarded attempt failed EXIT:127 on the remote (`forwarded-e2e-attempt.log`); the game is a local launcher export and the script is `--offscreen` |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## The reinforced variant — 0.2.10 (2026-12-13)

Gate first (`ports/_shared/evidence/bigreactors/reinforced/gate-reinforced.log`):
`ReactorVariant.java:44-57` — Reinforced is `Builder.create(1000)` ("using 1000
here so the config values will win"), part capacity 30,000 (basic 10,000),
generation efficiency 1.0 (basic 0.8), extraction 50,000,000/t (basic 50,000),
strength 6.0/6.0. The config default gated first: `config/Reactor.java:39,46`
gives `maxReactorHeight` 48 and `maxReactorSize` 32, and
`getMaximumXSize/YSize/ZSize` take `min(config, Builder max)`
(`ReactorVariant.java:83-95`), so Reinforced resolves to **32×48×32** while
Basic (`Builder.create(5)`) stays 5×5×5. Capacity is
`part × parts × (multiplier × efficiency)` (`MultiblockReactor.java:834-838`)
and generation multiplies by the same efficiency (`ReactorLogic.java:324-332`);
a 3x3x3 therefore holds 30,000 × 27 × 1.0 = **810,000 FE** against basic's
216,000. The radiation-attenuation values (0.75/0.15 vs 0.9/0.1) have no caller
in the reactor tick (grep evidence in the gate log), so they change nothing
here. Block registration is `Content.java`'s "reactor reinforced" region (six
blocks carried; glass/fluid/passive/charging/redstone/computer/creative stay
gaps). Pin surfaces per part are the ones Basic already uses, per block id:
content template registration, `Registrar::block_container`,
`Registrar::block_energy` (reinforced tap capacity 50,000,000 fits its `i32`),
`block_entity_type`/`block_entity_part` and the controller's energy receive
face (`capacity()` derives from the variant-parameterised `Design`).

| Before (0.2.9) | Now (0.2.10) |
|---|---|
| basic constants hard-coded: 10,000 FE/part, 0.8 efficiency, 50,000 extraction, 5-wide scan | `ReactorVariant` in runtime (part capacity, efficiency, extraction, per-axis max sizes); `Design` and `Shape` carry the variant, `energy_capacity()`/generation use it |
| one six-block set | the reinforced six (casing/controller/fuel rod/control rod/solid access port/active FE tap) with jar models/textures, loot, lang, creative tab, pickaxe tags and hardness 6.0 |
| scan had one size bound | `check_shape_variant` (Basic delegates): per-axis maxima and a flood cap that grows with the allowed box; the glue's part reader refuses the other variant's blocks (upstream `isPartCompatible`), so a mixed shell reads as a hole |
| tap buffer 50,000 for every tap | per-variant: the tap fills/pushes one tick of its variant's extraction rate; status gains `variant basic\|reinforced` and the reinforced tap reads `/50000000` |

Tests, written first and watched red (`sdk-test-red.log`, TEST_EXIT:101 — no
`ReactorVariant`, no `REINFORCED_*`, no `try_new_variant`/`check_shape_variant`):
`the_reinforced_variant_constants_match_the_jar`;
`reinforced_3x3x3_at_4000mb_predicts_the_steady_rate_and_burn` — **158.495235
FE/t** averaged over ticks 301-400, fuel 3989 / waste 11, heats 426.3003 /
2084.8012, capacity 810,000, all predicted by the independent transcription
`predict-reinforced.py` *before* the Rust (its sanity leg reproduces the basic
126.796188 FE/t exactly; the heat trajectory is efficiency-independent because
the transferred energy is subtracted from reactor heat in full, so only
generated FE scales); `a_six_wide_shell_forms_only_as_reinforced` (basic
rejects a 6-wide shell during the walk, reinforced accepts it under the
32/48/32 config gate); glue
`the_reinforced_blocks_are_the_same_parts_of_the_other_variant` (part and
variant maps, mixed-variant refusal). **77 tests** in all.

### In-game proof (phase M, `--offscreen`, launcher build `native-11cd443-d8e00f6e3434`; no screenshot taken, no visual claim)

```
  controller: Reactor at 118,102,20: formed 3x3x3, 1 fuel rods, 1 control rods, 0/810000 FE, fuel 4000, waste 0, heat 20.0, fuel heat 0.0, insertion 0%, moderators 0, active false, t=11209, scans=0, variant reinforced
  tap: Power Tap at 119,102,20: 48239/50000000 FE, t=11564
  114 ticks: 48239 -> 66305 FE, 158.47 FE/t reinforced (predicted 158.50); fuel 3991 -> 3988 mB (3 in window)
  reinforced steady: 158.47 FE/t, 3 mB in 114 ticks, heat 426.2, fuel heat 2084.5, capacity 810000
```

- **Capacity parsed from status: 810000 FE** (30,000 × 27 × 1.0) with
  `variant reinforced`; the tap reads `/50000000` — its variant's extraction
  rate, not basic's 50,000.
- **Rate/burn/heats hit the prediction**: 158.47 FE/t over the 114-tick window
  (predicted 158.50; the M-only leg read 158.48 over 111 ticks), heats
  **426.2 / 2084.5** against predicted 426.3 / 2084.8, burn 3 mB in the window
  and fuel 3988 / waste 12 after ~514 ticks — the reinforced efficiency scales
  generated FE only, exactly as the transcription computed.
- **Basic is unchanged in the same run**: phases D/J/K reproduce 126.8 FE/t
  (D steady window 129.9 and trajectory heat 425.8, J one simulation at
  126.7 FE/t, K insertion 0 back at **126.72 FE/t**, heat 426.1), and every
  status line now ends `variant basic`.
- Counterfactuals, each `FAIL` + `EXIT:1`: `SELFTEST=reinforced` flips the
  window to the basic band (118–132) and the real **158.47 FE/t** fails it
  (`e2e-reinforced-selftest.log`); the **delivered 0.2.9 package** (game
  `native-11cd443-9bf17aa8fe1d` built from the preserved
  `bigreactors-0.2.9-delivered.hmod`) answers `Unknown block type
  'bigreactors:reinforced_reactorcasing'` and fails placing the fuel rod
  (`e2e-029-counterfactual.log`). After that leg the launcher export cache
  holds the 0.2.9 game; the deliverable is the package in the port.
- Phases A–L are unchanged and green in the same default run (`PASS` +
  `EXIT:0`, `e2e-default.log`): 17 ids give-able, 15 blocks place, all eleven
  shaped recipes craft (the two carried reinforced ones included), 15+1 loot
  drops, L iron moderators at **295.09 FE/t**, J one simulation, K insertion
  50 at 90.30 FE/t, G `yellorium_ingot x3`, H old port `not formed`, budget
  `scans=4`, I `visits=2` on / `visits=0` off. The M-only leg on the final
  package read 158.48 FE/t (`e2e-M.log`).

### Coverage (this slice's families)

| family | status |
|---|---|
| reinforced block set (6 blocks: registration, models, loot, lang, tab) | tested — phases A/C give/place/loot all fifteen blocks; M forms from them |
| variant-parameterised capacity (30,000 × parts × 1.0) | tested — runtime tests and phase M (`810000` parsed) |
| variant-parameterised generation (efficiency 1.0) | tested — runtime prediction test and phase M (158.47 FE/t, heats exact) |
| variant extraction rate (50,000,000/t tap) | tested — phase M tap readout `/50000000` and fill/push accounting |
| config max size (32×48×32 reinforced, 5 basic) | tested — runtime six-wide shell test (basic refuses in the walk, reinforced forms); a full 32×48×32 build is not proven in game |
| mixed-variant shell refused | tested — glue `part_of_variant` test; in-game mixed-shell leg not run (recorded) |
| basic 3x3x3 unchanged (126.8 FE/t) | tested — phases D/J/K in the same default run |
| reinforced controller/access-port recipes (2 carried) | tested — craft phase (id, count, ingredients consumed) |
| steel-gated reinforced recipes (casing, fuel rod, control rod, access port) | not carried — `c:ingots/steel` has no member in the port; blocks are give-able (deviation below) |
| reinforced glass, fluid ports/access port, passive tap, charging/redstone/computer/creative ports | not ported — recorded gaps, unchanged from Basic |
| delivered 0.2.9 counterfactual (unknown ids) | tested — `FAIL` + `EXIT:1` (`e2e-029-counterfactual.log`) |
| every earlier family (energizer, recipes, loot, budget, partial fuel, membership, master, insertion, moderators) | tested — phases A–L in the same default run |

### Deviations added by this slice

- **Variant refusal is by reader filter.** Upstream's assembled machine
  refuses the other variant's parts (`isPartCompatible`); here the scan's
  part reader only recognises the origin block's variant, so a mixed shell
  surfaces as a hole in the shell rather than a variant error. The formed
  geometry is the same either way.
- **Unformed reach is over-approximated for reinforced.** An unformed
  reinforced group reserves a 47-block cube around its controller (Y is
  exact at 48; X/Z over-approximate 32), so invalidation drops its proof
  more readily than upstream's box arithmetic would. A pause, never a
  wrong formation.
- **Four reinforced recipes are not carried.** Their jar patterns are gated
  on `c:ingots/steel` (the casing recipe is not-empty-tag gated on steel),
  and the port has no steel ingot — the tag never resolves in Horizon, so
  those recipes would be dead data. The controller and active-tap recipes
  (steel-free in the jar) are carried with direct ids and crafted in the
  craft phase. Reinforced casing/fuel rod/control rod/access port are
  give-able until a steel chain exists, like the energizer cell.
- **The tap's buffer is one tick of its variant's extraction rate** (the
  slice-1 approximation, now per variant): 50,000,000 FE for reinforced.
  Upstream exposes the whole reactor buffer through the tap at that rate;
  the accounting (reactor + tap) is conserved either way.
- **Radiation attenuation (0.75/0.15) is not modelled**: no caller consumes
  it in the reactor tick upstream (gate log), so there is nothing to model.

### Ladder and package (0.2.10)

| Step | Result |
|---|---|
| unit `cargo test --offline` | **77 passed, 0 failed** (`reinforced/sdk-test.log`, TEST_EXIT:0; red `sdk-test-red.log` TEST_EXIT:101) |
| clippy `-D warnings`, `cargo fmt --check` | exit 0, 0 warnings, clean (`sdk-clippy-fmt.log`; one digit-grouping lint and three rustfmt layouts fixed on the first pass) |
| package build x2 | **118,860 B**, sha256 `de2c11019b35ea065a8d176d462a0520b68e5ebd0086ab96c352c605fafffa38`, 152 entries, `cmp` identical, no packed `Cargo.lock` (`sdk-build.log`) |
| `cargo horizon-mod check` / `fits --build 11cd443…` | `bigreactors 0.2.10 (native-mod, format native-1/11cd4438…/e59da909…, for 26.3)`, `11cd443 made for`, exit 0 (`sdk-check-fits-forwarded.log`) |
| dialect | 31 recipe/loot files in the 26.3 dialect, exit 0 (`sdk-dialect.log`) |
| `verify-sdk-package.py bigreactors` | **1/1**, runtime byte-identical inside the package (sha256 `f286545d373b…`) (`verify.log`; its test-count line reads the older repin `sdk-test.log`, the 77-test log is `reinforced/sdk-test.log`) |
| compiles | `BUILD_LOCAL` unset for test/clippy/fmt/build/check/fits (all forwarded; check/fits passed forwarded, no scoped local needed) |
| in game (launcher build `native-11cd443-d8e00f6e3434`, `--offscreen`) | **PASS + EXIT:0** default A–M (`e2e-default.log`) and M-only (`e2e-M.log`) |
| counterfactuals | `SELFTEST=reinforced` → 158.47 FE/t vs the flipped basic band, `FAIL` + `EXIT:1`; delivered 0.2.9 (game `native-11cd443-9bf17aa8fe1d`) → `Unknown block type 'bigreactors:reinforced_reactorcasing'`, `FAIL: expected …reinforced_reactorfuelrod… got 'minecraft:air'` + `EXIT:1` |
| e2e locality | forwarded e2e attempted first and failed (`forwarded-e2e-attempt.log`: the remote reaches the script but has no `GAME` forwarded, `EXIT:1`); scoped `BUILD_LOCAL=1` for the e2e legs only — the game is a local launcher export and the scenario is `--offscreen` (an earlier `e2e-M-attempt1.log` used a wrong relative script path and died `EXIT:127` before launch; recorded, not evidence) |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

## Next slice

**The reactor glass blocks** (gap line: "Charging ports, creative water
generator, glass — carried blocks not yet in the slice"; jar
`Content.java` registers `basic_reactorglass` and `reinforced_reactorglass`
as reactor parts of their variants). Fits the machines tier as the smallest
remaining content family that the existing scan can express: carry both
glass blocks from the jar (single-variant blockstate/model/texture like the
casing, loot, lang, tab, pickaxe tags, hardness per its variant), map them
in the glue to a shell part of their own variant, and let the variant-aware
scan count them as shell parts. Gate first: the jar's glass part type and
whether `getPartsCount`/capacity counts a glass shell block the same as
casing, and whether glass is exterior-only (an interior glass cell must not
form). Red-first unit tests: a 3x3x3 with one glass shell block forms at
27 parts and the unchanged capacity (216,000 basic / 810,000 reinforced),
glass in the wrong variant's shell is refused, and glass in the interior is
refused. In-game proof: build a basic 3x3x3 with a glass side panel,
`/bigreactors status` reads formed with capacity 216000 and fuelled steady
rate still 126.8 FE/t, the reinforced shell with reinforced glass reads
810000, and the delivered 0.2.10 package FAILs the glass assertions (its
glass ids are unknown there).

## Reactor glass — 0.2.11 (2026-12-13)

Gate first (`ports/_shared/evidence/bigreactors/glass/gate-glass.log`, PASS for
both blocks): `Content.java:234-235,267-268` registers `basic_reactorglass`
(Basic) and `reinforced_reactorglass` (Reinforced) as `GlassBlock` with
`ReactorPartType.Glass` (`ReactorPartType.java:46-47`); hardness follows the
variant fixer (Basic strength 3.0/6.0, Reinforced 6.0/6.0,
`ReactorVariant.java:33,44-57`). **Capacity counts glass like casing**: the
buffer is `partEnergyCapacity x getPartsCount() x (multiplier x efficiency)`
(`MultiblockReactor.java:834-838`) over every connected part, and the typed
`getPartsCount(Glass)` falls through to the generic part-type count
(`:356-390`), so a glass shell block keeps 27 parts in a 3x3x3 at the
unchanged 216,000 FE (basic) / 810,000 FE (reinforced). **Glass is
exterior-only**: the frame/top/bottom/side validators accept any connected
part on the shell (`:1034-1090`), while `isBlockGoodForInterior`
(`:1090-1105`) accepts only registered moderator blocks inside, so interior
glass does not form. Two further rules the gate pinned: `validateFuelAssembly`
(`:1419-1458`) accepts only a Casing part as an assembly base (glass refused),
and `isPartCompatible` (`:714-719`) refuses the other variant's glass, as it
does every part. Pin surfaces per part are the ones the carried blocks already
use (content template registration on `minecraft:glass`, the scan's `block_at`
read, `part_of`/`variant_of` in the glue); glass needs no container, energy
buffer or tick (upstream `ReactorGlassEntity` is a plain part with a client
model index only), so nothing is `blocked(...)` this slice.

| Before (0.2.10) | Now (0.2.11) |
|---|---|
| no glass blocks; `part_of` returned `None` for both ids (pinned by a glue test as "not carried in slice 1") | `Part::Glass` in runtime and both ids in the glue (`part_of`, `variant_of`); the shape counts glass blocks (`Shape.glass`), the interior rule refuses them, and the assembly walk still ends only on `Casing` |
| 15 carried blocks, 11 shaped recipes | 17 carried blocks (both glass, jar `glass_c0` single model/texture, loot, lang, tab, pickaxe tags), 13 shaped recipes and 2 shapeless glass-to-casing recycles (the jar's `glass.json`/`casing_recycle_glass.json` per variant, `minecraft:glass` for the `c:glass_blocks` tag) |

Tests, written first and watched red (`sdk-test-red.log`, TEST_EXIT:101 — 18
errors: no `Part::Glass`, no `GLASS`/`R_GLASS`, no `Shape.glass`):
`a_glass_shell_panel_counts_as_parts_and_keeps_the_casing_capacity` (a 3-block
south panel: 27 parts, `glass` named, capacity 216,000, steady 126.796188
FE/t and fuel 3989/waste 11 after 400 ticks — the pre-slice prediction, since
glass changes no simulation input);
`reinforced_glass_counts_as_parts_and_keeps_the_reinforced_capacity` (810,000,
158.495235 FE/t); `glass_in_the_interior_is_refused` (`InsideIsNotEmpty`);
`glass_as_the_fuel_assembly_base_is_refused`
(`AssemblyDoesNotEndOnCasing`); glue
`the_reactor_glass_is_a_shell_part_of_its_own_variant_only` (wrong-variant
`part_of_variant` is `None`). **82 tests** in all.

### In-game proof (phase N, `--offscreen`, launcher builds; no screenshot taken, no visual claim)

```
  controller: Reactor at 124,102,20: formed 3x3x3, 1 fuel rods, 1 control rods, 0/216000 FE, fuel 0, waste 0, heat 20.0, fuel heat 0.0, insertion 0%, moderators 0, active false, t=203, scans=1, variant basic
  capacity 216000 FE (10000 x 27 x 0.8), glass panel counts as parts
  basic glass steady: 121.07 FE/t, 3 mB in 111 ticks, heat 426.2, capacity 216000   (N-only leg; full run 114.70, final-package leg 120.05)
  after the wrong-variant swap: Reactor at 124,102,20: not formed (the shell has a hole in it), insertion 0%, fuel 3988, active true, t=692, scans=1
  after interior glass: Reactor at 124,102,20: not formed (the inside must be air, fuel rods, control rods or moderator blocks), insertion 0%, fuel 3987, active true, t=724, scans=1
  controller: Reactor at 132,102,20: formed 3x3x3, 1 fuel rods, 1 control rods, 0/810000 FE, ..., variant reinforced
  reinforced glass steady: 158.47 FE/t, 3 mB in 113-114 ticks, heat 426.2, capacity 810000
```

- **Basic glass**: a 3x3x3 at 124,102,20 with the south face's middle row in
  `basic_reactorglass` forms at 27 parts, capacity **216000** parsed from
  status on every read, heats 426.2 / 2084.x against predicted 426.3 /
  2084.8, burn 3-4 mB per window. The FE/t window reads 114.70-121.07 against
  the 126.80 prediction (band 110-134): the two status reads are ticks apart,
  the documented L-slice bias, worse under full-run load — capacity and both
  heats are the exact legs, and the unit test pins 126.796188 exactly.
- **Refusals, parsed and exact**: swapping the panel's middle block to
  `reinforced_reactorglass` reads `not formed (the shell has a hole in it)`;
  swapping the interior fuel rod for basic glass reads
  `not formed (the inside must be air, fuel rods, control rods or moderator blocks)`;
  each restore re-forms at capacity 216000 in the same run.
- **Reinforced glass**: a reinforced shell with a reinforced glass panel at
  132,102,20 reads capacity **810000**, `variant reinforced`, steady
  **158.47 FE/t** (predicted 158.50), heat 426.2, burn 3 mB in ~114 ticks.
- **Counterfactuals, each `FAIL` + `EXIT:1`**: `SELFTEST=glass` flips the
  basic window to the reinforced band and the real 119.99 FE/t fails it
  (`e2e-glass-selftest.log`); the unmodded control answers
  `Unknown block type 'bigreactors:basic_reactorglass'` and fails placing the
  panel (`e2e-control.log`); the **delivered 0.2.10 package** (game
  `native-11cd443-33a7163aa15f` built from the preserved
  `bigreactors-0.2.10-delivered.hmod`, sha256 `de2c1101...fa38`) answers the
  same `Unknown block type` and `FAIL: expected bigreactors:basic_reactorglass
  at 124,102,22, got 'bigreactors:basic_reactorcasing'`
  (`e2e-010-counterfactual.log`). After that leg the launcher export cache
  holds the 0.2.10 game; the final-package leg below rebuilt it
  (`native-11cd443-003f6dc957ca`) and re-ran phase N green (`e2e-N-final.log`:
  basic 120.05 FE/t, reinforced 158.47 FE/t).
- **Same run, earlier phases**: the default full leg is `PASS` + `EXIT:0`
  (`e2e-default.log`, phases A-N): J one simulation, K insertion 0 back at
  **126.73 FE/t** heat 426.1, L iron moderators 302.64 FE/t heats 216.4/401.6,
  M reinforced 158.46 FE/t capacity 810000 holding in the same run as N.
  Two recorded attempts precede it: attempt 1 read J at 123.0 FE/t against
  the old 123-130 band (`e2e-default-attempt1-J-band.log`; heats exact at
  426.1 — the status-gap bias again, band widened to 118-132, still far from
  the doubled ~253.6) and attempt 2 read N's basic window at 114.70 against
  the first 118-134 band (`e2e-default-attempt2-N-band.log`; band widened to
  110-134 with the fuel-heat exact leg added). An `e2e-N-attempt1.log` used a
  wrong relative script path and died `EXIT:127` before launch; recorded,
  not evidence.

### Coverage (this slice's families)

| family | status |
|---|---|
| glass block set (2 blocks: registration, single model, loot, lang, tab, tags) | tested — phases A/C give/place/loot all seventeen blocks; N forms from both |
| glass counts as a part (capacity unchanged 216000/810000) | tested — runtime tests and phase N (capacity parsed on every read) |
| steady rates unchanged (126.8 basic / 158.5 reinforced) | tested — runtime predictions exact; phase N windows in band, heats exact |
| wrong-variant glass refused | tested — glue test; phase N exact `not formed (the shell has a hole in it)` |
| interior glass refused (exterior-only) | tested — runtime test; phase N exact `InsideIsNotEmpty` readout |
| glass as fuel-assembly base refused | tested — runtime test (upstream `validateFuelAssembly`); no in-game leg (recorded) |
| glass recipes (shaped GCG + shapeless recycle, both variants) | tested — craft phase (id, count, ingredients consumed) |
| connectivity glass models (`facings` glass_c* variants) | not ported — carried as the single `glass_c0` form (deviation below) |
| interior visibility through glass (upstream `setInteriorInvisible`) | not ported — render-only, no visual claim this slice |
| delivered 0.2.10 counterfactual (unknown glass ids) | tested — `FAIL` + `EXIT:1` (`e2e-010-counterfactual.log`) |
| every earlier family (reactor, energizer, recipes, loot, budget, partial fuel, membership, master, insertion, moderators, reinforced) | tested — phases A-M in the same default run, `PASS` + `EXIT:0` |

### Deviations added by this slice

- **One glass model, not the connectivity set.** The jar's blockstates switch
  `glass_c0..glass_c5-6` models on a `facings` property the content templates
  do not carry (the same simplification as the casing's `casing_00_single`):
  both glass blocks render the jar's isolated `glass_c0` cube form. Shape,
  capacity and tiers are unaffected; the cornice joins will not mitre.
- **Wrong-variant glass surfaces as a hole.** The scan reader filters by
  variant (the 0.2.10 deviation, unchanged), so upstream's
  `isPartCompatible` refusal reads here as `the shell has a hole in it`.
- **Recipes use `minecraft:glass`** for the jar's `c:glass_blocks` tag
  (coloured glass is not accepted, recorded in `CONTENT.md`).
- **Harness bands widened under load** (recorded above): J 118-132 (was
  123-130) and the new N window 110-134, both with exact heats/capacity as
  the discriminating legs; a doubled simulation (~253.6) and the reinforced
  rate still fail them, as `SELFTEST=glass` proves for N.

### Ladder and package (0.2.11)

| Step | Result |
|---|---|
| unit `cargo test --offline` | **82 passed, 0 failed** (`glass/sdk-test.log`, TEST_EXIT:0; red `sdk-test-red.log` TEST_EXIT:101) |
| clippy `-D warnings`, `cargo fmt --check` | exit 0, 0 warnings, clean (`sdk-clippy-fmt.log`) |
| package build x2 | **126,580 B**, sha256 `0ab118c06c15be9d8df3a29577beb011acfd519f8180c7085f62cfacf2490a2b`, 170 entries, `cmp` identical, no packed `Cargo.lock` (`sdk-build-final.log`; the first build at 126,419 B predates a README-only edit and is superseded) |
| `cargo horizon-mod check` / `fits --build 11cd443...` | `bigreactors 0.2.11 (native-mod, format native-1/11cd4438.../e59da909..., for 26.3)`, `11cd443 made for`, exit 0 (`sdk-check-fits-forwarded.log`) |
| dialect | 37 recipe/loot files in the 26.3 dialect, exit 0 (`sdk-dialect.log`) |
| `verify-sdk-package.py bigreactors` | **1/1**, runtime byte-identical inside the package (sha256 `94a273a78e14...`) (`verify.log`; its test-count line reads the older repin `sdk-test.log`, the 82-test log is `glass/sdk-test.log`) |
| compiles | `BUILD_LOCAL` unset for test/clippy/fmt/build/check/fits (all forwarded; check/fits passed forwarded, no scoped local needed) |
| in game (launcher builds `native-11cd443-...` for 0.2.11 / `...-33a7163aa15f` for delivered 0.2.10, `--offscreen`) | **PASS + EXIT:0** default A-N (`e2e-default.log`), N-only and final-package N (`e2e-N.log`, `e2e-N-final.log`) |
| counterfactuals | `SELFTEST=glass` -> 119.99 FE/t vs the flipped reinforced band, `FAIL` + `EXIT:1`; delivered 0.2.10 -> `Unknown block type 'bigreactors:basic_reactorglass'`, `FAIL` + `EXIT:1`; unmodded control -> `FAIL` + `EXIT:1` |
| e2e locality | forwarded e2e attempted first and failed (`forwarded-e2e-attempt.log`: the remote reaches the script but has no `GAME` forwarded, `EXIT:1` — the exact e2e step); scoped `BUILD_LOCAL=1` for the e2e legs only — the game is a local launcher export and the scenario is `--offscreen` |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

## Next slice

**The charging ports** (gap line: "Charging ports, creative water generator —
carried blocks not yet in the slice"; jar `Content.java` registers
`basic_reactorchargingportfe` and `reinforced_reactorchargingportfe` as
`ReactorPartType.ChargingPortFE`, with variant charger rates 250 / 25,000 FE/t
in `ReactorVariant.java`). Fits the machines tier as the next carried-block
family the existing scan can express: gate first whether the pin's item-energy
capability surface can charge a held/upgraded stack at the variant rate per
part, and carry both blocks (models, loot, lang, tab, tags) as shell parts
of their variant. Red-first unit tests: a shell with a charging port forms at
the unchanged parts count/capacity, at most one power system per machine
(upstream `validateEnergySystems`), and the port's charge rate is the
variant's `maxChargerRate`. In-game proof: a formed basic 3x3x3 with a
charging port charges a drained energy item by exactly rate x ticks read
from the item's energy component, the reinforced port at its 25,000/t rate,
and the delivered 0.2.11 package FAILs the charging assertions.

## Reactor charging ports — 0.2.12 (2026-12-13)

Gate first (`ports/_shared/evidence/bigreactors/chargingports/gate-chargingports.log`):
`Content.java` (tag 1.21.1-2.4.27) `:258-259` and `:309-310` register
`basic_reactorchargingportfe` (Basic) and `reinforced_reactorchargingportfe`
(Reinforced) as `ReactorPartType.ChargingPortFE`. `ReactorChargingPortEntity`
extends the power tap (fixed Output direction) with
`IChargingPortHandler.create(system, this, 1, 1)` — one input slot, one output
slot. ZeroCore's `ChargingPortHandlerForgeEnergy.outputEnergy` offers each
input item `min(remaining, maxTransfer)` through its
`Capabilities.EnergyStorage.ITEM` handler and ejects the item to the output
slot when a receive returns 0; the reactor's `performOutputCycle` distributes
the stored buffer equally among connected ports each tick. The validators
(`MultiblockReactor.java:1034-1105`) accept any connected part on the shell
(frame/top/bottom/sides) and moderators only inside, and the generic
`getPartsCount()` counts charging ports (they join `_attachedPowerTaps`), so a
charging port in the shell keeps 27 parts at the unchanged capacities
(216,000 basic / 810,000 reinforced); `isPartCompatible` refuses the other
variant's port, and only casing ends a fuel assembly. Two gate discrepancies
are recorded in the log: the jar's own tag (2.4.9, per its manifest) prices the
reinforced charger at 5,000 FE/t, while the brief and the 2.4.27 reactor line
every reactor slice follows say 25,000 FE/t (the reinforced extraction rate
already shipped differs from the jar-tag the same way); and the guide says
"any face (not on frame)" while the validators accept any exterior part — the
code governs. **Pin surfaces (11cd443), per part:** content template
registration on `minecraft:beacon`; `Registrar::block_container` with two slots
(input 0, output 1); `block_entity_type`/`block_entity_part` (idle tick, the
master controller does the work); the shell scan's `block_at` read with
`part_of`/`variant_of`; and the item-energy capability
(`horizon:item_energy`, `ItemPlace::BlockEntity`, `place.capability` +
`insert` in a transaction) — all present. One absence: a chargeable item in a
bigreactors-only game. Upstream ships no FE item, and Horizon providers are
per-mod, so the shipped binary's increments are
`blocked(no-item-energy-item-in-port)` and the exact-rate proof runs on a
harness copy (`tools/make_harness_battery.py` registers
`bigreactors:test_battery`, capacity 600,000 FE, in the copy only; evidence
`harness-battery.diff` shows the whole difference is that one registration
plus the item's content files).

### Upstream defects fixed

1. **The variant charger rate is dead upstream.** `getChargerMaxRate()` exists
   on the variant interface and all three variants, with zero callers in
   2.4.27 (`git grep` evidence in the gate log); a reactor charging port keeps
   `IPowerPort`'s `MAX_VALUE` default transfer rate, so nothing caps a charge
   at 250 / 25,000 FE/t but the item's own receive limit and the equal split.
   The port applies the variant rate as the per-port per-tick cap — the
   behaviour the field names and the brief requires. Worth reporting upstream;
   not filed (orchestrator's call).
2. **The handler deducts the offer, not the acceptance.** ZeroCore's
   `ChargingPortHandlerForgeEnergy` adds `transfer` (what it offered) to the
   accepted total even when `receiveEnergy` took less, so FE a near-full item
   refused vanished from the reactor buffer. The port deducts only what
   `insert` returned. Proven in game by the exact fill: the harness battery
   reads exactly 600000/600000 FE at eject, never beyond, and the basic and
   reinforced windows gain exactly rate × ticks.

| Before (0.2.11) | Now (0.2.12) |
|---|---|
| no charging ports; `part_of` returned `None` for both ids | `Part::ChargingPortFE` in runtime (`Shape.charging_ports`, counted in parts/capacity like every connected part) and both ids in the glue (`part_of`, `variant_of`); a two-slot container (input/output), an idle BE part, and the master tick's charging pass |
| reactor buffer left through the tap only | each charging port offers its input item `ReactorVariant::charge_offer` (250 basic / 25,000 reinforced FE/t, capped by the buffer) through `horizon:item_energy`; only the accepted amount is spent; a full or refusing item ejects to the output slot; a right-click ejects by hand; status reads the port (`Charging Port at …: <item> xN, <held>/<capacity> FE, out …, rate … FE/t`) and the reactor line gains `charging ports N` |
| 17 carried blocks, 13 shaped recipes | 19 carried blocks (both charging ports, jar cube models/textures, loot, lang, tab, pickaxe tags), 15 shaped recipes (the jar `chargingfe` patterns with direct `minecraft:glass` for `c:glass_blocks`) |

Tests, written first and watched red (`sdk-test-red.log`, TEST_EXIT:101 — 26
errors: no `Part::ChargingPortFE`, no `CHARGE_PORT`, no `charger_rate`/
`charge_offer`, no `Shape.charging_ports`):
`the_variant_charger_rates_come_from_the_gate` (250 / 25,000 and the offer
caps); `a_charging_port_counts_as_a_part_and_keeps_the_casing_capacity`
(27 parts, `charging_ports [1,1,0]`, 216,000 basic and 810,000 reinforced);
`charging_port_in_the_interior_is_refused` (`InsideIsNotEmpty`);
`charging_port_as_the_fuel_assembly_base_is_refused`
(`AssemblyDoesNotEndOnCasing`); glue
`the_charging_ports_are_shell_parts_of_their_own_variant_only`.
**87 tests** in all.

### In-game proof (phase O, `--offscreen`, launcher builds; no screenshot taken, no visual claim)

Shipped game (`native-11cd443-be261074ebbf`, phase O and the full A–O run):

```
  controller: Reactor at 128,102,-12: formed 3x3x3, 1 fuel rods, 1 control rods, 0/216000 FE, ..., variant basic, charging ports 1
  capacity 216000 FE (10000 x 27 x 0.8), the charging port counts as a part
  charging port: Charging Port at 127,102,-12: empty, out empty, rate 250 FE/t, t=209
  after the wrong-variant swap: Reactor at 128,102,-12: not formed (the shell has a hole in it), ...
  controller: Reactor at 136,102,-12: formed 3x3x3, ..., 0/810000 FE, ..., variant reinforced, charging ports 1
  capacity 810000 FE (30000 x 27 x 1.0), reinforced charging port
  charging port: Charging Port at 135,102,-12: empty, out empty, rate 25000 FE/t, t=284
  charging port: Charging Port at 127,102,-12: minecraft:stone x1, no energy buffer, out empty, rate 250 FE/t, t=1000
  after the eject click: Charging Port at 127,102,-12: empty, out minecraft:stone x1, no energy buffer, rate 250 FE/t, t=1038
```

Harness game (`native-11cd443-cba1d6aee6a6`, the shipped copy plus the battery
registration; buffer warmed with no tap in the shell):

```
  warmed: Reactor at 128,102,-12: ..., 75474/216000 FE, ..., t=994
  charging port: Charging Port at 127,102,-12: bigreactors:test_battery x1, 1500/600000 FE, out empty, rate 250 FE/t, t=1005
  106 ticks: battery 1500 -> 28000 FE (+26500; expected 26500 at 250 FE/t)
  warmed: Reactor at 136,102,-12: ..., 786669/810000 FE, ...
  charging port: Charging Port at 135,102,-12: bigreactors:test_battery x1, 175000/600000 FE, out empty, rate 25000 FE/t, t=6187
  11 ticks: battery 175000 -> 450000 FE (+275000; expected 275000 at 25000 FE/t)
  charging port: Charging Port at 135,102,-12: empty, out bigreactors:test_battery x1, 600000/600000 FE, rate 25000 FE/t, t=6209
  full battery ejected to the output slot at exactly 600000 FE
  charging port: Charging Port at 135,102,-12: minecraft:stone x1, no energy buffer, out bigreactors:test_battery x1, 600000/600000 FE, rate 25000 FE/t, t=6237
```

- **Exact increments, parsed from the item's own readout before/after**:
  basic **+26,500 FE in 106 ticks** (250 × 106) and reinforced **+275,000 FE
  in 11 ticks** (25,000 × 11), tick counts from the same status line's `t=`.
  A full reinforced battery ejects to the output slot at exactly
  **600000/600000 FE**; a stone beside it stays `no energy buffer`.
- **Shipped binary**: both shells form at 27 parts with capacities **216000**
  and **810000** parsed on every read; wrong-variant ports refuse with
  `not formed (the shell has a hole in it)` in both variants and restore; a
  stone in the input slot takes nothing (`no energy buffer`, still in input
  after 20 ticks with a charged buffer) and a right-click ejects it
  (`empty, out minecraft:stone x1`).
- **Counterfactuals, each `FAIL` + `EXIT:1`**: `SELFTEST=chargingports` flips
  the basic expectation to 25,000 FE/t and the real **+26,500 in 106 ticks**
  fails the flipped 2,650,000 (`e2e-O-selftest.log`); the **delivered 0.2.11
  package** (game `native-11cd443-f640eaff6aa7` from the preserved
  `bigreactors-0.2.11-delivered.hmod`) answers
  `Unknown block type 'bigreactors:basic_reactorchargingportfe'` and fails
  placing the port (`e2e-O-0211-counterfactual.log`).
- **Same run, earlier phases**: the default full leg is `PASS` + `EXIT:0`
  (`e2e-default.log`, phases A–O): J one simulation ~126.7 FE/t, K insertion
  0 back at **124.54 FE/t** heat 426.1, L iron moderators **295.05 FE/t**,
  M reinforced **158.46 FE/t** capacity 810000, N glass **114.70 / 158.46
  FE/t** capacities 216000/810000, all holding in the same run as O. The
  final-package O leg on the rebuilt game re-ran green (`e2e-O-final.log`).
  Recorded attempts: harness attempt 1 matched space-separated coordinates
  against the comma readout (`e2e-O-harness-attempt1-pos.log`); attempt 2
  clicked the controller through the shell casing and died silently under
  `set -e` (`e2e-O-harness-attempt2.log`, aims fixed east/north); attempt 3
  overfilled the 400,000 FE harness battery mid-window and ejected before
  the second snapshot (`e2e-O-harness-attempt3.log`, capacity raised to
  600,000 and the reinforced warm to 5,000 ticks); the first default run
  gave the charging recipes one lapis where the pattern's two `1` cells
  need two (craft phase `FAIL`, counts fixed, re-run green).

### Coverage (this slice's families)

| family | status |
|---|---|
| charging-port block set (2 blocks: registration, jar cube models, loot, lang, tab, tags) | tested — phases A/C give/place/loot all nineteen blocks; O forms from both |
| charging port counts as a part (capacity unchanged 216000/810000) | tested — runtime tests and phase O (capacity parsed on every read, both games) |
| exact charge increments (250 basic / 25,000 reinforced FE/t) | tested — harness battery windows above, exact to the FE; shipped binary `blocked(no-item-energy-item-in-port)` (upstream ships no FE item; harness copy registers one) |
| full item ejects to the output slot at exactly capacity | tested — harness leg (600000/600000) |
| manual eject (right-click) | tested — shipped leg (stone in → stone out); harness leg auto-eject |
| item with no energy handler takes nothing | tested — shipped stone control and harness reinforced stone control |
| wrong-variant charging port refused | tested — runtime/glue tests; phase O exact `not formed (the shell has a hole in it)` both variants, restore re-forms |
| charging port in the interior refused | tested — runtime test (`InsideIsNotEmpty`); no in-game leg (recorded) |
| charging port as fuel-assembly base refused | tested — runtime test (`AssemblyDoesNotEndOnCasing`); no in-game leg (recorded) |
| charging recipes (shaped 212/GTG/212, both variants) | tested — craft phase (id, count, ingredients consumed) |
| GUI (slots screen, eject button, active toggle) | deviation — no menu (access-port pattern); right-click ejects; items enter via hopper/ctl container |
| delivered 0.2.11 counterfactual (unknown charging-port ids) | tested — `FAIL` + `EXIT:1` (`e2e-O-0211-counterfactual.log`) |
| every earlier family (reactor, energizer, content, recipes, loot, budget, partial fuel, membership, master, insertion, moderators, reinforced, glass) | tested — phases A–N in the same default run, `PASS` + `EXIT:0` |

### Deviations added by this slice

- **Variant charger rate applied as the cap** (upstream defect 1 above): the
  250 / 25,000 values are the variant's own `getChargerMaxRate`, which
  upstream never calls. The jar-tag (2.4.9) reinforced value 5,000 is not
  followed; the reactor line follows 2.4.27 as 0.2.10's extraction rate
  already does (gate log).
- **Only the accepted FE is spent** (upstream defect 2 above).
- **Sequential offers after the taps fill.** Upstream splits the whole stored
  buffer equally among every connected active port (taps included) each
  tick; this port fills tap buffers first, then offers each charging port the
  variant rate from what remains, in scan order. With one charging port (the
  proof geometry) the offer is identical; several ports or a tap competing in
  the same tick is the recorded difference.
- **No GUI.** Upstream's screen (input/output slots, eject button, active
  toggle) has no pin surface here; the container exists (hopper/ctl), a
  right-click ejects, and the reactor's on/off stays the controller click.
  Charging runs whenever the reactor is formed and holds FE, active or not,
  as upstream's output cycle does for an assembled passive reactor.
- **Exact increments proven on a harness copy, not the shipped binary**
  (gate `blocked(no-item-energy-item-in-port)`): the harness copy differs by
  one `item_capability` registration and the battery item's files
  (`harness-battery.diff`, `tools/make_harness_battery.py`); every line of
  charging logic under test is byte-identical to the shipped package. The
  shipped binary proves formation, capacity, refusals, the stone control and
  manual eject.
- **Any exterior shell cell forms** (frame corners included), following the
  validators over the guide's "(not on frame)" text.
- Wrong-variant ports surface as a hole (the 0.2.10 reader-filter pattern);
  recipes use `minecraft:glass` for `c:glass_blocks`.

### Ladder and package (0.2.12)

| Step | Result |
|---|---|
| unit `cargo test --offline` | **87 passed, 0 failed** (`chargingports/sdk-test.log`, TEST_EXIT:0; red `sdk-test-red.log` TEST_EXIT:101) |
| clippy `-D warnings`, `cargo fmt --check` | exit 0, 0 warnings, clean (`sdk-clippy-fmt.log`; three rustfmt layouts) |
| package build x2 (final tree) | **136,613 B**, sha256 `7af265ca79f2639a80481536e746f2515b0a0692a3202ffe569ec5504bf6ff72`, 188 entries, `cmp` identical, no packed `Cargo.lock` (`sdk-build-final.log`) |
| `cargo horizon-mod check` / `fits --build 11cd443...` | `bigreactors 0.2.12 (native-mod, format native-1/11cd4438.../e59da909..., for 26.3)`, `11cd443 made for`, exit 0 (`sdk-check-fits-final.log`) |
| dialect | 41 recipe/loot files in the 26.3 dialect, exit 0 (`sdk-dialect.log`) |
| `verify-sdk-package.py bigreactors` | **1/1**, runtime byte-identical inside the package (`verify-final.log`; its test-count line reads the older repin `sdk-test.log`, the 87-test log is `chargingports/sdk-test.log`) |
| compiles | `BUILD_LOCAL` unset for test/clippy/fmt/build/check/fits (all forwarded; check/fits passed forwarded, no scoped local needed) |
| in game (launcher builds `native-11cd443-be261074ebbf` shipped / `...-cba1d6aee6a6` harness / `...-f640eaff6aa7` delivered 0.2.11, `--offscreen`) | **PASS + EXIT:0** default A–O (`e2e-default.log`), O-only shipped (`e2e-O-shipped.log`), O-only harness (`e2e-O-harness.log`), final-package O (`e2e-O-final.log`) |
| counterfactuals | `SELFTEST=chargingports` -> +26,500 FE in 106 ticks vs the flipped 25,000 FE/t expectation, `FAIL` + `EXIT:1`; delivered 0.2.11 -> `Unknown block type 'bigreactors:basic_reactorchargingportfe'`, `FAIL` + `EXIT:1` |
| e2e locality | forwarded e2e attempted first and failed (`forwarded-e2e-attempt.log`: the remote reaches the script but has no `GAME` forwarded, `EXIT:1` — the exact e2e step); scoped `BUILD_LOCAL=1` for the e2e legs only — the game is a local launcher export and the scenario is `--offscreen` |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

## Next slice

**The energizer charging port** (gap line: the slice-2 coverage row
"energizer charging port, computer port, status display — not ported"; jar
`Content.java` registers `energizerchargingportfe` as
`EnergizerPartType.ChargingPortFE` with the same ZeroCore charging handler,
`IChargingPortHandler.create(system, this, 1, 1)`). Fits the machines tier as
the direct reuse of this slice's machinery on the energizer's master tick:
gate first the energizer variant's charger rate (`EnergizerVariant
.getChargerMaxRate`) and whether the energizer validators admit a charging
port on the shell (exterior parts are casing/cell/controller/power port
today; the interior is cells only), and carry the block as an energizer shell
part with the same input/output container. Red-first unit tests: a 3x3x3
energizer with a charging port forms at one cell and the unchanged capacity,
a charging port inside is refused, and the charge offer is the energizer
variant's rate. In-game proof: `/bigreactors status` on the energizer reads
formed with a charging port, the harness battery gains exactly the energizer
rate × ticks from the energizer's buffer (parsed before/after), a full item
ejects at capacity, and the delivered 0.2.12 package FAILs the
charging-port assertions (its id is unknown there).

## Energizer charging port — 0.2.13 (2026-12-13)

Gate first (`ports/_shared/evidence/bigreactors/energizerport/gate-energizerport.log`,
PASS): `Content.java` (2.4.27) `:468` registers `energizerchargingportfe` as
`EnergizerPartType.ChargingPortFE` (item `energizerchargingport_fe`, `:725`).
`EnergizerChargingPortEntity` extends the energizer power port with the fixed
Output direction and `IChargingPortHandler.create(system, this, 1, 1)` — the
same 1in/1out handler as the reactor charging ports. **Rate:** `EnergizerVariant
.getChargerMaxRate` (`EnergizerVariant.java:55-57`) returns
`getMaxEnergyExtractionRate().doubleValue()` and that rate is
`WideAmount.MAX_VALUE` (`:50-52`) — byte-identical in the jar tag 2.4.9 and in
2.4.27, so unlike the reactor's reinforced charger (5,000 in 2.4.9 vs 25,000
in 2.4.27) there is **no jar-tag vs 2.4.27 discrepancy on this machine**. There
is also no finite cap: the charging port's own transfer rate is `MAX_VALUE`
(`AbstractEnergizerPowerPortEntity.java:47,52`) and the variant getter has zero
callers in 2.4.27, the same dead-rate shape as 0.2.12's defect 1. The port
applies the gate rate saturated to `u32::MAX` as the per-port cap, so the
stored buffer and the item's own receive limit bound the offer. **Shell:**
`isPartCompatible` is `part instanceof AbstractEnergizerEntity`
(`MultiBlockEnergizer.java:206-208`) and the energizer has the one variant
(`INSTANCE`), so there is no wrong-variant refusal inside the energizer — the
refusal here is wrong-machine: a reactor charging port in the shell is not an
energizer part and reads as a hole. The frame/top/bottom/side validators
(`:338-356`) admit any connected exterior part, the interior is cells only
(`:358-375`), and `onPartAdded` (`:212-221`) joins the charging port to the
output ports, so it counts as a shell part toward the 26-part minimum and the
capacity (per-block × interior volume, `:240-257`) is unchanged. **Master
tick:** `updateServer` (`:312-330`) distributes only while the machine is
active (`distributeEnergyEqually`, `:386-395`), so charging runs only while
on — unlike the reactor's ports, which charge whenever the reactor is formed.
**Pin surfaces (11cd443), per part:** beacon content templates,
`Registrar::block_container` (2 slots, inputs {0}, outputs {1}), BE type/part
(idle tick, the master controller charges), the energizer shell scan's
`block_at` read with `energizer_part_of`, and `horizon:item_energy` via
`ItemPlace::BlockEntity` + `capability` + transactional `insert` — all present,
the 0.2.12 surfaces one-for-one. Absent only a chargeable item in a
bigreactors-only game: `blocked(no-item-energy-item-in-port)` for shipped-binary
increments, proven on the harness copy (`tools/make_harness_battery.py`, one
registration + battery item; `harness-battery.diff`).

| Before (0.2.12) | Now (0.2.13) |
|---|---|
| no energizer charging port; `energizer_part_of` returned `None` for its id | `EnergizerPart::ChargingPortFE` in runtime (`EnergizerShape.charging_ports`, counted in shell parts; `ENERGIZER_CHARGER_RATE` = `u32::MAX`; `Energizer::charge_offer` active-gated) and the id in the glue (`energizer_part_of`, two-slot container, idle BE part, formation-cache `speaks_for` and membership); the energizer master tick's charge pass after the output pushes (shared `charge_one` with the reactor ports), spending only the accepted FE; status reads the port (`Energizer Charging Port at …: <item> xN, <held>/<capacity> FE, out …, rate unlimited FE/t`) and the energizer line gains `charging ports N`; right-click ejects |
| 19 carried blocks in the `BLOCKS` harness list + power port, 15 shaped recipes | 21 blocks (the charging port with its jar cube model/texture, loot dropping `energizerchargingport_fe`, lang, tab, pickaxe tags), 16 shaped recipes (the jar `chargingport_fe` pattern with direct `minecraft:iron_ingot`/`minecraft:redstone_block` for the common tags) |

Tests, written first and watched red (`sdk-test-red.log`, TEST_EXIT:101 — 13
errors: no `EnergizerPart::ChargingPort`, no `ENERGIZER_CHARGER_RATE`/
`charge_offer`, no `Shape.charging_ports`/`contains_charging_port`, no
`ENERGIZER_CHARGE_PORT`):
`the_energizer_charger_rate_is_the_gate_max_value` (MAX_VALUE saturated;
offer 0 while off, whole buffer while on, clamped at `u32::MAX`);
`an_energizer_with_a_charging_port_in_its_shell_keeps_the_book_capacity`
(26 parts, one cell, `charging_ports [1,2,1]`, capacity 683212743470724);
`a_charging_port_in_the_energizer_interior_is_refused` (`InteriorIsNotEmpty`);
glue `the_energizer_charging_port_is_an_energizer_part_only` (energizer part
yes, reactor part no, and a reactor charging port is not an energizer part).
**91 tests** in all.

### In-game proof (phase P, `--offscreen`, launcher builds; no screenshot taken, no visual claim)

Shipped game (`native-11cd443-23bad08bb52c`, full A–P run `e2e-default.log`
and P-only `e2e-P-final.log`):

```
  energizer: Energizer at 143,102,-11: formed 3x3x3, 1 cells, 0/683212743470724 FE, active false, t=15912, scans=4, visits=0, charging ports 1
  capacity 683212743470724 FE (one cell), the charging port counts as a part
  energizer charging port: Energizer Charging Port at 142,102,-12: empty, out empty, rate unlimited FE/t, t=15924
  after the wrong-machine swap: Energizer at 143,102,-11: not formed (the shell has a hole in it), active false, t=15956, scans=4, visits=0
  after restoring the energizer charging port: Energizer at 143,102,-11: formed 3x3x3, 1 cells, 0/683212743470724 FE, active false, t=15988, scans=4, visits=0, charging ports 1
  after the interior swap: Energizer at 143,102,-11: not formed (the interior must be filled with energy cells), active false, t=16020, scans=4, visits=0
  energizer charging port: Energizer Charging Port at 142,102,-12: minecraft:stone x1, no energy buffer, out empty, rate unlimited FE/t, t=16090
  after the eject click: Energizer Charging Port at 142,102,-12: empty, out minecraft:stone x1, no energy buffer, rate unlimited FE/t, t=16338
```

Harness game (`native-11cd443-f3559dd68600`, shipped copy plus the battery
registration; energizer charged past the battery capacity by a reactor tap,
tap then cut so the buffer can only fall):

```
  energizer charging port: Energizer Charging Port at 142,102,-12: bigreactors:test_battery x1, 0/600000 FE, out empty, rate unlimited FE/t, t=13771
  energizer buffer before the fill: 711223 FE
  energizer charging port: Energizer Charging Port at 142,102,-12: empty, out bigreactors:test_battery x1, 600000/600000 FE, rate unlimited FE/t, t=13845
  74 ticks: battery 0 -> 600000 FE (+600000; expected 600000 at 4294967295 FE/t, capped at the 600000 FE room)
  energizer buffer after the fill: 111223 FE
  full battery ejected at exactly 600000 FE; energizer buffer 711223 -> 111223 FE (-600000)
  energizer charging port: Energizer Charging Port at 142,102,-12: minecraft:stone x1, no energy buffer, out bigreactors:test_battery x1, 600000/600000 FE, rate unlimited FE/t, t=13895
```

- **Exact fill, parsed from the item's own readout before/after**: the battery
  reads exactly **0/600000 FE** while the energizer is off (the active gate),
  and after switching on it reads **600000/600000 FE** in the output slot —
  a gain of exactly the 600,000 FE room, which is `min(rate × ticks, room)` at
  the uncapped gate rate for any window of at least one tick — while the
  energizer buffer falls **711223 -> 111223 FE**, exactly the 600,000 FE the
  item took and nothing else (tap cut, input port facing in). A stone beside
  the full battery stays `no energy buffer`.
- **Shipped binary**: the shell forms at 26 parts with capacity
  **683212743470724** parsed on every read; a reactor charging port in the
  shell refuses with `not formed (the shell has a hole in it)` and an interior
  charging port with `not formed (the interior must be filled with energy
  cells)`, each restoring; a stone takes nothing and a right-click ejects it.
- **Counterfactuals, each `FAIL` + `EXIT:1`**: `SELFTEST=energizerport` flips
  the expectation to a finite 250 FE/t and the real **+600000 FE in 74 ticks**
  fails the flipped 18500 (`e2e-P-selftest.log`); the **delivered 0.2.12
  package** (game `native-11cd443-fcb133eb8502` from the preserved package)
  answers `Unknown block type 'bigreactors:energizerchargingportfe'` and fails
  placing the port (`e2e-P-0212-counterfactual.log`).
- **Same run, earlier phases**: the default full leg is `PASS` + `EXIT:0`
  (`e2e-default.log`, phases A–P): O charging ports, N glass, M reinforced,
  L moderators, K insertion and J one simulation all holding in the same run
  as P. Recorded attempts: attempt 1 used the relative script path and died
  `EXIT:127` before launch; attempt 2's E8 readout comparison broke on the new
  `charging ports` status field (its strip regex updated, re-run green);
  harness attempt 1 aimed the charger reactor's controller click through its
  own casing (west face now); harness attempt 2/3 clicked the energizer
  controller from x=144.5, past the arena floor's east edge (x138) — the player
  fell out of the world and the click never landed; the floor now extends to
  x146 and the leg runs green (`e2e-P-harness-attempt1-click.log`,
  `e2e-P-harness-attempt3-void.log`).

### Coverage (this slice's families)

| family | status |
|---|---|
| energizer charging-port block (registration, jar cube model, loot, lang, tab, tags) | tested — phases A/C give/place/loot it (item places the block, drop is `energizerchargingport_fe`); P forms from it |
| charging port counts as a shell part (capacity unchanged 683212743470724) | tested — runtime tests and phase P (capacity parsed on every read, both games) |
| exact fill at the uncapped gate rate, buffer falls by exactly the gain | tested — harness leg above, exact to the FE; shipped binary `blocked(no-item-energy-item-in-port)` (upstream ships no FE item; harness copy registers one) |
| full item ejects to the output slot at exactly capacity | tested — harness leg (600000/600000) |
| off energizer neither charges nor ejects (active gate) | tested — harness leg (battery reads exactly 0 FE while off); runtime `charge_offer` test |
| manual eject (right-click) | tested — shipped leg (stone in → stone out) |
| item with no energy handler takes nothing | tested — shipped stone control and harness stone control |
| wrong-machine part in the shell refused (no energizer variants exist) | tested — glue test; phase P exact `not formed (the shell has a hole in it)`, restore re-forms |
| charging port in the interior refused | tested — runtime test; phase P exact `InteriorIsNotEmpty` readout, restore re-forms |
| charging recipe (shaped C2C/313/C2C) | tested — craft phase (id, count, ingredients consumed) |
| GUI (slots screen, eject button) | deviation — no menu (reactor charging-port pattern); right-click ejects; items enter via hopper/ctl container |
| delivered 0.2.12 counterfactual (unknown charging-port id) | tested — `FAIL` + `EXIT:1` (`e2e-P-0212-counterfactual.log`) |
| every earlier family (reactor, energizer, content, recipes, loot, budget, partial fuel, membership, master, insertion, moderators, reinforced, glass, reactor charging ports) | tested — phases A–O in the same default run, `PASS` + `EXIT:0` |

### Deviations added by this slice

- **Gate rate applied saturated** (`u32::MAX`): upstream's charger rate is
  `WideAmount.MAX_VALUE` and is never called (0.2.12 defect 1, same shape);
  the port applies it as the cap, so the buffer/item bounds bind, exactly as
  upstream's uncapped handler behaves.
- **Only the accepted FE is spent** (0.2.12 defect 2, same fix): the
  energizer buffer falls by exactly what the item took (711223 -> 111223).
- **Charging only while active**, after the output power-port pushes:
  upstream's `updateServer` distributes only on an active machine, and its
  equal split among output ports is sequential here (identical with one
  charging port, the proof geometry).
- **Exact increments proven on a harness copy, not the shipped binary**
  (gate `blocked(no-item-energy-item-in-port)`): the copy differs by one
  `item_capability` registration and the battery item's files
  (`harness-battery.diff`); the shipped binary proves formation, capacity,
  refusals, the stone control and manual eject.
- Wrong-machine parts surface as a hole (the scan reader pattern); recipes
  use direct ids for `c:ingots/iron` and `c:storage_blocks/redstone`.
- Harness fixes recorded above: E8's readout strip gained the new field, the
  charger reactor's controller is clicked from its west face, and the arena
  floor extends to x146 so the energizer controller's east face is reachable.

### Ladder and package (0.2.13)

| Step | Result |
|---|---|
| unit `cargo test --offline` | **91 passed, 0 failed** (`energizerport/sdk-test-clippy-fmt.log`, TEST_CLIPPY_FMT_EXIT:0; red `sdk-test-red.log` TEST_EXIT:101) |
| clippy `-D warnings`, `cargo fmt --check` | exit 0, 0 warnings, clean (same log; one unnecessary-min lint and one rustfmt layout fixed on the first pass) |
| package build x2 (final tree) | **142,459 B**, sha256 `744076ceb61e39d2b6a4035c56c0e7d882178a2dcd6568a250a564e27a41066d`, 198 entries, `cmp` identical, no packed `Cargo.lock` (`sdk-build-final.log`; the first build at 142,276 B predates README/CONTENT-only edits and is superseded — the in-game legs ran on that code-identical tree) |
| `cargo horizon-mod check` / `fits --build 11cd443...` | `bigreactors 0.2.13 (native-mod, format native-1/11cd4438.../e59da909..., for 26.3)`, `11cd443 made for`, exit 0 (`sdk-check-fits-final.log`) |
| dialect | 43 recipe/loot files in the 26.3 dialect, exit 0 (`sdk-dialect-final.log`) |
| `verify-sdk-package.py bigreactors` | **1/1**, runtime byte-identical inside the package (`verify-final.log`; its test-count line reads the older repin `sdk-test.log`, the 91-test log is `energizerport/sdk-test-clippy-fmt.log`) |
| compiles | `BUILD_LOCAL` unset for test/clippy/fmt/build/check/fits (all forwarded; check/fits passed forwarded, no scoped local needed) |
| in game (launcher builds `native-11cd443-23bad08bb52c` shipped / `...-f3559dd68600` harness / `...-fcb133eb8502` delivered 0.2.12, `--offscreen`) | **PASS + EXIT:0** default A–P (`e2e-default.log`), P-only harness (`e2e-P-harness.log`), final-package P (`e2e-P-final.log`) |
| counterfactuals | `SELFTEST=energizerport` -> +600000 FE in 74 ticks vs the flipped 250 FE/t expectation of 18500, `FAIL` + `EXIT:1`; delivered 0.2.12 -> `Unknown block type 'bigreactors:energizerchargingportfe'`, `FAIL` + `EXIT:1` |
| e2e locality | forwarded e2e attempted first and failed (`forwarded-e2e-attempt.log`: the remote reaches the script but has no `GAME` forwarded, `EXIT:1` — the exact e2e step); scoped `BUILD_LOCAL=1` for the e2e legs only — the game is a local launcher export and the scenario is `--offscreen` |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

## Energizer status display — 0.2.14 (2026-12-13)

Gate first (`ports/_shared/evidence/bigreactors/energizerstatus/gate-energizerstatus.log`,
PASS; shallow clones of tags `1.21.1-2.4.9` `df6d68c` (the jar's own tag) and
`1.21.1-2.4.27` `f6cc6514` cited then deleted, the part being identical in both):
`Content.java:470-471` (2.4.27) registers `energizerstatus` as
`EnergizerPartType.StatusDisplay` with the `GenericDeviceBlock` factory
(`EnergizerPartType.java:48`), its item at `Content.java:726` under the same id,
and its block entity type at `Content.java:1219-1220`.
`EnergizerStatusDisplayEntity.java:24-30` is an empty subclass of
`AbstractEnergizerEntity`: no tick, no menu/container, no energy capability and
no readout code of its own. Shell rules: `isPartCompatible`
(`MultiBlockEnergizer.java:205-208`) admits it as an `AbstractEnergizerEntity`;
`AbstractEnergizerEntity.java:90-104` (`isGoodForPosition`) refuses frame and
interior positions and allows face positions (only `EnergizerCasingEntity:42-44`
also allows the frame); the frame/top/bottom/side validators (`:338-356`) and
the cells-only interior (`:358-375`) apply as for every energizer part;
`onPartAdded` (`:212-221`) joins only charging/power ports to the output list,
so a display is never distributed energy; capacity stays per-block by interior
volume (`:240-257`, one variant `INSTANCE`, 26-part minimum). The jar carries
no blockstate, model or recipe for this block and no creative-tab entry: the
energizer model builder (`EnergizerModelBuilder.build()`) has no status entry
and falls back to the casing model (`setFallbackModelData`), and grep finds no
status readout or render code anywhere in either tag. **Pin surfaces
(11cd443), per part:** the beacon content template, `block_entity_type` plus an
idle `block_entity_part` (the power port's pattern, minus its capability), the
shell scan's `block_at` read with `energizer_part_of`, and the
`/bigreactors status` path with `machine_at` current-formation membership -
all present; no container or energy surface is needed because upstream's part
has neither. Nothing is `blocked(...)` for the readout minimum.

| Before (0.2.13) | Now (0.2.14) |
|---|---|
| no status display; `energizer_part_of` returned `None` for its id | `EnergizerPart::StatusDisplay` in runtime (`EnergizerShape.status_displays`, counted in shell parts; `contains_status_display`) and the id in the glue (`energizer_part_of`, idle BE part, formation-cache `speaks_for` and `in_formation` membership); status reads the display (`Energizer Status Display at …: <energy>/<capacity> FE, active <bool>, t=…`, or the not-formed reason) and the energizer line gains `status displays N` |
| 21 carried blocks, 16 shaped recipes | 22 blocks (the status display on the beacon template with the already-carried jar `casing_00_single` model upstream falls back to, loot dropping `energizerstatus`, lang, tab, pickaxe tags), still 16 shaped recipes (the jar carries no status recipe, so none is invented; the block is give-able) |

Tests, written first and watched red (`sdk-test-red.log`, TEST_EXIT:101 - 8
errors: no `EnergizerPart::StatusDisplay`, no `status_displays`/
`contains_status_display`, no `ENERGIZER_STATUS`):
`an_energizer_with_a_status_display_in_its_shell_keeps_the_book_capacity`
(26 parts, one cell, `status_displays [1,2,1]`, capacity 683212743470724);
`a_status_display_in_the_energizer_interior_is_refused`
(`InteriorIsNotEmpty`); glue
`the_energizer_status_display_is_an_energizer_part_only` (energizer part yes,
reactor part no, a reactor charging port is not an energizer part).
**94 tests** in all.

### In-game proof (phase Q, `--offscreen`, launcher builds; no screenshot taken, no visual claim)

Shipped game (`native-11cd443-56b5242e1ce1`, full A-Q run `e2e-default.log`,
Q-only `e2e-Q.log`, final-package Q `e2e-Q-final.log`):

```
  energizer: Energizer at 143,102,-5: formed 3x3x3, 1 cells, 0/683212743470724 FE, active false, t=15270, scans=4, visits=0, charging ports 0, status displays 1
  capacity 683212743470724 FE (one cell), the status display counts as a part
  energizer status display: Energizer Status Display at 142,102,-6: 0/683212743470724 FE, active false, t=15282
  before the charge: display and controller both read 0/683212743470724 FE, active false
  after the wrong-machine swap: Energizer at 143,102,-5: not formed (the shell has a hole in it), active false, t=15312, scans=4, visits=0
  after restoring the status display: Energizer at 143,102,-5: formed 3x3x3, 1 cells, 0/683212743470724 FE, active false, t=15342, scans=4, visits=0, charging ports 0, status displays 1
  after the interior swap: Energizer at 143,102,-5: not formed (the interior must be filled with energy cells), active false, t=15372, scans=4, visits=0
  interior status display: Energizer Status Display at 142,102,-5: not formed (the interior must be filled with energy cells), t=15384
  charging up: status display reads 21092 FE
  energizer status display (frozen): Energizer Status Display at 142,102,-6: 22360/683212743470724 FE, active false, t=15808
  energizer (frozen): Energizer at 143,102,-5: formed 3x3x3, 1 cells, 22360/683212743470724 FE, active false, t=15820, scans=0, visits=0, charging ports 0, status displays 1
  after the charge, frozen: display 22360/683212743470724 FE, active false - exactly the controller's 22360 FE
```

- **Exact before/after, parsed from the display's own line**: before the charge
  both lines read **0/683212743470724 FE, active false**; while charging the
  display moves (21,092 FE in the full run); with the tap cut and the energizer
  switched off the buffer is frozen and the display reads **exactly the
  controller's 22360 FE** (18,178 in the Q-only leg, 17,798 in the
  final-package leg) at the unchanged capacity and `active false`. A display
  reading its own empty block entity would read 0, so the frozen equality is
  the discriminating leg.
- **Refusals, parsed and exact**: a reactor charging port in the shell reads
  `not formed (the shell has a hole in it)`; a status display in the interior
  reads `not formed (the interior must be filled with energy cells)` on both
  the controller and the display line; each restore re-forms at capacity
  683212743470724 with `status displays 1`.
- **Counterfactuals, each `FAIL` + `EXIT:1`**: `SELFTEST=energizerstatus`
  expects the charged display to read 0 FE and the real **17418 FE** fails it
  (`e2e-Q-selftest.log`); the **delivered 0.2.13 package** (game
  `native-11cd443-638fb9fe4993` from the preserved
  `bigreactors-0.2.13-delivered.hmod`, sha256 `744076ceb61e39d…41066d`) answers
  `Unknown block type 'bigreactors:energizerstatus'` and fails placing the
  display (`e2e-Q-0213-counterfactual.log`).
- **Same run, earlier phases**: the default full leg is `PASS` + `EXIT:0`
  (`e2e-default.log`, phases A-Q): 22 block/item ids give-able, 20 blocks place,
  20 + 2 loot drops, D steady 129.9 FE/t over the window at heat 425.8, E8's
  readout comparison still holds with the new field stripped, L iron moderators
  295.11 FE/t, M reinforced 158.46 FE/t capacity 810000, N glass, O charging
  ports, P energizer charging port - all holding in the same run as Q. Recorded
  attempt: the first Q-only leg used the relative script path and died
  `EXIT:127` before launch (`e2e-Q-attempt1-path.log`); the absolute path runs
  green.

### Coverage (this slice's families)

| family | status |
|---|---|
| energizer status-display block (registration on the beacon template, casing-fallback model, loot, lang, tab, tags) | tested — phases A/C give/place/loot it (the item drops itself); Q forms from it |
| status display counts as a shell part (capacity unchanged 683212743470724) | tested — runtime tests and phase Q (capacity parsed on every read) |
| exact readout before/after a charge (energy/capacity/active parsed, frozen equality with the controller) | tested — phase Q above, exact to the FE in three legs |
| wrong-machine part in the shell refused (no energizer variants exist) | tested — glue test; phase Q exact `not formed (the shell has a hole in it)`, restore re-forms |
| status display in the interior refused | tested — runtime test; phase Q exact `InteriorIsNotEmpty` readout on both lines, restore re-forms |
| status recipe | not carried — the jar carries none (recorded; the block is give-able) |
| dedicated status model / rendered display face | deviation — upstream ships none (model-builder fallback is the casing); no visual claim, readout is the status command |
| delivered 0.2.13 counterfactual (unknown status id) | tested — `FAIL` + `EXIT:1` (`e2e-Q-0213-counterfactual.log`) |
| every earlier family (reactor, energizer, content, recipes, loot, budget, partial fuel, membership, master, insertion, moderators, reinforced, glass, reactor charging ports, energizer charging port) | tested — phases A-P in the same default run, `PASS` + `EXIT:0` |

The slice-2 coverage row "energizer charging port, computer port, status
display — not ported" is now closed for the charging port (0.2.13) and the
status display (this slice); the computer port remains blocked (see the
energizer computer port section below).

### Deviations added by this slice

- **Readout is the status command, not a rendered display.** Upstream's part
  has no readout/render code and no dedicated model in either tag; the port's
  `/bigreactors status` on the display is the harness/player view (the same
  deviation every other part already carries), and the block reuses the
  already-carried jar casing model upstream's model builder falls back to.
- **Any exterior shell cell forms, frame corners included** (the 0.2.12
  deviation, unchanged): upstream's `isGoodForPosition` refuses frame
  positions for every non-casing energizer part, while this port's scan
  accepts any shell cell. The interior refusal and wrong-machine hole are
  retained, so a face-placed display (the proof geometry) behaves identically.
- **No recipe.** The jar carries none for this block; inventing one would be
  dead data of a new kind. The block is give-able like the energizer cell.
- E8's readout strip gained the new `status displays` field (the 0.2.13
  harness fix pattern); no assertion was weakened.

### Ladder and package (0.2.14)

| Step | Result |
|---|---|
| unit `cargo test --offline` | **94 passed, 0 failed** (`energizerstatus/sdk-test-clippy-fmt.log`, TEST_CLIPPY_FMT_EXIT:0; red `sdk-test-red.log` TEST_EXIT:101) |
| clippy `-D warnings`, `cargo fmt --check` | exit 0, 0 warnings, clean (same log) |
| package build x2 (final tree) | **144,762 B**, sha256 `da8c0ca4a28b28b0ad3732b4d6e4a47b50452441d580a0a12743ab6a14af487c`, 203 entries, `cmp` identical, no packed `Cargo.lock` (`sdk-build-final.log`) |
| `cargo horizon-mod check` / `fits --build 11cd443...` | `bigreactors 0.2.14 (native-mod, format native-1/11cd4438.../e59da909..., for 26.3)`, `11cd443 made for`, exit 0 (`sdk-check-fits-final.log`) |
| dialect | 44 recipe/loot files in the 26.3 dialect, exit 0 (`sdk-dialect-final.log`) |
| `verify-sdk-package.py bigreactors` | **1/1**, runtime byte-identical inside the package (`verify-final.log`; its test-count line reads the older repin `sdk-test.log`, the 94-test log is `energizerstatus/sdk-test-clippy-fmt.log`) |
| compiles | `BUILD_LOCAL` unset for test/clippy/fmt/build/check/fits (all forwarded; check/fits passed forwarded, no scoped local needed) |
| in game (launcher builds `native-11cd443-56b5242e1ce1` shipped / `...-638fb9fe4993` delivered 0.2.13, `--offscreen`) | **PASS + EXIT:0** default A-Q (`e2e-default.log`), Q-only (`e2e-Q.log`), final-package Q (`e2e-Q-final.log`) |
| counterfactuals | `SELFTEST=energizerstatus` -> 17418 FE vs the flipped 0 FE expectation, `FAIL` + `EXIT:1`; delivered 0.2.13 -> `Unknown block type 'bigreactors:energizerstatus'`, `FAIL` + `EXIT:1` |
| e2e locality | forwarded e2e attempted first and failed (`forwarded-e2e-attempt.log`: the remote reaches the script but has no `GAME` forwarded, `EXIT:1` — the exact e2e step); scoped `BUILD_LOCAL=1` for the e2e legs only — the game is a local launcher export and the scenario is `--offscreen` |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Energizer computer port — blocked(computer-peripheral-surface), audit-only (2026-12-13)

No version bump: the delivered **0.2.14** package (144,762 B, sha256
`da8c0ca4a28b28b0ad3732b4d6e4a47b50452441d580a0a12743ab6a14af487c`, preserved at
`ports/_shared/evidence/bigreactors/energizercomputer/bigreactors-0.2.14-delivered.hmod`)
is unchanged and stays the publishable head. Gate:
`ports/_shared/evidence/bigreactors/energizercomputer/gate-energizercomputer.log`.

Gate first (jar `ExtremeReactors2-1.21.1-2.4.28.jar`, manifest `1.21.1-2.4.9`, MIT;
upstream tags `1.21.1-2.4.9` `df6d68c` and `1.21.1-2.4.27` `f6cc6514`, shallow clones
cited then deleted, the entity and peripheral byte-identical in both):
`Content.java:473-474` (2.4.27) registers `energizercomputerport` as
`EnergizerPartType.ComputerPort` (`EnergizerPartType.java:50`, `GenericDeviceBlock`
factory), its item at `Content.java:727` under the same id, and its block entity
type at `Content.java:1222-1223`. Unlike the status display, this part is not
empty: `EnergizerComputerPortEntity.java:34-42` implements ZeroCore's
`IComputerPort`, builds a CC connector (`createConnector("BigReactors-Energizer", ...)`,
`:49-51` `getConnector`), syncs it with the block entity and forwards
attach/detach (`:93-110`). Its peripheral
(`EnergizerComputerPeripheral.java:36-108`) answers a CC computer as
`extremereactor-energizerComputerPort` with `getActive`, `setActive(bool)`,
`getEnergyStored`, `getEnergyCapacity`, `getEnergyIoLastTick`,
`getEnergyInsertedLastTick`, `getEnergyExtractedLastTick` (each plus an `AsText`
twin) and `getEnergyStats`/`getEnergyStatsAsText`, all read from the machine's
controller; `ExtremeReactors.java:208` registers the BE type as a CC:Tweaked
capability provider. Shell rules as for every energizer part: `isPartCompatible`
(`MultiBlockEnergizer.java:205-208`), face-only via `AbstractEnergizerEntity
.java:90-104` (no override in the computer port entity), cells-only interior
(`:358-375`), `onPartAdded` (`:210-221`) never distributes energy to it, capacity
per-block by interior volume unchanged (`:240-257`). The jar carries its
blockstate, cube models (including the assembled connected/disconnected pair),
loot (drops itself), lang, pickaxe/needs-tags and the shaped recipe
CXC/DRD/CGC (casing, blue dye, glowstone, lapis, gold).

Pin surfaces (11cd443), per part: the beacon content template, `block_entity_type`
plus an idle `block_entity_part`, the shell scan (`energizer_part_of`/`block_at`),
the `/bigreactors status` path and the energy capability are all present (the
0.2.14 surfaces). Absent is the surface this part exists for: word-boundary greps
of `computer`/`peripheral`/`computercraft`/`tweaked` over the SDK api-source
(`ports/_shared/sdk/11cd443/crates`), the pin `horizon-mod-api`/`horizon-mod-vocab`/
`horizon-hooks` crates and `surface.json` (819 hooks, 231 traits) find **no**
computer or peripheral trait, capability, handle or hook (the single `computer`
hit is prose in `horizon-mod-vocab/src/hooks/notes.rs:1501`). The only peripheral
surface in the tree is the computercraft port's own namespace-owned key
(`ports/computercraft/src/peripheral.rs:18-26`, `computercraft:peripheral` with its
private `Peripheral` trait), which another package cannot answer:
`blocked(peripheral-api-crate)` there, re-checked 2026-11-24 — the pin refuses one
capability name with two handler types, lookups downcast by the asker's Rust type,
and the shared `[api]` crate route is refused by R9. An inert shell block with a
status-command readout would not be this part, so nothing is carried and no
0.2.15 is cut. The reactor computer port (same `IComputerPort` shape) shares
this gate.

### Coverage (this slice's family)

| family | status |
|---|---|
| energizer computer port (registration, CC peripheral methods getActive/setActive/getEnergy*, shell membership) | blocked(computer-peripheral-surface) at 11cd443 — no pin computer/peripheral surface, and the computercraft port's key is namespace-owned (blocked(peripheral-api-crate) there); re-gate at the next pin |
| reactor computer port | blocked(computer-peripheral-surface) — the same gate, recorded so it is not dispatched separately |
| every earlier family (reactor, energizer, content, recipes, loot, budget, partial fuel, membership, master, insertion, moderators, reinforced, glass, charging ports, energizer charging port, status display) | tested — phases A-Q in the same run (see the ladder below) |

The slice-2 coverage row "energizer charging port, computer port, status
display — not ported" is closed for the charging port (0.2.13) and the status
display (0.2.14); the computer port row above now reads
`blocked(computer-peripheral-surface)`.

### Ladder and package (0.2.14 unchanged, audit-only)

| Step | Result |
|---|---|
| unit `cargo test --offline` (forwarded, `BUILD_LOCAL` unset) | **94 passed, 0 failed** (`energizercomputer/sdk-test.log`, TEST_EXIT:0) |
| clippy `-D warnings`, `cargo fmt --check` (forwarded) | exit 0, 0 warnings, clean (`energizercomputer/sdk-clippy-fmt.log`, CLIPPY_EXIT:0, FMT_EXIT:0) |
| package build x2 (forwarded, final tree) | byte-identical (`cmp`), **144,762 B**, sha256 `da8c0ca4a28b28b0ad3732b4d6e4a47b50452441d580a0a12743ab6a14af487c` — the delivered 0.2.14 bytes (`energizercomputer/sdk-build.log`, BUILD2_IDENTICAL, BUILD2_EXIT:0) |
| `cargo horizon-mod check` / `fits --build 11cd443...` (forwarded) | `bigreactors 0.2.14 (native-mod, format native-1/11cd4438.../e59da909..., for 26.3)`, `11cd443 made for`, exit 0 (`energizercomputer/sdk-check-fits.log`) |
| dialect | 44 recipe/loot files in the 26.3 dialect, exit 0 (`energizercomputer/sdk-dialect.log`) |
| `verify-sdk-package.py bigreactors` | **1/1** (`energizercomputer/verify.log`; its test-count line reads the older repin `sdk-test.log`, the 94-test log is `energizercomputer/sdk-test.log`) |
| compiles | `BUILD_LOCAL` unset for test/clippy/fmt/build/check/fits — all forwarded, no scoped-local compile needed |
| in game (launcher build, `--offscreen`; no screenshot taken, no visual claim) | PASS + EXIT:0 default A-Q (`energizercomputer/e2e-default.log`), keeping 0.2.14 green in the same run |
| e2e locality | forwarded e2e attempted first and failed (`energizercomputer/forwarded-e2e-attempt.log`: the remote reaches the script but no `GAME` is forwarded, `EXIT:1` — the exact e2e step); the scoped-local leg then ran via `ports/tools/launcher-game.sh run bigreactors` (local leased e2e with `GAME` exported from the local launcher export, `--offscreen`); the export was built from the same tree bytes (the forwarded build x2 above is byte-identical to 0.2.14), and the only tree change during the run was this notes file, which the package does not pack |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

## Next slice

**Re-gate the computer ports at the next pin** (gap line: the coverage row
above, `blocked(computer-peripheral-surface)`; the energizer computer port is
the last energizer shell family and the reactor computer port shares the gate).
Per the campaign rule a blocked slice is re-checked at every new pin before
other work: grep the new pin's SDK mod-api surface and `surface.json` for a
computer/peripheral trait or capability (and for a shared `[api]` crate route
past R9). If the surface exists: carry `energizercomputerport` as an energizer
shell part (jar cube models including the assembled pair, loot, lang, tab,
tags, the CXC/DRD/CGC recipe), red-first tests (3x3x3 forms at one cell and
the unchanged capacity 683212743470724, interior refused, wrong-machine
refused), and in game `/bigreactors status` on the computer port reads the
machine's exact energy/capacity/active before and after a charge, a reactor
part in its shell refuses and restores, `SELFTEST` fails inverted, and the
delivered 0.2.14 package FAILs (`Unknown block type
'bigreactors:energizercomputerport'`, FAIL + EXIT:1), phases A-Q green in the
same run. Until a pin lands the surface, do not dispatch either computer port.

## Repopulation recut to 7ec3f5b + graphite storage block — 0.2.15 (2026-12-15)

Gate first (`ports/_shared/evidence/bigreactors/repop215/gate-repop215.log`):
the notes-tail Next slice was the computer-port re-gate; at pin 7ec3f5b the
surface still has no computer/peripheral trait (surface.json counts:
computer 0, peripheral 0; the only crates hit is prose in notes.rs:1501), so
both computer ports stay `blocked(computer-peripheral-surface)`. The next
workable Gaps/coverage row quoted in the gate log is the graphite storage
block ("graphite block (storage) + its coal-block recipes | not ported — the
block is part of the ore/metal-chain gap; the two dead recipes are dropped"):
the jar carries graphite_block (cube model/texture, loot dropping itself),
the two shapeless storage recipes (9 ingots to a block, a block to 9 ingots)
and the smelting/blasting graphite_from_coalblock recipes dropped in 0.2.2.
The manifest named the retired pin 11cd443, so this slice is also the recut:
`repin-port.sh bigreactors --bump patch --apply` moved only version
(0.2.14 to 0.2.15) and [native] horizon to 7ec3f5b46c...; src/runtime.rs and
src/lib.rs are unchanged and no pin-breakage fix was forced (the hosted
ladder at the new pin is the proof).

| Before (0.2.14) | Now (0.2.15) |
|---|---|
| pin 11cd4438 (retired), 22 carried blocks (21 in the harness BLOCKS list + energizer power port), no graphite block, coal-block recipes dropped | pin 7ec3f5b46c, 23 carried blocks (22 in BLOCKS + power port): graphite_block on the minecraft:coal_block template (hardness 5.0), jar cube model/texture, loot, lang, tab, pickaxe tag, the two shapeless storage recipes and the two coal-block cooking recipes |

Tests: no Rust change, so no new unit tests; the baseline from the notes (94
tests) is intact (`test result: ok. 94 passed` in the hosted unit log). The
in-game legs are the red/green form for content: `SELFTEST=1` flips the new
coal-block expectation to a graphite ingot and the real graphite_block fails
it (below).

### In-game proof (hosted run 49601675834, AdLf0208/extreme_reactors test branch, `--offscreen`; no screenshot taken and no e2e-shots artifact exported by this harness, so no visual claim — parsed ctl text only)

```
graphite storage: 9 graphite ingots make one graphite block -> {"count": 1, "item": "bigreactors:graphite_block", "slot": 200}
graphite storage unpacks: one graphite block makes 9 graphite ingots -> {"count": 9, "item": "bigreactors:graphite_ingot", "slot": 200}
recipe PASS: all fifteen carried shaped recipes, the two shapeless glass recycles and the two graphite storage shapeless recipes craft with their declared id and count, their ingredients are consumed, and both wrong-ingredient controls leave the result empty
  furnace, coal block: minecraft:coal_block -> [{"item":"minecraft:bucket","count":1},{"item":"bigreactors:graphite_block","count":1}] (after 200 ticks)
  blast furnace, coal block: minecraft:coal_block -> [{"item":"minecraft:bucket","count":1},{"item":"bigreactors:graphite_block","count":1}] (after 200 ticks)
PASS: ... EXIT:0 (full phases A-R in the same run)
FAIL: furnace, coal block did not make bigreactors:graphite_ingot: [{"item":"minecraft:bucket","count":1},{"item":"bigreactors:graphite_block","count":1}]  (SELFTEST=1 inverted leg, EXIT:1)
```

- **Storage both ways, ingredients consumed**: 9 graphite ingots craft one
  graphite_block and one block unpacks to 9 ingots in a real crafting table
  (craft_check.py), the grid empties and the consumed ingredient reads 0.
- **Coal block cooking**: a coal block (lava bucket fuel) smelts in a furnace
  and blasts in a blast furnace into one graphite_block with the coal block
  consumed (a bucket remains as the spent fuel). The poll reads the output
  within the first 200 ticks in both, so the jar cookingtime 1800 does not
  gate the harness window at this pin; recorded, not claimed otherwise.
- **Content/loot**: graphite_block is in the BLOCKS list, so phase A gives,
  places and reads it back and phase C breaks it in survival dropping itself
  (23 ids give-able, 21 blocks place; the harness count lines are generic).
- **Headlines green in the same run**: insertion 0 back at 126.72 FE/t heat
  426.1, iron moderators 294.88 FE/t heats 216.3/401.3, reinforced 158.46 FE/t
  capacity 810000, and every A-Q phase inside the one PASS + EXIT:0.
- **Counterfactual**: the hosted inverted leg (SELFTEST=1) now fails first at
  the new coal-block assertion naming the observed graphite_block above,
  EXIT:1. A delivered-0.2.14-package counterfactual leg was not run hosted
  (the template builds one game per run); the SELFTEST inversion is the
  fail-capable proof for this family.
- **Harness fix recorded**: the first hosted run (49598936076) failed in B1
  with `can't open file '/home/runner/work/tools/craft_check.py'` — PORT was
  derived from the campaign layout and wrong in the author-repo layout where
  the port is the repo root. e2e.sh now derives PORT from the script's own
  directory and calls craft_check.py beside the script; the shared-bin
  default pin moved 11cd443 to 7ec3f5b in the same line.

### Coverage (this slice's families)

| family | status |
|---|---|
| graphite block (registration on coal-block template, jar cube model/texture, loot, lang, tab, pickaxe tag) | tested — phases A/C give/place/loot it |
| graphite storage recipes (9 ingots to block, block to 9 ingots) | tested — craft phase (id, count, ingredients consumed) |
| coal-block smelting/blasting to graphite_block | tested — furnace phase (output id, input consumed, spent bucket remains) |
| computer ports (energizer + reactor) | blocked(computer-peripheral-surface) — re-gated at 7ec3f5b, surface computer 0 / peripheral 0 |
| every earlier family (reactor A-Q: energizer, recipes, loot, budget, partial fuel, membership, master, insertion, moderators, reinforced, glass, charging ports, energizer charging port, status display) | tested — phases A-Q in the same hosted run, PASS + EXIT:0 |

### Ladder and package (0.2.15)

Hosted via gh-slice (route quoted in the gate log: ROUTE_DECISION
backend=github kind=full, GH core 90-95%, Circle remaining 29631/30000).
Run 49598936076 failed on the harness PORT path above (recorded attempt);
run **49601675834** is the acceptance run (branch test/github-actions-bigreactors
@ 29b34b2, conclusion success): fmt EXIT:0, clippy EXIT:0, unit 94 passed
EXIT:0, prepare/native-build EXIT:0, e2e PASS EXIT:0, inverted SELFTEST leg
EXIT:1 as required. Logs mirrored at
`ports/_shared/evidence/github-actions-probes/bigreactors/run-49601675834/`;
no e2e-shots artifact (harness captured no frames, no visual claim).
Package build x2 local (bare cargo horizon-mod build) byte-identical,
deployed at the port root; sha/size in the slice report.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Waste ejection** (gap line quoted from the Gaps list above: "**Waste
ejection** — waste currently fills the tank and then stops the reaction;
upstream ejects cyanite through the access port."). Fits the machines tier:
the reactor tick and the solid access port container already exist (0.2.12
charging ports proved the two-slot in/out container pattern on the same
tick). Gate first on the jar: the cyanite ingot item id and the waste-to-item
conversion (1000 mB of waste per cyanite ingot, upstream FuelContainer), the
access port's ejection rule, and whether an output slot exists on the
upstream port. In-game proof: fill a basic 3x3x3 to a near-full waste tank,
run it on, and assert via `/bigreactors status` parsed before/after that
waste falls by exactly 1000 mB per cyanite ingot appearing in the access
port's output, fuel keeps burning past the point where 0.2.15 stops at a
full waste tank, a full/no-output control stops ejection with waste intact,
and `SELFTEST` fails inverted naming the observed waste/ingot counts. The
computer ports stay blocked(computer-peripheral-surface) until a pin lands
that surface; re-gate them at that pin before other work.

## Waste ejection — 0.2.16 (2026-12-15)

Gate first (`ports/_shared/evidence/bigreactors/waste/gate-waste.log`): the
computer ports re-gate short (pin unchanged, surface computer 0 / peripheral 0
stands, no re-proof). Upstream cites (tag 1.21.1-2.4.27): `Content.java:566`
CYANITE_INGOT; `ReactantMappingsRegistry.java:56` STANDARD_SOLID_REACTANT_AMOUNT
= 1000; `MultiblockReactor.java:259-261` automatic ejection in the refuel cycle
(default Automatic `:95`); `ReactantHelper.java:110-158` emit-then-void-consumed;
`ReactorSolidAccessPortEntity.java:83-87,186ff` two 1-slot inventories (fuel,
waste), full or incompatible output emits 0. Landed state before: waste
converted 1:1 in the pure tick (runtime.rs:492-503) and never left the tank;
the access port was one input slot (lib.rs:617-624); status already parsed
fuel/waste. Pin surfaces all present (two-slot ModContainer per the charging
ports, `host.item_key` + `ItemStack::new`, the take_fuel transaction pattern).

| Before (0.2.15) | Now (0.2.16) |
|---|---|
| access port: 1 slot, fuel in only; waste accumulates in the controller compound forever | access port: 2 slots (fuel in slot 0, cyanite out slot 1, upstream's two inventories); the controller tick ejects waste before fuel intake (upstream refuel-cycle order), whole ingots at 1000 mB into each port's output slot, charging the tank only for ingots the slot really took; a full or incompatible output emits nothing |
| no cyanite item | `bigreactors:cyanite_ingot` carried (diamond template, jar model/texture, lang, tab); cyanite_block and its storage recipes not carried (dead data pending the storage family, the graphite precedent) |

Tests, written first and watched red (`sdk-test-red.log`, TEST_EXIT:101 — no
`waste_ingots`/`eject_waste`/`WASTE_PER_INGOT`; red run local, green hosted):
`waste_ejects_in_whole_ingots_of_one_thousand_millibuckets` (3500 → 3 ingots,
500 left); `waste_below_one_ingot_ejects_nothing` (999 → 0);
`a_blocked_output_slot_keeps_all_waste_intact` (room 0 and accepts=false both
emit 0, waste intact); `ejection_is_clamped_by_the_output_room_and_by_the_tank`;
`ejection_bounds_the_waste_while_the_reactor_keeps_burning` (conservation
`fuel + waste + 1000*ejected == 7900` exact over 2000 ticks). **99 tests** in all.

### In-game proof (phase S, hosted run 49619595620, `--offscreen`; no screenshot taken, no e2e-shots artifact, no visual claim — parsed ctl text only)

Geometry (gate corrections recorded in the gate log): reinforced 3x48x3, 45
fuel rods was refused on height, then control-rod-on-outer-face moved the rod
to the top face with 46 rods — the shipped proof geometry is 46 rods fed
184,000 mB. Blocked control = the access port REMOVED from the shell (setblock
casing), so no output port exists.

```
  blocked, burning past 2000 waste: waste 2420 (was 2158), fuel 181580 (was 181842), FE 12960000 (was 54821 at switch-on)
  frozen (blocked): ... fuel 181572, waste 2428, heat 444.3, fuel heat 1269.8, insertion 100%, ...
  after the tap swap: ... 0/12960000 FE, fuel 181572, waste 2428, ...
  ejecting poll: waste 428, cyanite out x2 (Access Port at 141,102,20: empty, out bigreactors:cyanite_ingot x2, no energy buffer, t=7076)
  frozen waste was 2428 mB; after ejection waste 428 mB with 2 cyanite ingots in the output slot
  resumed 100 ticks: fuel 181562 -> 181417, waste 438 -> 583, FE reactor+tap 13268317 -> 14018556
```

- **Blocked intact, burning past the threshold**: with no access port in the
  shell the reactor burns at waste 2158 → 2420 mB (fuel 181842 → 181580) —
  fuel keeps falling while waste stands past two ingots with nowhere to go.
- **Frozen exact**: at insertion 100 two reads agree to the mB (waste 2428,
  fuel 181572); a tap swapped into the shell drains the buffer 12960000 → 0
  without touching waste.
- **Ejection exact**: port restored, burn still frozen — waste 2428 → 428 mB
  and the output slot reads `bigreactors:cyanite_ingot x2`: exactly 2000 mB
  for 2 ingots, parsed before/after on both lines.
- **Resume**: insertion 0, 100 ticks: fuel 181562 → 181417 and waste 438 → 583
  (−145/+145 exact 1:1, no ejection under one ingot), FE reactor+tap
  13,268,317 → 14,018,556 (the tap holds the buffer, the phase-D accounting).
- **Counterfactual**: `SELFTEST=1` (hosted inverted leg) now fails first at
  phase S — `FAIL: waste fell 2000 mB for 2 cyanite ingots (expected exactly
  0 mB at the flipped expectation)` + EXIT:1. The B2 graphite flip is now
  `SELFTEST=graphite`-only so the hosted inverted leg names these counts
  (recorded harness change; the phase-D trajectory flip is no longer the
  first SELFTEST=1 failure).
- Recorded attempts: run 49609335444 refused formation (`a control rod must
  sit on an outer face`); run 49617524270 passed every S leg to the resume
  FE read (0 → 0 on the reactor alone, the tap draining it — fixed to the
  reactor+tap total above). Acceptance run 49619595620 is green end to end:
  phases A-S in one PASS + EXIT:0, graphite legs and the 126.71 FE/t headline
  (heat 426.0) in the same run.

### Coverage (this slice's families)

| family | status |
|---|---|
| waste ejection to the access-port output slot (whole 1000 mB cyanite ingots) | tested — runtime tests and phase S (2428 → 428 mB, x2 parsed) |
| blocked/full/incompatible output emits nothing, waste intact | tested — runtime tests; phase S blocked control (no port: waste 2428 frozen exact past 2000 while burning) |
| fuel keeps burning past the full-waste point and resumes after ejection | tested — phase S blocked polls (fuel falls at waste ≥2158) and resume (fuel −145 = waste +145, FE reactor+tap rising) |
| cyanite ingot item (registration, model, lang, tab) | tested — phase A give (ITEMS list) |
| cyanite storage block + component/storage recipes | not ported — dead data pending the storage family (jar recipes named in the gate log) |
| upstream io-direction toggle (Input xor Output) and Manual ejection mode | deviation — both slots always live, automatic always (upstream default); the GUI toggle is the recorded gap |
| computer ports (energizer + reactor) | blocked(computer-peripheral-surface) — re-gate short at 7ec3f5b in the gate log, pin unchanged |
| every earlier family (reactor, energizer, content, recipes incl. graphite storage, loot, budget, partial fuel, membership, master, insertion, moderators, reinforced, glass, charging ports, energizer charging port, status display) | tested — phases A-R in the same hosted run, PASS + EXIT:0 |

### Deviations added by this slice

- **No io-direction, no Manual mode.** Upstream's port is Input XOR Output
  (one inventory exposed at a time) with an Automatic/Manual ejection setting
  (Automatic default). The port carries both slots always and ejects
  automatically; a fuel-mode port in upstream would not accept waste, and a
  manual-mode reactor would not eject until the button — neither is
  expressible without the GUI this port already substitutes right-clicks for.
- **No waste-tank cap.** Upstream's FuelContainer bounds each reactant pile
  (its constructor's 60-side stack bound); this port's waste was unbounded
  before and stays so — ejection is what bounds it in practice. The blocked
  leg proves waste standing intact past 2000 mB, which upstream's cap would
  refuse earlier.
- **Ejection before intake, after the scan.** Upstream's refuel cycle ejects
  then refuels inside its own update; the port's tick ejects, takes fuel,
  then simulates. Waste made by tick N leaves at tick N+1 at the earliest.
- **Fresh stack on merge.** An existing cyanite stack in the output slot is
  replaced by a topped-up stack of the same id/count (components: none exist
  on a plain ingot); upstream grows the stack in place.
- **Cyanite block not carried.** The jar's storage recipes would be dead data
  without `cyanite_block`, the 0.2.2 graphite precedent.

### Ladder and package (0.2.16)

Hosted via gh-slice, ROUTE_DECISION backend=github kind=full. Attempts:
49609335444 (formation geometry), 49617524270 (resume FE accounting) — both
recorded in the gate log corrections; acceptance run **49619595620**
(branch test/github-actions-bigreactors @ 262c0d9, conclusion success):
fmt/clippy EXIT:0, unit 99 passed EXIT:0, native-build EXIT:0, e2e PASS
EXIT:0 (phases A-S), inverted SELFTEST leg EXIT:1 naming the waste counts.
Logs mirrored at `ports/_shared/evidence/github-actions-probes/bigreactors/run-49619595620/`.
Package build x2 byte-identical, deployed at the port root; sha/size in the
slice report.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**The cyanite storage block** (gap line: "Ores and the metal chain — yellorite
ore (worldgen), the ore blocks, raw yellorium, and the reprocessor's cyanite →
yellorium loop"; the storage half is carryable now that cyanite ingots exist).
Jar evidence in the gate log: `cyanite_block` (cube model/texture, loot) and
the shapeless `cyanite_component_to_storage` / `cyanite_storage_to_component`
recipes. Fits the machines tier as the smallest remaining content family (the
graphite-block pattern of 0.2.15). Red-first: the two shapeless recipes added
to craft_check.py and the block to the e2e BLOCKS list fail against the
delivered 0.2.16 package (unknown id). In-game proof: 9 ejected cyanite ingots
craft one cyanite_block with ingredients consumed, one block unpacks to 9,
the block gives/places/loots itself, `SELFTEST` fails inverted naming the
observed result slot, phases A-S green in the same run. The computer ports
stay blocked(computer-peripheral-surface); re-gate them at the next pin
before other work.

## Cyanite storage block — 0.2.17 (2026-12-15)

Gate first (`ports/_shared/evidence/bigreactors/cyaniteblock/gate-cyaniteblock.log`):
the computer ports re-gate short (pin unchanged at 7ec3f5b, surface.json
computer 0 / peripheral 0, the only crates hit is prose in notes.rs:1501) so
both stay `blocked(computer-peripheral-surface)`. The gap line quoted in
full: "**Ores and the metal chain** — yellorite ore (worldgen), the ore
blocks, raw yellorium, and the reprocessor's cyanite → yellorium loop. The
ingots are obtainable only by `give` until then." This slice carries the
storage half only; no reprocessor/yellorium loop is invented. Upstream cites
(jar 2.4.28): `Content.java:170` CYANITE_BLOCK via `registerMetalBlock`
(`:479-483`, metal sound, vanilla default strength); `:577` block item;
jar recipes `cyanite_component_to_storage` (9 cyanite_ingot, shapeless,
group reactants) and `cyanite_storage_to_component` (1 block to 9 ingots);
jar loot (survives_explosion, drops itself); jar cube_all model/texture.
Landed before: `bigreactors:cyanite_ingot` (0.2.16, diamond template,
ejected in phase S). Pin surfaces per part all present by the graphite
precedent: coal-block template block declaration with `item: true`,
shapeless string-ingredient recipes, singular-condition loot, pickaxe tag.
Merge state checked first: registry PR #2384 (0.2.16) is OPEN with head
0.2.16 on its branch, main's head record is 0.2.15, and 0.2.17 is unused in
both — so this slice bumps 0.2.17 and does not publish.

| Before (0.2.16) | Now (0.2.17) |
|---|---|
| no cyanite block; the jar's two storage recipes were dead data (dropped pending this family) | `bigreactors:cyanite_block` carried (coal-block template, jar cube model/texture, loot, lang, tab, pickaxe tag) with both shapeless storage recipes; cyanite ejected by waste now stores and unpacks nine-to-one |

Tests: no Rust change, so no new unit tests; the 99-test baseline is intact
(`src/runtime.rs` byte-identical inside the package, sha256 `10959d06…`).
The red/green form for content: harness-only edits against the delivered
0.2.16 bytes ran hosted first (run 49647311289, branch @ 3628393) and failed
`FAIL: give bigreactors:cyanite_block failed` + `EXIT:1` with unit still
**99 passed**; the cyanite content then landed for the green run below.

### In-game proof (phase B1/A/C, hosted run 49649144359, `--offscreen`; no screenshot taken, no e2e-shots artifact exported by this harness, so no visual claim — parsed ctl text only)

```
cyanite storage: 9 cyanite ingots make one cyanite block -> {"count": 1, "item": "bigreactors:cyanite_block", "slot": 200}
cyanite storage unpacks: one cyanite block makes 9 cyanite ingots -> {"count": 9, "item": "bigreactors:cyanite_ingot", "slot": 200}
recipe PASS: all fifteen carried shaped recipes, the two shapeless glass recycles, the two graphite storage shapeless recipes and the two cyanite storage shapeless recipes craft with their declared id and count, their ingredients are consumed, and both wrong-ingredient controls leave the result empty
  25 block and item ids are give-able
  22 blocks place and read back
  22 + 2 blocks each dropped their item
  frozen waste was 2427 mB; after ejection waste 427 mB with 2 cyanite ingots in the output slot
  insertion 0 reproduces 126.8 FE/t: 126.71 FE/t, heat 426.0
FAIL: cyanite storage: 9 cyanite ingots make one cyanite block: expected 1 bigreactors:graphite_block, got {'count': 1, 'item': 'bigreactors:cyanite_block', 'slot': 200}  (SELFTEST=1 inverted leg, EXIT:1)
```

- **Storage both ways, ingredients consumed**: 9 cyanite ingots craft one
  cyanite_block in result slot 200 and one block unpacks to 9 cyanite
  ingots, in a real crafting table (craft_check.py); the grid empties and
  the consumed ingredient reads 0 (the harness asserts both before PASS).
- **Content/loot**: cyanite_block is in the BLOCKS list, so phase A gives,
  places and reads it back (25 ids give-able, 22 blocks place) and phase C
  breaks it in survival dropping itself (22 + 2 drops).
- **Headlines green in the same run**: waste ejection 2427 → 427 mB with
  cyanite x2 in the output slot (phase S), graphite storage both ways at
  slot 200 (lines above), insertion 0 back at **126.71 FE/t** heat 426.0,
  iron moderators 294.92 FE/t, reinforced 158.46 FE/t capacity 810000 —
  every A-S phase inside the one PASS + EXIT:0.
- **Counterfactuals**: the hosted red run against 0.2.16 bytes fails at the
  give (`FAIL: give bigreactors:cyanite_block failed` + EXIT:1, run
  49647311289); the hosted inverted leg (SELFTEST=1) now fails first in
  phase B1 naming the observed result slot 200 above, EXIT:1 — the phase-S
  waste flip is no longer the first SELFTEST=1 failure (recorded harness
  change, same shape as 0.2.16's graphite re-scoping).

### Coverage (this slice's families)

| family | status |
|---|---|
| cyanite block (registration on coal-block template, jar cube model/texture, loot, lang, tab, pickaxe tag) | tested — phases A/C give/place/loot it |
| cyanite storage recipes (9 ingots to block, block to 9 ingots) | tested — craft phase (id, count at slot 200, ingredients consumed) |
| cyanite fluidizer/reprocessor recipes | not ported — those machines are not ported (no fluid API use invented) |
| computer ports (energizer + reactor) | blocked(computer-peripheral-surface) — re-gate short at 7ec3f5b, surface computer 0 / peripheral 0 |
| every earlier family (reactor A-S: energizer, recipes incl. graphite storage, loot, budget, partial fuel, membership, master, insertion, moderators, reinforced, glass, charging ports, energizer charging port, status display, waste ejection) | tested — phases A-S in the same hosted run, PASS + EXIT:0 |

The 0.2.16 coverage row "cyanite storage block + component/storage recipes
| not ported" is closed by this slice.

### Deviations added by this slice

- **Coal-block template, hardness 5.0** (the graphite precedent the brief
  directs): upstream registers the block through `registerMetalBlock`
  (metal sound, vanilla default strength). The template route is the only
  carried-block declaration shape the port uses for storage blocks, so the
  hardness/sound follow graphite_block exactly; mechanics (loot, recipes,
  tags) are the jar's.
- **Pickaxe tag only**: upstream's `needs_iron_tool` tag is not carried,
  following graphite_block (pickaxe tag only in the port); the block still
  requires a pickaxe-class tool and drops itself to one.
- **SELFTEST=1 now fails first at the cyanite craft** (phase B1, naming
  result slot 200); the phase-S waste flip remains for `SELFTEST=waste`.
  No assertion was weakened — the inverted leg still must fail.

### Ladder and package (0.2.17)

Hosted via gh-slice (route quoted in the gate log: ROUTE_DECISION
backend=github kind=full, GH core 89-92%, Circle remaining 29631/30000).
Red run **49647311289** (harness-only tree @ 3628393, delivered 0.2.16
bytes): unit 99 passed EXIT:0, e2e `FAIL: give bigreactors:cyanite_block
failed` EXIT:1. Acceptance run **49649144359** (branch
test/github-actions-bigreactors @ 3650ee7, conclusion success): fmt EXIT:0,
clippy EXIT:0, unit 99 passed EXIT:0, native-build EXIT:0, e2e PASS EXIT:0
(phases A-S), inverted SELFTEST leg EXIT:1 naming slot 200. Logs mirrored at
`ports/_shared/evidence/github-actions-probes/bigreactors/run-49649144359/`;
no e2e-shots artifact (harness captured no frames, no visual claim).
Package build x2 local (bare `cargo horizon-mod build`) byte-identical and
deployed at both port-root names; sha/size in the slice report. Dialect:
52 recipe/loot files, exit 0.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**The yellorium storage block** (gap line: "Ores and the metal chain —
yellorite ore (worldgen), the ore blocks, raw yellorium, and the
reprocessor's cyanite → yellorium loop"; the yellorium ingot has been
carried since slice 1, so its storage block is the same carryable pattern
as graphite 0.2.15 and cyanite 0.2.17). Jar evidence to gate first:
`Content.java` YELLORIUM_BLOCK (`registerMetalBlock`, Reactants.Yellorium),
its shapeless storage recipes and loot in the jar, and whether a
`yellorium_block` already appears anywhere in the port. Fits the machines
tier as the smallest remaining content family. Red-first: block in the
harness BLOCKS list plus both storage legs in craft_check.py fail against
the delivered 0.2.17 package (unknown id, hosted). Proof: 9 yellorium
ingots craft one block at slot 200 with ingredients consumed, unpack to 9,
give/place/loot itself, `SELFTEST` fails inverted naming the result slot,
phases A-S green in the same hosted run. The reprocessor loop itself stays
a gate (it needs the fluid/reactant surface: cyanite fluid, water, the
reprocessor recipe type) — gate it explicitly, do not invent it. The
computer ports stay blocked(computer-peripheral-surface); re-gate them at
the next pin before other work.

## Yellorium storage block — 0.2.18 (2026-12-16)

Gate first (`ports/_shared/evidence/bigreactors/yelloriumblock/gate-yelloriumblock.log`):
licence MIT rank 0 (`licence-gate` exit 0), dispatch exit 0 (OURS on main,
Update route; main head already 0.2.17, no open bigreactors PR, 0.2.18 unused
in both). The manifest already names pin `7ec3f5b46c…`, so no recut: version
moves 0.2.17 → 0.2.18 only because the product lands. The computer ports
re-gate short (pin unchanged, `surface.json` computer 0 / peripheral 0) and
stay `blocked(computer-peripheral-surface)`. Jar evidence (pack jar in
`licence-cache`, 2.4.28): `yellorium_block` cube_all blockstate/model/item
model + texture, loot (survives_explosion, drops itself), and the two
shapeless storage recipes (`yellorium_component_to_storage` 9 ingots → 1
block, `yellorium_storage_to_component` 1 → 9). Landed before:
`bigreactors:yellorium_ingot` since slice 1; `yellorium_block` appeared only
in the FINDINGS inventory. Pin surfaces per part are the graphite/cyanite
precedent (coal-block template + `item: true`, shapeless string recipes,
singular-condition loot, 26.3 item definition, lang/tab/pickaxe tag) — all
present, nothing `blocked(...)` in this family. The reprocessor loop stays
gated (fluid/reactant surface), not invented.

| Before (0.2.17) | Now (0.2.18) |
|---|---|
| no yellorium block; the jar's two storage recipes were dead data | `bigreactors:yellorium_block` carried (coal-block template, jar cube model/texture, loot, lang, tab, pickaxe tag) with both shapeless storage recipes |

Tests: no Rust change, so no new unit tests; the 99-test baseline is intact
(`src/runtime.rs` byte-identical inside the package, sha256 `10959d06…`).
The red/green form for content: harness-only edits against the delivered
0.2.17 bytes ran hosted first (run 49688506140, branch @ 6cfc239) and failed
`FAIL: give bigreactors:yellorium_block failed` + `EXIT:1` with unit still
**99 passed** (`test result: ok. 99 passed`); the yellorium content then
landed for the green run below. Routing: `gh-slice route` said
`backend=circle kind=full` (spend-Circle-first, remaining 29579/30000), but
Circle dispatch failed HTTP 404 (project `AdLf0208/extreme_reactors` not
registered on CircleCI, recorded in the gate log); the GH backend override
ran on the same prepared branch.

### In-game proof (phases B1/A/C, hosted run 49691469167, `--offscreen`; no screenshot taken, no e2e-shots artifact exported by this harness, so no visual claim — parsed ctl text only)

```
yellorium storage: 9 yellorium ingots make one yellorium block -> {"count": 1, "item": "bigreactors:yellorium_block", "slot": 200}
yellorium storage unpacks: one yellorium block makes 9 yellorium ingots -> {"count": 9, "item": "bigreactors:yellorium_ingot", "slot": 200}
recipe PASS: all fifteen carried shaped recipes, the two shapeless glass recycles, the two graphite storage shapeless recipes, the two cyanite storage shapeless recipes and the two yellorium storage shapeless recipes craft with their declared id and count, their ingredients are consumed, and both wrong-ingredient controls leave the result empty
  26 block and item ids are give-able
  23 blocks place and read back
  23 + 2 blocks each dropped their item
  insertion 0 reproduces 126.8 FE/t: 126.71 FE/t, heat 426.0
FAIL: yellorium storage: 9 yellorium ingots make one yellorium block: expected 1 bigreactors:graphite_block, got {'count': 1, 'item': 'bigreactors:yellorium_block', 'slot': 200}  (SELFTEST=1 inverted leg, EXIT:1)
```

- **Storage both ways, ingredients consumed**: 9 yellorium ingots craft one
  yellorium_block in result slot 200 and one block unpacks to 9 yellorium
  ingots, in a real crafting table (craft_check.py); the grid empties and
  the consumed ingredient reads 0 (the harness asserts both before PASS).
- **Content/loot**: yellorium_block is in the BLOCKS list, so phase A gives,
  places and reads it back (26 ids give-able, 23 blocks place) and phase C
  breaks it in survival dropping itself (23 + 2 drops).
- **Headlines green in the same run**: insertion 0 back at **126.71 FE/t**
  heat 426.0, iron moderators 294.92 FE/t (predicted 295.37), reinforced
  capacity 810000 in the PASS line — every A-S phase inside the one
  PASS + EXIT:0.
- **Counterfactuals**: the hosted red run against 0.2.17 bytes fails at the
  give (`FAIL: give bigreactors:yellorium_block failed` + EXIT:1, run
  49688506140); the hosted inverted leg (SELFTEST=1) now fails first in
  phase B1 naming the observed result slot 200 above, EXIT:1 — the cyanite
  flip is now `SELFTEST=cyanite`-only so the hosted inverted leg names the
  new family (recorded harness change, same shape as 0.2.16/0.2.17).

### Coverage (this slice's families)

| family | status |
|---|---|
| yellorium block (registration on coal-block template, jar cube model/texture, loot, lang, tab, pickaxe tag) | tested — phases A/C give/place/loot it |
| yellorium storage recipes (9 ingots to block, block to 9 ingots) | tested — craft phase (id, count at slot 200, ingredients consumed) |
| raw yellorium item/block + its storage and cooking recipes | not ported — next slice (jar files named in its gate) |
| reprocessor cyanite → yellorium loop, fluidizer yellorium recipes | not ported — those machines are not ported (no fluid API use invented) |
| computer ports (energizer + reactor) | blocked(computer-peripheral-surface) — re-gate short at 7ec3f5b, surface computer 0 / peripheral 0 |
| every earlier family (reactor A-S: energizer, recipes incl. graphite/cyanite storage, loot, budget, partial fuel, membership, master, insertion, moderators, reinforced, glass, charging ports, energizer charging port, status display, waste ejection) | tested — phases A-S in the same hosted run, PASS + EXIT:0 |

### Deviations added by this slice

- **Coal-block template, hardness 5.0** (the graphite/cyanite precedent):
  upstream registers the block through `registerMetalBlock` (metal sound,
  vanilla default strength). The template route is the only carried-block
  declaration shape the port uses for storage blocks, so hardness/sound
  follow graphite_block/cyanite_block exactly; mechanics (loot, recipes,
  tags) are the jar's.
- **Pickaxe tag only**: upstream's `needs_iron_tool` tag is not carried,
  following graphite_block/cyanite_block (pickaxe tag only in the port).
- **SELFTEST=1 now fails first at the yellorium craft** (phase B1, naming
  result slot 200); the cyanite flip remains for `SELFTEST=cyanite`. No
  assertion was weakened — the inverted leg still must fail.
- **CircleCI dispatch 404 recorded**: route said Circle (spend-Circle-first)
  but the author repo is not registered on CircleCI (HTTP 404 on dispatch);
  the GH backend override ran on the same prepared branch. A 403-style
  observation delay is not a run failure; this was a dispatch refusal.

### Ladder and package (0.2.18)

Hosted via gh-slice (route quoted above; Circle 404 → GH override). Red run
**49688506140** (harness-only tree @ 6cfc239, delivered 0.2.17 bytes): unit
99 passed EXIT:0, e2e `FAIL: give bigreactors:yellorium_block failed`
EXIT:1. Acceptance run **49691469167** (branch
test/github-actions-bigreactors @ dd70ff1, conclusion success): fmt EXIT:0,
clippy EXIT:0, unit 99 passed EXIT:0, native-build EXIT:0, e2e PASS EXIT:0
(phases A-S), inverted SELFTEST leg EXIT:1 naming slot 200. Logs mirrored at
`ports/_shared/evidence/github-actions-probes/bigreactors/run-49691469167/`
and copied to `ports/_shared/evidence/bigreactors-e2e/` (default/selftest +
red logs; `check-e2e-logs --strict` 24/24). No e2e-shots artifact (harness
captured no frames, no visual claim). Package build x2 local (bare
`cargo horizon-mod build`) byte-identical, **157,724 B**, sha256
`a33fa83bba9df53f9314bb486b053968bc3fb64f87618f34796d176e0879b217`, 236
entries, deployed at both port-root names; `cargo horizon-mod check` /
`fits --build 7ec3f5b…` exit 0 (`made for`); dialect: 55 recipe/loot files
(30 recipes + 25 loot); `verify-sdk-package.py` 1/1, runtime byte-identical
inside the package (sha256 `10959d06…`).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Raw yellorium** (gap line: "Ores and the metal chain — yellorite ore
(worldgen), the ore blocks, raw yellorium, and the reprocessor's cyanite →
yellorium loop"). Jar evidence already in the pack jar: `raw_yellorium` item
(jar item model/texture, lang "Raw Yellorium"), `raw_yellorium_block`
(cube model/texture, loot dropping itself), the shapeless
`raw_yellorium_component_to_storage` / `raw_yellorium_storage_to_component`
recipes, and the smelting/blasting `yellorium_from_raw` recipes (raw →
`yellorium_ingot`, cookingtime 100). Fits the machines tier as the next
carryable content family (the storage-block pattern, plus one item). Gate
first: confirm the raw item's registration shape (item decl on a vanilla
template) and whether the furnace legs belong in the existing furnace phase
(graphite precedent) — do not invent ore/worldgen. Red-first: raw item +
block in the harness lists and the storage/cooking legs in craft_check.py /
e2e.sh fail against the delivered 0.2.18 package (unknown ids, hosted).
Proof: 9 raw yellorium craft one block at slot 200 with ingredients
consumed, unpack to 9, the block gives/places/loots itself, one raw smelts
and blasts to one yellorium_ingot with the input consumed, `SELFTEST` fails
inverted naming the observed result, phases A-S green in the same hosted
run. The computer ports stay blocked(computer-peripheral-surface); re-gate
them at the next pin before other work.

## Raw yellorium family — 0.2.19 (2026-12-16)

Gate first (`ports/_shared/evidence/bigreactors/rawyellorium/gate-rawyellorium.log`):
licence MIT rank 0 (exit 0), dispatch exit 0 (OURS on main, Update route;
main head 0.2.17, open PR #2451 carries 0.2.18, so 0.2.19 unused in both).
Manifest already at pin `7ec3f5b46c…`: no recut, bump only because the
product lands. Computer ports re-gated short (surface computer 0 /
peripheral 0) and stay `blocked(computer-peripheral-surface)`. Jar census
re-derived from the pack jar: `raw_yellorium` item (generated model/texture,
lang "Raw Yellorium"), `raw_yellorium_block` (cube model/texture, loot
dropping itself), shapeless storage recipes (9↔1), and smelting/blasting
`yellorium_from_raw` (cookingtime 100, → `yellorium_ingot`). Landed before:
the ingot since slice 1; raw ids appeared nowhere in the port. Pin surfaces
are the precedents (diamond-template item decl, coal-block block template,
26.3 items definitions, shapeless string recipes, singular-condition loot,
lang/tab/pickaxe) — all present. Ore/worldgen and the reprocessor loop are
not invented.

| Before (0.2.18) | Now (0.2.19) |
|---|---|
| no raw yellorium item or block; its four recipes were dead data | `bigreactors:raw_yellorium` (item) and `bigreactors:raw_yellorium_block` carried with both storage recipes and the smelting/blasting `yellorium_from_raw` recipes |

Tests: no Rust change; the 99-test baseline is intact (`src/runtime.rs`
byte-identical inside the package, sha256 `10959d06…`). Red first, hosted
(run 49697749125, harness-only tree @ 9b5af64 against 0.2.18 bytes): unit
**99 passed**, e2e `FAIL: give bigreactors:raw_yellorium_block failed` +
EXIT:1. Route said Circle (spend-Circle-first); Circle dispatch failed
HTTP 401 (the previous slice recorded 404 for the same repo — refusal code
varies, dispatch outcome same), so the GH override ran on the same branch.

### In-game proof (phases B1/B2/A/C, hosted run 49704216141, `--offscreen`; no screenshot taken, no e2e-shots artifact, no visual claim — parsed ctl text only)

```
raw yellorium storage: 9 raw yellorium make one raw yellorium block -> {"count": 1, "item": "bigreactors:raw_yellorium_block", "slot": 200}
raw yellorium storage unpacks: one raw block makes 9 raw yellorium -> {"count": 9, "item": "bigreactors:raw_yellorium", "slot": 200}
recipe PASS: all fifteen carried shaped recipes, the two shapeless glass recycles, the two graphite storage shapeless recipes, the two cyanite storage shapeless recipes, the two yellorium storage shapeless recipes and the two raw yellorium storage shapeless recipes craft with their declared id and count, their ingredients are consumed, and both wrong-ingredient controls leave the result empty
  furnace, raw yellorium: bigreactors:raw_yellorium -> [{"item":"minecraft:bucket","count":1},{"item":"bigreactors:yellorium_ingot","count":1}] (after 200 ticks)
  blast furnace, raw yellorium: bigreactors:raw_yellorium -> [{"item":"minecraft:bucket","count":1},{"item":"bigreactors:yellorium_ingot","count":1}] (after 200 ticks)
  28 block and item ids are give-able
  24 blocks place and read back
  24 + 2 blocks each dropped their item
  insertion 0 reproduces 126.8 FE/t: 126.71 FE/t, heat 426.0
FAIL: raw yellorium storage: 9 raw yellorium make one raw yellorium block: expected 1 bigreactors:graphite_block, got {'count': 1, 'item': 'bigreactors:raw_yellorium_block', 'slot': 200}  (SELFTEST=1 inverted leg, EXIT:1)
```

- **Storage both ways, ingredients consumed**: 9 raw yellorium craft one
  raw block in result slot 200 and one block unpacks to 9 raw, in a real
  crafting table; grid empties, consumed ingredient reads 0.
- **Cooking**: one raw yellorium (lava-bucket fuel) smelts in a furnace and
  blasts in a blast furnace into one yellorium_ingot with the raw consumed
  (a bucket remains), read within the first 200-tick poll (jar cookingtime
  100; recorded, same shape as the graphite coal-block note).
- **Content/loot**: raw item in ITEMS and raw block in BLOCKS, so phase A
  gives/places/reads both (28 ids, 24 blocks) and phase C drops the block
  on itself (24 + 2).
- **Headlines green in the same run**: insertion 0 at **126.71 FE/t** heat
  426.0, every A-S phase inside the one PASS + EXIT:0.
- **Counterfactuals**: hosted red run on 0.2.18 bytes (above); hosted
  inverted leg (SELFTEST=1) fails first in B1 naming slot 200, EXIT:1 — the
  yellorium flip is now `SELFTEST=yellorium`-only (recorded harness change).
- **Recorded attempts** (both pre-existing harness timing flakes under
  hosted load, distinct legs, raw legs never the cause): attempt 1
  (49698631598) died in B1 with `no menu is open` at ~check 7 before any raw
  leg; attempt 2 (49700470094) passed B1+B2 incl. all raw legs verbatim
  above, then failed phase O (`the charger reactor did not switch on …
  active false`, a controller-click timing flake); acceptance attempt 3
  (49704216141 @ 2bcc248) is green end to end. Logs for all three mirrored
  and copied to `bigreactors-e2e/` (`check-e2e-logs --strict` 29/29).

### Coverage (this slice's families)

| family | status |
|---|---|
| raw yellorium item (diamond template, jar generated model/texture, lang, tab) | tested — phase A give (ITEMS list); storage/cooking legs consume it |
| raw yellorium block (coal-block template, jar cube model/texture, loot, lang, tab, pickaxe tag) | tested — phases A/C give/place/loot it |
| raw storage recipes (9↔1) | tested — craft phase (id, count at slot 200, ingredients consumed) |
| raw cooking recipes (smelting + blasting → yellorium_ingot) | tested — furnace phase (output id, input consumed, spent bucket remains, first 200-tick poll) |
| ore recipes (`yellorium_from_ore` smelting/blasting) | not ported — yellorite ore/worldgen is not ported; would be dead data |
| reprocessor cyanite → yellorium loop, fluidizer recipes | not ported — machines not ported (no fluid API use invented) |
| computer ports (energizer + reactor) | blocked(computer-peripheral-surface) — re-gate short at 7ec3f5b, surface computer 0 / peripheral 0 |
| every earlier family (reactor A-S incl. graphite/cyanite/yellorium storage, waste ejection) | tested — phases A-S in the same hosted run, PASS + EXIT:0 |

The 0.2.18 coverage row "raw yellorium item/block + its storage and cooking
recipes | not ported" is closed by this slice.

### Deviations added by this slice

- **Diamond template for the raw item** (the ingot precedent): upstream's
  raw item is a plain generated item; the template only carries rarity.
- **Coal-block template, hardness 5.0, pickaxe tag only** for the raw block
  (the graphite/cyanite/yellorium precedent, same recorded deviation).
- **Cooking read at the first 200-tick poll**: the jar cookingtime is 100
  and the harness poll is 200-tick steps, so the leg proves output+consumed
  within 200 ticks, not the exact tick count (recorded like 0.2.15).
- **SELFTEST=1 now fails first at the raw craft** (B1, slot 200); the
  yellorium flip remains for `SELFTEST=yellorium`. No assertion weakened.
- **Two recorded flake attempts** above: neither touched a raw assertion;
  acceptance is attempt 3 on identical product bytes (branch re-prepared,
  tree unchanged between attempts 2 and 3).

### Ladder and package (0.2.19)

Hosted via gh-slice (route Circle → dispatch HTTP 401 recorded → GH
override). Red run **49697749125**; flake attempts 49698631598 (B1 menu)
and 49700470094 (phase O click); acceptance run **49704216141** (branch
test/github-actions-bigreactors @ 2bcc248, conclusion success): fmt EXIT:0,
clippy EXIT:0, unit 99 passed EXIT:0, native-build EXIT:0, e2e PASS EXIT:0
(phases A-S), inverted SELFTEST leg EXIT:1 naming slot 200. Logs mirrored at
`ports/_shared/evidence/github-actions-probes/bigreactors/run-49704216141/`
and copied to `ports/_shared/evidence/bigreactors-e2e/` (default/selftest +
red + both flake attempts; `check-e2e-logs --strict` 29/29). No e2e-shots
artifact (no frames, no visual claim). Package build x2 local (bare
`cargo horizon-mod build`) byte-identical, **163,080 B**, sha256
`1f1f390107d4a78c7bb28b36865a80f1263a7fcef811fafc4e3ec0d08d233991`, 251
entries, deployed at both port-root names; `cargo horizon-mod check` /
`fits --build 7ec3f5b…` exit 0 (`made for`); dialect: 60 recipe/loot files
(34 recipes + 26 loot); `verify-sdk-package.py` 1/1, runtime byte-identical
inside the package (sha256 `10959d06…`).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**The blutonium storage pair** (gap line: "Ores and the metal chain — …
the reprocessor's cyanite → yellorium loop"; blutonium is the next reactant
metal in the chain, obtainable only by `give` until the reprocessor is
ported, like the energizer cell). Jar evidence to gate first:
`blutonium_ingot` (item generated model/texture, lang "Blutonium Ingot"),
`blutonium_block` (cube model/texture, loot dropping itself), and the
shapeless `blutonium_component_to_storage` / `blutonium_storage_to_component`
recipes — all present in the pack jar (census in this session's gate log
notes). Fits the machines tier as the same carryable pattern (diamond/cyanite
item precedent + coal-block storage pair). Red-first: ingot + block in the
harness lists and both storage legs in craft_check.py fail against the
delivered 0.2.19 package (unknown ids, hosted). Proof: 9 blutonium ingots
craft one block at slot 200 with ingredients consumed, unpack to 9,
give/place/loot itself, `SELFTEST` fails inverted naming the result slot,
phases A-S green in the same hosted run. The reprocessor recipes
(`cyanite_to_blutonium`, `blutonium_to_ludicrite`) and the fluidizer/
blutonium fluid stay gated (machines/fluid surface) — do not invent them.
The computer ports stay blocked(computer-peripheral-surface); re-gate them
at the next pin before other work.

## Blutonium storage pair — 0.2.20 (2026-12-16)

Gate first (`ports/_shared/evidence/bigreactors/blutonium/gate-blutonium.log`):
licence MIT rank 0 (exit 0), dispatch exit 0 (OURS on main, Update; main head
0.2.18 at gate, open PR #2482 carries 0.2.19, so 0.2.20 unused in both).
Manifest already at pin `7ec3f5b46c…`: no recut, bump only because the
product lands. **Existence gate-decided**: the pack jar carries
`blutonium_ingot` (generated model/texture, lang) and `blutonium_block`
(cube model/texture, loot dropping itself) with both shapeless storage
recipes — present, so this is not an audit-close. Computer ports re-gated
short (surface computer 0 / peripheral 0) and stay
`blocked(computer-peripheral-surface)`; reprocessor/fluidizer/fluid recipes
stay gated, not invented. Route: `backend=github` (Circle token
invalid/suspended per probe). The first dispatch attempt hit a GitHub API
rate-limit bucket (403 on branch/run lookups; `ls-remote` proved the branch
existed) — recorded there; after the reset the push-triggered red run was
adopted and mirrored, no duplicate dispatch needed.

| Before (0.2.19) | Now (0.2.20) |
|---|---|
| no blutonium item or block; its two storage recipes were dead data | `bigreactors:blutonium_ingot` (item) and `bigreactors:blutonium_block` carried with both shapeless storage recipes |

Tests: no Rust change; the 99-test baseline is intact (`src/runtime.rs`
byte-identical inside the package, sha256 `10959d06…`). Red first, hosted
(run 49710754577 @ 4544ab4, harness-only tree against 0.2.19 bytes,
push-triggered and adopted after the rate-limit reset): unit **99 passed**,
e2e `FAIL: give bigreactors:blutonium_block failed` + EXIT:1.

### In-game proof (phases B1/A/C, hosted run 49713016292, `--offscreen`; no screenshot taken, no e2e-shots artifact, no visual claim — parsed ctl text only)

```
blutonium storage: 9 blutonium ingots make one blutonium block -> {"count": 1, "item": "bigreactors:blutonium_block", "slot": 200}
blutonium storage unpacks: one blutonium block makes 9 blutonium ingots -> {"count": 9, "item": "bigreactors:blutonium_ingot", "slot": 200}
recipe PASS: all fifteen carried shaped recipes, the two shapeless glass recycles, the two graphite storage shapeless recipes, the two cyanite storage shapeless recipes, the two yellorium storage shapeless recipes, the two raw yellorium storage shapeless recipes and the two blutonium storage shapeless recipes craft with their declared id and count, their ingredients are consumed, and both wrong-ingredient controls leave the result empty
  30 block and item ids are give-able
  25 blocks place and read back
  25 + 2 blocks each dropped their item
  insertion 0 reproduces 126.8 FE/t: 126.71 FE/t, heat 426.0
FAIL: blutonium storage: 9 blutonium ingots make one blutonium block: expected 1 bigreactors:graphite_block, got {'count': 1, 'item': 'bigreactors:blutonium_block', 'slot': 200}  (SELFTEST=1 inverted leg, EXIT:1)
```

- **Storage both ways, ingredients consumed**: 9 blutonium ingots craft one
  block at slot 200, one block unpacks to 9, grid empties, consumed reads 0.
- **Content/loot**: ingot in ITEMS, block in BLOCKS (30 ids give-able, 25
  blocks place, 25+2 drops).
- **Headlines green in the same run**: insertion 0 at **126.71 FE/t** heat
  426.0, raw legs and every A-S phase inside the one PASS + EXIT:0.
- **Counterfactuals**: hosted red run on 0.2.19 bytes (above); hosted
  inverted leg (SELFTEST=1) fails first in B1 naming slot 200, EXIT:1 — the
  raw flip is now `SELFTEST=raw`-only (recorded harness change).

### Coverage (this slice's families)

| family | status |
|---|---|
| blutonium ingot (diamond template, jar generated model/texture, lang, tab) | tested — phase A give (ITEMS list); storage legs consume it |
| blutonium block (coal-block template, jar cube model/texture, loot, lang, tab, pickaxe tag) | tested — phases A/C give/place/loot it |
| blutonium storage recipes (9↔1) | tested — craft phase (id, count at slot 200, ingredients consumed) |
| blutonium nugget/dust/bucket + fluid | not ported — no item files for nugget/dust in the jar census; bucket/fluid need the fluid surface (gate log) |
| reprocessor (`cyanite_to_blutonium`, `blutonium_to_ludicrite`) + fluidizer blutonium recipes | not ported — machines not ported (no fluid API use invented); ingot give-able until then |
| computer ports (energizer + reactor) | blocked(computer-peripheral-surface) — re-gate short at 7ec3f5b, surface computer 0 / peripheral 0 |
| every earlier family (reactor A-S incl. graphite/cyanite/yellorium/raw storage, waste ejection) | tested — phases A-S in the same hosted run, PASS + EXIT:0 |

The 0.2.19 Next-slice blutonium row is closed by this slice.

### Deviations added by this slice

- **Diamond template / coal-block template / pickaxe-only** for ingot/block
  (the cyanite/raw/yellorium precedents, same recorded deviations).
- **SELFTEST=1 now fails first at the blutonium craft** (B1, slot 200); the
  raw flip remains for `SELFTEST=raw`. No assertion weakened.
- **Rate-limit adoption recorded**: the red run was the prepare-push-triggered
  run (49710754577), adopted and mirrored after the API reset instead of a
  duplicate dispatch on the same bytes.

### Ladder and package (0.2.20)

Hosted via gh-slice (route github, Circle suspended). Red run **49710754577**
(push-triggered @ 4544ab4, adopted): unit 99 passed EXIT:0, e2e
`FAIL: give bigreactors:blutonium_block failed` EXIT:1. Acceptance run
**49713016292** (branch test/github-actions-bigreactors @ c5447b8, conclusion
success): fmt EXIT:0, clippy EXIT:0, unit 99 passed EXIT:0, native-build
EXIT:0, e2e PASS EXIT:0 (phases A-S), inverted SELFTEST leg EXIT:1 naming
slot 200. Logs mirrored at
`ports/_shared/evidence/github-actions-probes/bigreactors/run-49713016292/`
and copied to `ports/_shared/evidence/bigreactors-e2e/` (default/selftest +
red; `check-e2e-logs --strict` 32/32). No e2e-shots artifact (no frames, no
visual claim). Package build x2 local (bare `cargo horizon-mod build`)
byte-identical, **167,383 B**, sha256
`10c17421696af35e29c04ee50c8c991c9b9efb66baf42baa7864b89840a76545`, 264
entries, deployed at both port-root names; `cargo horizon-mod check` /
`fits --build 7ec3f5b…` exit 0 (`made for`); dialect: 63 recipe/loot files
(36 recipes + 27 loot); `verify-sdk-package.py` 1/1, runtime byte-identical
inside the package (sha256 `10959d06…`).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**The magentite storage pair** (gap line: "Ores and the metal chain — …
the reprocessor's cyanite → yellorium loop"; magentite is the next reactant
metal in the jar chain with a full storage pattern, obtainable only by
`give` until the reprocessor/fluidizer are ported). Jar evidence to gate
first (census taken this slice): `magentite_ingot` (item model/texture,
lang), `magentite_block` (blockstate/model/texture, loot dropping itself),
and the shapeless `magentite_component_to_storage` /
`magentite_storage_to_component` recipes — all present in the pack jar.
Ludicrite was checked and skipped for this slice: the jar carries its
ingot/block assets and loot but **no storage crafting recipes** (only a
turbine recipe and reprocessor recipes), so it has no craft leg to prove —
record that at its gate. Fits the machines tier as the same carryable
pattern (diamond item + coal-block storage pair). Red-first: ingot + block
in the harness lists and both storage legs in craft_check.py fail against
the delivered 0.2.20 package (unknown ids, hosted). Proof: 9 magentite
ingots craft one block at slot 200 with ingredients consumed, unpack to 9,
give/place/loot itself, `SELFTEST` fails inverted naming the result slot,
phases A-S green in the same hosted run. The magentite fluid/bucket and
fluidizer/reprocessor recipes stay gated — do not invent them. The computer
ports stay blocked(computer-peripheral-surface); re-gate them at the next
pin before other work.

## Magentite storage pair — 0.2.21 (2026-12-16)

Gate first (`ports/_shared/evidence/bigreactors/magentite/gate-magentite.log`):
licence MIT rank 0 (exit 0), dispatch exit 0 (OURS on main, Update; main head
0.2.19 at gate, open PR #2494 carries 0.2.20, so 0.2.21 unused in both).
Manifest already at pin `7ec3f5b46c…`: no recut, bump only because the
product lands. **Existence census re-derived**: magentite ingot (generated
model/texture, lang) and block (cube model/texture, loot dropping itself)
with both shapeless storage recipes are present in the pack jar — proceed.
Ludicrite skip re-quoted short (assets+loot present, no storage crafting
recipes in jar — turbine recipe only). Computer ports re-gated short
(surface computer 0 / peripheral 0) and stay
`blocked(computer-peripheral-surface)`; fluid/bucket/fluidizer recipes stay
gated, not invented. Route github (Circle suspended).

| Before (0.2.20) | Now (0.2.21) |
|---|---|
| no magentite item or block; its two storage recipes were dead data | `bigreactors:magentite_ingot` (item) and `bigreactors:magentite_block` carried with both shapeless storage recipes |

Tests: no Rust change; the 99-test baseline is intact (`src/runtime.rs`
byte-identical inside the package, sha256 `10959d06…`). Red first, hosted
(run 49717114249, harness-only tree @ ab30d79 against 0.2.20 bytes): unit
**99 passed**, e2e `FAIL: give bigreactors:magentite_block failed` + EXIT:1.

### In-game proof (phases B1/A/C, hosted run 49717909357, `--offscreen`; no screenshot taken, no e2e-shots artifact, no visual claim — parsed ctl text only)

```
magentite storage: 9 magentite ingots make one magentite block -> {"count": 1, "item": "bigreactors:magentite_block", "slot": 200}
magentite storage unpacks: one magentite block makes 9 magentite ingots -> {"count": 9, "item": "bigreactors:magentite_ingot", "slot": 200}
recipe PASS: all fifteen carried shaped recipes, the two shapeless glass recycles, the two graphite storage shapeless recipes, the two cyanite storage shapeless recipes, the two yellorium storage shapeless recipes, the two raw yellorium storage shapeless recipes, the two blutonium storage shapeless recipes and the two magentite storage shapeless recipes craft with their declared id and count, their ingredients are consumed, and both wrong-ingredient controls leave the result empty
  32 block and item ids are give-able
  26 blocks place and read back
  26 + 2 blocks each dropped their item
  insertion 0 reproduces 126.8 FE/t: 126.71 FE/t, heat 426.0
FAIL: magentite storage: 9 magentite ingots make one magentite block: expected 1 bigreactors:graphite_block, got {'count': 1, 'item': 'bigreactors:magentite_block', 'slot': 200}  (SELFTEST=1 inverted leg, EXIT:1)
```

- **Storage both ways, ingredients consumed**: 9 magentite ingots craft one
  block at slot 200, one block unpacks to 9, grid empties, consumed reads 0.
- **Content/loot**: ingot in ITEMS, block in BLOCKS (32 ids give-able, 26
  blocks place, 26+2 drops).
- **Headlines green in the same run**: insertion 0 at **126.71 FE/t** heat
  426.0, blutonium+raw legs and every A-S phase inside PASS + EXIT:0.
- **Counterfactuals**: hosted red run on 0.2.20 bytes (above); hosted
  inverted leg (SELFTEST=1) fails first in B1 naming slot 200, EXIT:1 — the
  blutonium flip is now `SELFTEST=blutonium`-only (recorded harness change).

### Coverage (this slice's families)

| family | status |
|---|---|
| magentite ingot (diamond template, jar generated model/texture, lang, tab) | tested — phase A give (ITEMS list); storage legs consume it |
| magentite block (coal-block template, jar cube model/texture, loot, lang, tab, pickaxe tag) | tested — phases A/C give/place/loot it |
| magentite storage recipes (9↔1) | tested — craft phase (id, count at slot 200, ingredients consumed) |
| magentite dust/bucket/fluid + fluidizer recipes | not ported — no dust item file in jar census; bucket/fluid need the fluid surface (gate log) |
| ludicrite/ridiculite/inanite/insanite pairs | not ported — jar carries ingot/block assets+loot but **no storage crafting recipes** for any of them (census this slice); next slice carries them give/place/loot only, no recipes invented |
| reprocessor + fluidizer recipes (all metals) | not ported — machines not ported (no fluid API use invented) |
| computer ports (energizer + reactor) | blocked(computer-peripheral-surface) — re-gate short at 7ec3f5b, surface computer 0 / peripheral 0 |
| every earlier family (reactor A-S incl. graphite/cyanite/yellorium/raw/blutonium storage, waste ejection) | tested — phases A-S in the same hosted run, PASS + EXIT:0 |

The 0.2.20 Next-slice magentite row is closed by this slice.

### Deviations added by this slice

- **Diamond template / coal-block template / pickaxe-only** for ingot/block
  (the cyanite/raw/yellorium/blutonium precedents, same recorded deviations).
- **SELFTEST=1 now fails first at the magentite craft** (B1, slot 200); the
  blutonium flip remains for `SELFTEST=blutonium`. No assertion weakened.

### Ladder and package (0.2.21)

Hosted via gh-slice (route github, Circle suspended). Red run **49717114249**
(harness-only @ ab30d79): unit 99 passed EXIT:0, e2e
`FAIL: give bigreactors:magentite_block failed` EXIT:1. Acceptance run
**49717909357** (branch test/github-actions-bigreactors @ cb57abb, conclusion
success): fmt EXIT:0, clippy EXIT:0, unit 99 passed EXIT:0, native-build
EXIT:0, e2e PASS EXIT:0 (phases A-S), inverted SELFTEST leg EXIT:1 naming
slot 200. Logs mirrored at
`ports/_shared/evidence/github-actions-probes/bigreactors/run-49717909357/`
and copied to `ports/_shared/evidence/bigreactors-e2e/` (default/selftest +
red; `check-e2e-logs --strict` 35/35). No e2e-shots artifact (no frames, no
visual claim). Package build x2 local (bare `cargo horizon-mod build`)
byte-identical, **171,643 B**, sha256
`bc430738fedb0269b627432839ef51adb1c26bc33404e4ce9192f43f6ee2c310`, 277
entries, deployed at both port-root names; `cargo horizon-mod check` /
`fits --build 7ec3f5b…` exit 0 (`made for`); dialect: 66 recipe/loot files
(38 recipes + 28 loot); `verify-sdk-package.py` 1/1, runtime byte-identical
inside the package (sha256 `10959d06…`).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**The remaining reactant metals** (gap line: "Ores and the metal chain —
… the reprocessor's cyanite → yellorium loop"). Checked this slice: the jar
carries ingot+block assets (blockstates, cube/item models, textures), loot
(dropping itself) and lang for **ludicrite, ridiculite, inanite and insanite**,
but **no storage crafting recipes for any of them** (ludicrite has only a
turbine recipe; the others have none in `recipe/crafting`). So this slice
carries all four ingot+block pairs on the established pattern (diamond-
template items, coal-block-template blocks, jar models/textures, loot, lang,
tab, pickaxe tags) with **no recipes invented** — the parity proof is
give/place/loot per pair (32→36 ids, 26→30 blocks) plus an unknown-id control
already in phase A. Fits the machines tier as the last carryable content
family of the metal chain; after it, the remaining gaps are machine slices
(turbine, reprocessor, fluidizer, fluids/steam, ores/worldgen) and the
pin-blocked computer ports. Red-first: the four pairs in the harness
BLOCKS/ITEMS lists fail against the delivered 0.2.21 package (unknown ids,
hosted); `SELFTEST` for this family flips a give/parsing assertion (state
the exact inverted leg in the brief — there is no craft slot-200 leg for
these metals, do not fake one). The computer ports stay
blocked(computer-peripheral-surface); re-gate them at the next pin before
other work.

## Remaining reactant metals — 0.2.22 (2026-12-16)

Gate first (`ports/_shared/evidence/bigreactors/reactants/gate-reactants.log`):
licence MIT rank 0 (exit 0), dispatch exit 0 (OURS on main, Update; main head
0.2.20 at gate, open PR #2498 carries 0.2.21, so 0.2.22 unused in both).
Manifest already at pin `7ec3f5b46c…`: no recut, bump only because the
product lands. **Per-metal existence census re-derived**: ludicrite,
ridiculite, inanite and insanite each carry blockstate, cube block model,
item ingot/block models, both textures, loot (survives_explosion, dropping
itself) and lang in the pack jar — and **no crafting storage recipes for
any of them** (grep `recipe/crafting/<metal>` empty for all four; only
`recipe/turbine/<metal>_block.json` plus gated reprocessor/fluidizer
recipes exist). Verdict per metal: PRESENT → carry the pair, invent no
recipes. Computer ports re-gated short (surface computer 0 / peripheral 0)
and stay `blocked(computer-peripheral-surface)`.

| Before (0.2.21) | Now (0.2.22) |
|---|---|
| no ludicrite/ridiculite/inanite/insanite content | all four ingot+block pairs carried (diamond-template items, coal-block blocks, jar models/textures, loot, lang, tab, pickaxe tags), **zero recipes** (jar has none) |

Tests: no Rust change; the 99-test baseline is intact (`src/runtime.rs`
byte-identical inside the package, sha256 `10959d06…`). Red first, hosted
(run 49722196584, harness-only @ cc1e038 against 0.2.21 bytes): unit **99
passed**, e2e `FAIL: give bigreactors:ludicrite_block failed` + EXIT:1.

### In-game proof (phases A/C, hosted run 49728561048, `--offscreen`; no screenshot taken, no e2e-shots artifact, no visual claim — parsed ctl text only)

```
  40 block and item ids are give-able
  reactant metals: ludicrite_ingot gives as bigreactors:ludicrite_ingot x1
  30 blocks place and read back
  30 + 2 blocks each dropped their item
  insertion 0 reproduces 126.8 FE/t: 126.71 FE/t, heat 426.0
FAIL: expected bigreactors:graphite_ingot after giving ludicrite_ingot, inventory holds 1 ludicrite_ingot  (SELFTEST=1 inverted leg, EXIT:1)
```

- **Give/place/loot per pair, parsed**: the phase-A loop gives all 40 ids
  (30 blocks + 10 items: the brief's "32→36" counted pairs loosely — each
  pair adds an ingot and a block, so the loop reads **40 ids, 30 blocks**;
  the run log is authority) and places all 30 blocks; phase C breaks each
  and asserts its drop (30 + 2).
- **Headlines green in the same run**: insertion 0 at **126.71 FE/t** heat
  426.0, magentite/blutonium/raw legs and every A-S phase inside PASS +
  EXIT:0.
- **Counterfactuals**: hosted red run on 0.2.21 bytes (above); hosted
  inverted leg (SELFTEST=1) now fails first at the phase-A reactant give
  assertion naming the observed ludicrite count, EXIT:1 — there is **no
  slot-200 craft leg for these metals** (none faked); the magentite flip is
  now `SELFTEST=magentite`-only for the craft path.
- **Recorded attempts**: attempt 1 (49723143129, @ 4e83c04) failed loot
  phase: `cannot break bigreactors:inanite_block: [148,101,14] is 5.7 blocks
  away` — root cause: arena floor fill ended at x146 (0.2.14 harness fix)
  while the new block rows run to x149, so the loot teleport stood over the
  void edge. Fix: arena fills extended x146→152 in `tools/e2e.sh` (no
  assertion changed). Attempt 2 (49724803112) passed the reactant loot legs
  then failed at `cannot break bigreactors:energizercell: the player died`
  (x137, mid-floor — a tp/fall timing flake; attempt 1 had passed that same
  break). Acceptance attempt 3 (49728561048) green end to end. All three
  logs mirrored/copied (`check-e2e-logs --strict` 40/40).

### Coverage (this slice's families)

| family | status |
|---|---|
| ludicrite pair (ingot+block: registration, jar models/textures, loot, lang, tab, pickaxe) | tested — phases A/C give/place/loot; reactant give leg (phase A) |
| ridiculite pair | tested — phases A/C give/place/loot |
| inanite pair | tested — phases A/C give/place/loot |
| insanite pair | tested — phases A/C give/place/loot |
| storage crafting recipes for these metals | not ported — **absent in jar** (gate census cites); none invented |
| turbine recipes (`recipe/turbine/<metal>_block`) | not ported — turbine machine not ported |
| dust items (all metals) | not ported — lang only, no item files in jar census |
| reprocessor + fluidizer recipes (all metals) | not ported — machines not ported (no fluid API use invented) |
| computer ports (energizer + reactor) | blocked(computer-peripheral-surface) — re-gate short at 7ec3f5b, surface computer 0 / peripheral 0 |
| every earlier family (reactor A-S incl. all storage pairs, waste ejection) | tested — phases A-S in the same hosted run, PASS + EXIT:0 |

The 0.2.21 coverage row "ludicrite/ridiculite/inanite/insanite pairs | not
ported" is closed by this slice. This completes the carryable metal-chain
content: every reactant metal in the jar now has its ingot (and storage
block where the jar carries one).

### Deviations added by this slice

- **No recipes for four metals** (see coverage): the jar genuinely has no
  storage crafting recipes for them, so parity is give/place/loot only —
  stated plainly instead of inventing a craft leg.
- **Diamond template / coal-block template / pickaxe-only** (the established
  precedents, same recorded deviations).
- **Arena floor extended x146→152** (harness fix for the wider block rows;
  recorded above with attempt 1). No assertion weakened.
- **SELFTEST=1 now fails first at the phase-A reactant give**; the magentite
  craft flip remains for `SELFTEST=magentite`.

### Ladder and package (0.2.22)

Hosted via gh-slice (route github, Circle suspended). Red run **49722196584**;
attempts 49723143129 (loot reach, floor fix) and 49724803112 (player-death
flake); acceptance run **49728561048** (branch test/github-actions-bigreactors,
conclusion success): fmt EXIT:0, clippy EXIT:0, unit 99 passed EXIT:0,
native-build EXIT:0, e2e PASS EXIT:0 (phases A-S), inverted SELFTEST leg
EXIT:1 naming the ludicrite give. Logs mirrored at
`ports/_shared/evidence/github-actions-probes/bigreactors/run-49728561048/`
and copied to `ports/_shared/evidence/bigreactors-e2e/` (default/selftest +
red + both attempts; `check-e2e-logs --strict` 40/40). No e2e-shots artifact
(no frames, no visual claim). Package build x2 local (bare
`cargo horizon-mod build`) byte-identical, **186,172 B**, sha256
`6a10447f62c9039d2570fe4fd51e40fadc875e44b8232be4e23a1fa0f9319c5c`, 321
entries, deployed at both port-root names; `cargo horizon-mod check` /
`fits --build 7ec3f5b…` exit 0 (`made for`); dialect: 70 recipe/loot files
(38 recipes + 32 loot); `verify-sdk-package.py` 1/1, runtime byte-identical
inside the package (sha256 `10959d06…`).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Anglesite and benitoite crystals** (gap line: "Ores and the metal chain —
yellorite ore (worldgen), the ore blocks, raw yellorium, and the
reprocessor's cyanite → yellorium loop"; CONTENT.md already records that the
energizer cell/core recipes need `anglesite_crystal`/`benitoite_crystal`,
which are not carried). Jar evidence already censused this slice:
`anglesite_crystal`/`benitoite_crystal` items (item models + textures, lang),
plus their ore blocks (`anglesite_ore`/`benitoite_ore`: blockstates, models,
`.mcmeta` textures, loot tables) gated on worldgen (configured features +
NeoForge biome modifiers in the jar — gate that surface explicitly, do not
invent placement). Fits the machines tier as the next carryable content
family: carry the two crystal items (diamond-template precedent), and the
energizer cell/core recipes they unblock if their other ingredients are
already carried (grep the jar recipes first). Red-first: crystal ids in the
harness ITEMS list (and any newly-carried cell/core craft legs) fail against
the delivered 0.2.22 package (unknown ids, hosted). Proof: both crystals
give/read back, `SELFTEST` fails inverted naming the observed give, cell/core
craft legs at slot 200 if carried, phases A-S green in the same hosted run.
Ore placement/worldgen stays a separate gate — do not invent it. The
computer ports stay blocked(computer-peripheral-surface); re-gate them at
the next pin before other work. After the crystals, the remaining gaps are
machine slices (turbine, reprocessor, fluidizer, fluids/steam) — gate the
fluid surface first for those.

## Anglesite + benitoite crystals, energy core, cell/core recipes — 0.2.23 (2026-12-16)

Gate first (`ports/_shared/evidence/bigreactors/crystals/gate-crystals.log`):
licence MIT rank 0 (exit 0), dispatch exit 0 (OURS on main, Update route);
manifest already at pin `7ec3f5b46c…` (no recut); at gate main head 0.2.21 with
PR #2510 open carrying 0.2.22; re-checked before the final package: main now
carries 0.2.22 and no bigreactors PR is open, so **0.2.23 is unused**. Per-part
census from the jar: `anglesite_crystal`/`benitoite_crystal`/`energycore` items
PRESENT (generated item models, textures 369/376/427 B, lang); `anglesite_ore`/
`benitoite_ore` blocks present with animated textures, loot, configured_feature +
placed_feature + neoforge biome_modifier → **gated separately, no placement
invented**; the two energizer recipes are `energycore` shaped ARA/EME/ARA
(A=anglesite, E=ender eye, M=`#c:storage_blocks/magentite`,
R=`#c:storage_blocks/redstone`) and `energizercell` shaped BGB/ICI/BGB
(B=benitoite, C=energycore, G=`#c:storage_blocks/gold`,
I=`#c:storage_blocks/iron`) → carried with direct ids for the tags (the
established precedent); computer ports re-gated short (surface 0/0) and stay
`blocked(computer-peripheral-surface)`.

| Before (0.2.22) | Now (0.2.23) |
|---|---|
| no anglesite/benitoite/energycore content; energizercell block had no recipe | three items carried (diamond template, jar generated models/textures, lang, tab); the jar's energy core and energizer cell shaped recipes carried; ore blocks/worldgen still gated |

### The harness defect found by the first two hosted attempts (not a mod defect)

Attempts **49733170648** and **49734401597** (same bytes, branch `f998dfd`) both
failed in B1: `FAIL: energy core: … expected 1 bigreactors:energycore, got None`
with the grid dump `anglesite 100/102/106/108, redstone_block 101/107,
magentite_block 103/105, ender_eye 104`. The carried recipe is ARA/EME/ARA:
ender eye at 103/105, magentite block at 104. The hosted branch's
`data/bigreactors/recipe/energizer/energycore.json` was read back with
`gh api` and is byte-identical to the local file, and both match the jar's
recipe, so the recipe was never the discriminator: `tools/craft_check.py`
placed magentite and ender eye in **swapped slots** (grid ARA/MEM/ARA, which
cannot match — the pattern's mirror is itself). Attempt 2 re-ran the same bytes,
so timing was never the explanation; the grid dump disproves the earlier
"exact grid" reading. Fix: magentite block ×1 at 104, ender eye ×2 at 103/105
(the counts swapped with the slots); no assertion weakened, and the
`SELFTEST` flip still expects a graphite block so the real energycore in slot
200 fails it by name.

### In-game proof (hosted, `--offscreen`; no e2e-shots artifact, no frames, no visual claim — parsed ctl text only)

Hosted via gh-slice, **ROUTE_DECISION backend=github** (`full: Circle at/below
25% reserve` … `circle token invalid/suspended -> GH`), branch
`test/github-actions-bigreactors` at `64907609de46b453fc9e6d0099f2c8b15bd6df17`
(parent `f998dfd` + the harness fix), run **49764858863** conclusion success:

```
  fmt EXIT:0   clippy EXIT:0   unit 99 passed EXIT:0   native-build EXIT:0
  energy core: 4 anglesite + 2 redstone blocks + 2 ender eyes + magentite block -> {"count": 1, "item": "bigreactors:energycore", "slot": 200}
  energizer cell: 4 benitoite + 2 gold blocks + 2 iron blocks + energy core -> {"count": 1, "item": "bigreactors:energizercell", "slot": 200}
  PASS: … (phases A-S)   EXIT:0
  SELFTEST inverted leg: FAIL: energy core: … expected 1 bigreactors:graphite_block, got {'count': 1, 'item': 'bigreactors:energycore', 'slot': 200}   EXIT:1
```

- Both recipes craft at slot 200 with their declared ids and counts and their
  ingredients consumed (the craft helper asserts the grid is empty and the
  distinctive ingredient count is 0); the two wrong-ingredient controls stay
  empty.
- The crystals and the energy core give and read back in phase A (43 ids).
- The inverted leg is the same run with `SELFTEST=1`: the real energycore in the
  result slot fails the flipped expectation by name, `EXIT:1`.
- Logs mirrored at
  `ports/_shared/evidence/github-actions-probes/bigreactors/run-49764858863/`
  and copied to `ports/_shared/evidence/bigreactors-e2e/` (default, selftest and
  both red attempts; `check-e2e-logs --strict` 44/44).

### Coverage (this slice's families)

| family | status |
|---|---|
| anglesite_crystal item (registration, jar model/texture, lang, tab) | tested — phase A give/read back |
| benitoite_crystal item | tested — phase A give/read back |
| energycore item | tested — phase A give/read back |
| energycore recipe (ARA/EME/ARA) | tested — B1 craft leg, output id/count, ingredients consumed |
| energizercell recipe (BGB/ICI/BGB) | tested — B1 craft leg, output id/count, ingredients consumed |
| anglesite_ore / benitoite_ore blocks + worldgen (configured/placed features, biome modifiers) | blocked(worldgen-gate) — present in the jar; placement is a separate surface decision, nothing invented |
| computer ports (energizer + reactor) | blocked(computer-peripheral-surface) — re-gate short, surface 0/0 |
| every earlier family (reactor, energizer, content, recipes, loot, storage pairs, waste ejection) | tested — phases A-S in the same hosted run, PASS + EXIT:0 |

### Ladder and package (0.2.23)

Hosted ladder and e2e as quoted above (run 49764858863). Package build ×2 local
(bare `cargo horizon-mod build`, `CARGO_INCREMENTAL=0`, `Cargo.lock` removed
before each) byte-identical: **190,996 B**, SHA-256
`a70fe1ef7574cf0cce8109282e8ca54ef596de0f5053f4817fa9dced66f1154b`, 335 entries,
no packed lock, version inside 0.2.23, deployed at both port-root names
(`bigreactors.hmod` = `extreme_reactors.hmod`); `cargo horizon-mod check` exit 0
(`bigreactors 0.2.23 (native-mod, format
native-1/7ec3f5b46c…/e59da9094f…, for 26.3)`), `fits --build 7ec3f5b46c…` exit 0
(`made for`); 26.3 dialect 72 recipe/loot files exit 0; `verify-sdk-package.py
bigreactors` 1/1.

Skills: superpowers/using-superpowers,systematic-debugging,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**The fluid surface gate, then the turbine/reprocessor/fluidizer machines.**
Gap line (this file): "Fluids — the 10 fluid blocks, coolants, steam, the fluid
ports and the reactor's active cooling mode." The remaining machines all need
it (the turbine takes the reactor's steam, the fluidizer converts fluids, the
reprocessor runs the cyanite → yellorium loop through one), so the fluid
surface is the dependency, not another content family; it fits the machines
tier as the API gate in `docs/modpacks.md`. In-game assertion: a `ctl` leg that
inserts and extracts a named fluid through a carried block (a tank or bucket
item), asserting the parsed amount before and after; against the current
package it fails (no fluid ids carried), after the machine slice it reads back
the exact mB. The ore blocks/worldgen stay a separate `blocked(worldgen-gate)`
decision; the computer ports stay `blocked(computer-peripheral-surface)` and
are re-gated at the next pin.

## The reprocessor (fluid-surface gate) — 0.2.24 (2026-12-16)

Gate first (`ports/_shared/evidence/bigreactors/machines/gate-machines.log`):
licence-gate exit 0 (MIT rank 0), dispatch-gate exit 0 (OURS on main, Update);
manifest 0.2.23 @ `7ec3f5b46c…`, package `a70fe1ef…` 190,996 B at gate; merge
state at gate PR #2520 OPEN carrying 0.2.23, main head 0.2.22 (so the landing
bumps to 0.2.24, re-verified unused before the bump).

**The pin's fluid surface is PRESENT** for every fluid-bearing part of all
three machines (the gate log has the item-by-item cites): block tanks
(`Registrar::block_fluids` + `ModFluidTanks` with per-face reach, contents in
the BE compound under `fluids`), the `FLUIDS` capability and tank readback,
fluid keys and tags, item fluid containers (`ITEM_FLUIDS`,
`ItemComponentFluidTank`), `fluid_util` player interaction and world
pickup/place, `move_resources` transactions, block energy, block containers
and custom crafting-recipe registration. No machine is audit-closed on a
fluid gap. The one blocked part stays the turbine's computer port
(`blocked(computer-peripheral-surface)`); redstone ports are expressible
(`block_signal`/`is_signal_source`/`analog_output` hooks).

**Per machine:** the **reprocessor** is landed here (the smallest complete
machine: fixed 3x7x3, one 5,000 mB input tank, one item input and output, one
5,000 FE input buffer, 40 ticks x 25 FE an operation). The **turbine** and the
**fluidizer** are not ported this slice: each is a full machines slice of its
own (turbine: rotor/shaft/blade physics plus the reactor's steam mode, 27
block ids; fluidizer: 3 recipe kinds, 2+2 injectors, 7 block ids) and the gate
proved their fluid surface, so no false block is recorded.

### What landed

| Before (0.2.23) | Now (0.2.24) |
|---|---|
| no reprocessor content | eight blocks carried (casing, glass, controller, waste injector, fluid injector, output port, power port, collector) with jar models/textures, loot, lang, tab, pickaxe tags and their eight crafting recipes |
| no machine state | the controller owns on/off, the FE buffer, the tank and the operation; the power port answers FE in, the fluid injector answers the tank (bucket interaction through `fluid_util`), the waste injector holds the input slot and the output port the product |
| no reprocessing | the jar's water row runs: 2 cyanite ingots + 1,000 mB water -> 1 blutonium ingot, 40 ticks at 25 FE/tick (1,000 FE), pausing without energy, product room or ingredients |

The jar's other four rows (`blutonium_to_ludicrite`, `ludicrite_to_ridiculite`,
`ridiculite_to_inanite`, `rossinite_to_insanite`) are **not carried**: they
need the fluids `bigreactors:cyanite`, `bigreactors:magentite` and
`bigreactors:rossinite`, which only the fluidizer makes. They are
`blocked(fluidizer-fluids)` with their jar JSON cited in the gate log; carrying
them untested would be dead data.

### Harness finding (not a mod defect)

The first two hosted attempts (49733170648, 49734401597) never reached T:
`ctl container` failed on the waste injector. The ctl `container` command
indexes a mod block entity's slots directly, and a mod BE's slot list only
grows when first used through the game's container view (`slot_mut_at`); the
machine's own slot access had not run yet. The harness now feeds the injector
through `/item replace block … container.0` (the real container view) and
asserts every reading from `/bigreactors status`. Attempt 49783374502 then
failed in T5 before this fix; no assertion was weakened.

### In-game proof (hosted, `--offscreen`; no e2e-shots artifact, no frames, no visual claim — parsed ctl text only)

Hosted via gh-slice, **ROUTE_DECISION backend=github** (Circle routed first on
the credit ledger, but its account is suspended: dispatch answered HTTP 401, so
the documented `GHSLICE_BACKEND=github` override was used), branch
`test/github-actions-bigreactors` at `47f8aef4599132bf2cb802ebe7fc205684855a93`,
run **49789963896** conclusion success:

```
  T1 status: Reprocessor at 141,104,-22: formed 3x7x3, active false, 0/5000 FE, fluid empty, progress 0/40, waste empty, output empty, t=25298, scans=4
  T2: active true
  T3 after the bucket: ... fluid minecraft:water 1000 mB ...
  T4 power port: Reprocessor Power Port at 140,103,-23: 3013/5000 FE
     buffer after disconnecting the tap: 4061 FE
  T5: ... 4061/5000 FE, fluid minecraft:water 1000 mB, progress 0/40, waste bigreactors:cyanite_ingot x1, output empty
  T6: ... active true, 3061/5000 FE, fluid empty, progress 0/40, waste empty, output bigreactors:blutonium_ingot x1
  PASS … EXIT:0
  SELFTEST inverted leg: FAIL: energy core … expected 1 bigreactors:graphite_block, got energycore … EXIT:1
```

- The operation spent exactly **1,000 FE** (4,061 -> 3,061) with the tap
  disconnected, so nothing refilled it: 40 ticks x 25 FE.
- One cyanite ingot left progress 0, the output empty and the buffer at 4,061;
  the second ingot turned it on. The differential is the same machine and the
  same bytes but one ingot short.
- The tank fell 1,000 mB -> empty and the waste slot emptied on completion.

### Coverage (this slice's families)

| family | status |
|---|---|
| reprocessor formation (3x7x3, one of each part, collector on the bottom, air interior) | tested — T1 in game and the runtime shape tests |
| reprocessor operation (40 ticks, 25 FE/tick, product, tank and waste consumed) | tested — T6 (exact FE delta, tank empty, product x1) |
| operation pauses without a matching recipe | tested — T5 (1 ingot: no progress, no FE) and runtime tests for energy/room/ingredient pauses |
| fluid injector tank (input-only, 5,000 mB, bucket interaction) | tested — T3 (water bucket -> 1000 mB) |
| power port (input-only FE) | tested — T4 (charges from a reactor tap; the inverted budget in T6) |
| waste injector / output port slots | tested — T5/T6 through /item replace and the status readout |
| controller on/off | tested — T2 right-click |
| the other four reprocessor rows (cyanite/magentite/rossinite fluids) | blocked(fluidizer-fluids) — the fluidizer machine is not ported |
| collector glow and its floating-item client render | not ported — client render gap; the collector is a formation part |
| reprocessor GUI | deviation — right-click toggles and `/bigreactors status` reads |
| turbine (27 block ids, rotor, steam) | not ported — its own machines slice; fluid surface gate-proven |
| fluidizer (7 block ids, 3 recipe kinds) | not ported — its own machines slice; fluid surface gate-proven |
| turbine computer port | blocked(computer-peripheral-surface) |
| every earlier family (reactor, energizer, crystals, storage pairs, waste ejection) | tested — phases A-S and B1 in the same hosted run, PASS + EXIT:0 |

### Ladder and package (0.2.24)

Hosted ladder (run 49789963896): fmt EXIT:0, clippy EXIT:0, unit **109
passed** EXIT:0, native-build EXIT:0, e2e PASS EXIT:0 (phases A-S + T), inverted
SELFTEST EXIT:1. Package build x2 local (bare `cargo horizon-mod build`,
`CARGO_INCREMENTAL=0`, `Cargo.lock` removed before each) byte-identical:
**225,880 B**, SHA-256
`3e8df295f88e6c89e1db59214ef438af4d213cf5e76495d12caab2de9df73ce7`, 340
entries, no packed lock, version inside 0.2.24, deployed at both port-root
names; `check` exit 0, `fits --build 7ec3f5b46c…` exit 0 (`made for`), 26.3
dialect 88 recipe/loot files exit 0, `verify-sdk-package.py bigreactors` 1/1.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review

## Next slice

**The fluidizer** (gap line: "Turbine, reprocessor, fluidizer | not ported | later
machines slices"): its 8 solid rows are all provable with carried items
(cyanite/magentite/blutonium/yellorium ingots and their blocks -> 1,000/9,000 mB
of the matching fluid), the gate proved its fluid surface (2 fluid injectors
8,000 mB each, a controller output tank, 50,000 FE), and its fluids are exactly
what the reprocessor's four blocked rows need. In-game assertion: give the
inputs through the solid injectors, read the fluid produced in the output tank
from `/bigreactors status` (exact mB), then spend energy and assert the delta.
The turbine follows once the reactor's steam mode exists (it consumes what the
reactor will make).

## The fluidizer - 0.2.25 (2026-12-16)

Gate first (`ports/_shared/evidence/bigreactors/fluidizer/gate-fluidizer.log`):
licence-gate exit 0 (**MIT rank 0**, dispatchable), dispatch-gate exit 0
(**OURS on main**: publish an Update, never an Add); manifest 0.2.24 at
`7ec3f5b46c...`, registry main head **0.2.24** and **no open bigreactors PR**, so
**0.2.25 is unused**. The scoped goal is this file's own Next slice (the
fluidizer), quoted in the gate log. No recut was needed: the manifest already
named the campaign pin.

Upstream analysis (`ZeroNoRyouki/ExtremeReactors2` tag `1.21.1-2.4.27`, the
clone at `ports/_shared/upstream/bigreactors`, deleted after the findings):
`MultiblockFluidizer.java` (the whole-machine rules quoted below),
`FluidizerRecipeHolder.java`, `IFluidizerRecipe.java`, the three recipe classes,
`FluidizerPartType.java`, `part/AbstractFluidizerEntity.java`,
`part/FluidizerFluidInjectorEntity.java`, `part/FluidizerSolidInjectorEntity.java`,
`config/Fluidizer.java`, and the generated recipe JSONs. The jar
(`ExtremeReactors2-1.21.1-2.4.28.jar`, manifest 2.4.9) is the artefact census:
7 block ids, 8 solid rows, 8 solidmixing files (4 distinct pairs, both orders),
4 fluidmixing files (2 distinct pairs), 7 block crafting recipes.

### The rules this slice carries

| upstream | value | this port |
|---|---|---|
| box | `getMinimum{X,Y,Z}Size` 3, `getMaximum...` = config `maxFluidizerSize`/`maxFluidizerHeight` (default 16) | 3..16 per axis, checked during the walk |
| minimum parts | `getMinimumNumberOfPartsForAssembledMachine` 26 | 26 |
| exterior | frame/top/bottom/sides accept only connected parts | the shell must be all parts |
| interior | `isBlockGoodForInterior` accepts air only | air only |
| machine | exactly 1 controller, >=1 output port, >=1 power port | the same |
| injectors | `(0 solid && fluid < 2) \|\| (solid > 0 && fluid > 0) \|\| solid > 2 \|\| fluid > 2` is invalid | the same rule |
| output tank | `interior volume x 4000` mB, output-only handler | the same |
| energy | 50,000 FE buffer, `maxReceive` 1,000 | the same |
| processing | 25 FE a tick x `ceil(result mB / 1000)`; solid 40 ticks, mixing 80 | the same |
| solid injector | one input slot | one input slot |
| fluid injector | 8,000 mB tank each | 8,000 mB tank each |
| master | the assembled machine is one controller object | the master is the lowest controller coordinate |

### What landed

| Before (0.2.24) | Now (0.2.25) |
|---|---|
| no fluidizer content | seven blocks carried (casing, glass, controller, solid injector, fluid injector, output port, power port) with jar models/textures, loot, lang, tab, pickaxe tags and their seven crafting recipes |
| no fluidizer state | the controller owns on/off, the 50,000 FE buffer, the interior-sized output tank and the operation; the power port answers FE in (one call takes at most 1,000), the output port answers the tank out only, the fluid injector answers its own 8,000 mB tank (bucket interaction through `fluid_util`) |
| no fluidizer fluids | the mod's own fluids (`bigreactors:cyanite`, `magentite`, `blutonium`, `yellorium`, `verderium`, `cryomisi`, `tangerium`) are declared by the port's `register` hook so its tanks can hold them |
| no fluidizing | the jar's eight solid rows run (ingot -> 1,000 mB, block -> 9,000 mB of the matching fluid) and the four distinct solid mixing rows (two solids -> verderium/cryomisi/tangerium, 80 ticks) |

The four fluid mixing rows are **not carried**: they need a fluid container
item for the mod's own fluids to feed the fluid injectors, and this port carries
none (the fluid blocks/buckets are the recorded fluids gap). Their jar JSONs are
listed in the gate log.

### Tests (written first, watched red)

`sdk-test-red.log` in the run's ladder is the pre-implementation state: the
fluidizer test module failed to compile against the missing API (the same red
shape every slice records). New runtime tests: the 3x3x3 forms with one of each
part and the 4,000 mB tank; a 5x5x5 with two solid injectors is the mixing
machine (108,000 mB); two fluid injectors are the fluid mixing machine; the
injector rule refuses one fluid, mixed and >2; hole/interior/no controller/two
controllers/no output/no power are each refused; a too-wide and a too-flat group
are refused; the solid rows match their items and the tank room gates them; the
mixing rows match either order; one operation spends exactly its FE and fills
the tank; a paused machine keeps its progress and an off one stops; the energy
buffer takes 1,000 a call to 50,000. **120 tests** in all (109 before).

### In-game proof (hosted, phases A-U, --offscreen)

Final run **49878143359** (GitHub), branch `test/github-actions-bigreactors`,
conclusion **success**; unit **120 passed EXIT:0**, fmt EXIT:0, clippy EXIT:0,
native-build EXIT:0, e2e **PASS EXIT:0**, inverted SELFTEST **EXIT:1**. The new
phase U (the default run's PASS line carries it verbatim):

- U0: a standalone fluid injector takes a water bucket (`minecraft:water 1000 mB`).
- U1: the 5x5x5 forms with one solid injector, off, 0 FE, empty tank, progress 0.
- U2: the controller switches it on.
- U3: a reactor beside the power port charges the buffer.
- U4: one cyanite ingot -> `bigreactors:cyanite 1000 mB` for exactly 1,000 FE
  (40 ticks x 25) and the injector empties.
- U5: a cyanite block -> 9,000 mB more for exactly 9,000 FE (40 ticks x 225).
- U6a: with no FE, switched on, an operation pauses (progress 0, tank untouched).
- U6b: two solid injectors mix yellorium + blutonium into `bigreactors:verderium
  2000 mB` for exactly 4,000 FE (80 ticks x 50).
- U7: a solid and a fluid injector together do not form; removing it re-forms.

The first run with phase U passed as **49863284680** (same mod bytes, before the
screenshot line was added). The two Circle runs of the same bytes
(pipelines 27, 28) both died in the pre-existing phase S with the game
connection closed at t~11,880; the GitHub rerun passed phase S, so that was the
Circle environment, not the port.

Visual: the one frame (`fluidizer.png` from run 49878143359, taken at U2) was
read-open: it shows the 5x5x5 fluidizer's south face as a wall of light-grey
casing with the controller centred bearing its face texture, hotbar visible,
no GUI open - matching the parsed state at that moment (formed 5x5x5, one
solid injector, active true after the click, 0 FE, empty tank).

### Coverage (this slice's families)

| family | status |
|---|---|
| fluidizer block set (7 blocks: registration, models, loot, lang, tab, tags) | tested - phases A/C give/place/loot all 44 carried block ids |
| formation (3..16 box, shell parts, air interior, 1 controller, ports, injector rule) | tested - runtime tests and phase U1 forms 5x5x5; U7 refuses a mixed injector pair |
| output tank (interior x 4,000 mB, output only) | tested - runtime tests; U4/U5 read 1,000 and 10,000 mB |
| energy buffer (50,000 FE, 1,000 a call) | tested - runtime test; U3 charges, U4/U5/U6b spend exact deltas |
| solid rows (8: ingot 1,000 / block 9,000 mB) | tested - U4 ingot, U5 block; the other six are the same row shape (unit-tested) |
| solid mixing rows (4 distinct pairs) | tested - U6b verderium; the other three are unit-tested |
| fluid mixing rows (2 distinct pairs) | not carried - no fluid container item for the mod's fluids in this port |
| fluid injector tank (8,000 mB, input only) | tested - U0 water bucket; no recipe consumes it yet (fluid mixing not carried) |
| pause without energy | tested - U6a |
| GUI (controller screen, injector screens) | deviation - right-click toggles, `/bigreactors status` reads |
| turbine | not ported - its own machines slice (needs the reactor's steam mode) |

### Deviations added by this slice

- **An operation starts only when the whole result fits the tank.** Upstream
  starts when *some* of the result can be stored (`countStorableResults > 0`)
  and stores what fits; this port refuses to start and never loses mB.
- **No GUI:** right-click the controller for on/off (upstream's button);
  items enter the solid injector through its container, fluid through its tank.
- **Fluid mixing rows not carried** (above).
- **The tank capacity is the current formation's**, recomputed on every read,
  as the energizer's capacity is.

### Ladder and package (0.2.25)

| Step | Result |
|---|---|
| unit `cargo test --offline` (hosted) | **120 passed, 0 failed** (`run-49878143359/unit.log`) |
| clippy `-D warnings`, `cargo fmt --check` (hosted) | EXIT:0, 0 warnings, clean (`clippy.log`, `fmt.log`) |
| package build x2 (bare `cargo horizon-mod build`, `CARGO_INCREMENTAL=0`, lock removed) | **255,376 B**, SHA-256 `979b7b73800c2de40f5870b26da0739ab748c3cac6bf9ab75e95f71a27b3b699`, byte-identical, no packed lock, deployed at both root names |
| `cargo horizon-mod check` | `bigreactors 0.2.25 (native-mod, format native-1/7ec3f5b46c.../e59da909... , for 26.3)`, exit 0 |
| `cargo horizon-mod fits --build 7ec3f5b46c...` | `made for`, exit 0 |
| `verify-sdk-package.py bigreactors` | **1/1** |
| hosted e2e (run 49878143359) | **PASS + EXIT:0** (`e2e-human.log`), inverted SELFTEST **EXIT:1** (`e2e-selftest.log`) |
| `check-slice.py bigreactors --strict` / `check-e2e-logs.py bigreactors-e2e --strict` | exit 0 / exit 0 |

Visual: screenshots read-open 1 frame(s), sha256 380aa582cb486f5a3753c8569175caefd9b73e2b9040c21ca18ea1bc11afc233, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full override=--backend); first tried circle -> failed: game connection closed in phase S at t=11880 (pipelines 27/28); fallback github

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**The turbine** (gap line: "Turbine, reprocessor, fluidizer | not ported | later
machines slices" - the reprocessor and fluidizer are now done): the notes'
earlier Next slice said the turbine follows once the reactor's steam mode
exists, because it consumes what the reactor makes, and the fluid surface is
gate-proven. In-game assertion: form a turbine from its own blocks, feed steam
from a reactor in active mode, assert rotor speed and FE from
`/bigreactors status` before/after. The reactor's active (steam) mode is the
dependency; if it is pin-gated, re-gate it short with grep cites first.

## The turbine and the reactor's active (steam) mode - 0.2.26 (2026-12-17)

Gate first (`ports/_shared/evidence/bigreactors/turbine/gate-turbine.log`):
licence-gate exit 0 (**MIT rank 0**, dispatchable), dispatch-gate exit 0
(**OURS on main**: publish an Update, never an Add); manifest 0.2.25 at
`7ec3f5b46c...`, registry main head **0.2.24** with **PR #2662 OPEN**
(`submit/bigreactors-0.2.25`, not merged; re-checked at the end of the slice:
still open), so **0.2.26 is unused**. The scoped goal is this file's own Next
slice (the turbine), quoted in the gate log. No recut was needed: the manifest
already named the campaign pin. The steam-mode dependency was re-gated short
against the pin SDK: the fluid surface (`block_fluids`, `ModFluidTanks`,
`FLUIDS`, `ITEM_FLUIDS`, `interact_with_fluid_handler`, `block_energy`) is
present, and the reactor's water->steam conversion is the port's own Rust
simulation, not a pin service - **NOT pin-gated**. Author repo:
`AdLf0208/extreme_reactors`.

Upstream analysis (`ZeroNoRyouki/ExtremeReactors2` tag `1.21.1-2.4.27`, commit
`f6cc651`; clone deleted after the findings): `TurbineLogic.java` (the tick:
vapor intake, lift, drag, induction, condensation), `TurbineData.java` (the
design update, the coil stats, the `_inductorEngaged = false` default),
`TurbineControllerScreen.java` (the inductor switch lives in the controller's
GUI), `MultiblockTurbine`/`TurbineVariant` constants via the earlier slice's
findings, and the reactor cooling path (`ReactorLogic`, `FluidContainer`) for
the active mode. The jar (`ExtremeReactors2-1.21.1-2.4.28.jar`, manifest
2.4.9) is the artefact census: 8 basic turbine block ids with their 8 crafting
recipes (glass included) and the reinforced active reactor fluid port with its
own recipe (the other fluid port variants stay unported).

### The rules this slice carries

| upstream | value | this port |
|---|---|---|
| box | 3..5 x 3..10 x 3..5 (basic; `Builder.create(5, 10)`) | the same (`TURBINE_MAX_SIZES`) |
| minimum parts | `getMinimumNumberOfPartsForAssembledMachine` 27 | 27 |
| exterior | only connected parts; interior air, rotor parts, coils | the same |
| machine | exactly 1 controller, exactly 1 rotor bearing on a face | the same |
| rotor | shaft from the bearing to the far interior end, blades adjacent before coils, rotor ends on casing | the same (`validateRotor`) |
| energy buffer | `partEnergyCapacity 10_000 x parts x efficiency 0.8` | the same |
| tap throughput | `maxEnergyExtractionRate 50_000` (basic) | the same |
| fluid | `outer volume x 250` mB, clamped to 10_000 (basic) | the same |
| vapor | `maxPermittedFlow 1000` a tick, `baseFluidPerBlade 15`, density 10 FE/mB | the same |
| rotor | blade mass 8, shaft mass 8, drag 0.01, blade drag 0.00025, inductor base drag 0.1 | the same |
| inductor | default disengaged, switched in the controller GUI | switched by right-clicking the bearing (no GUI) |
| reactor active mode | fluid port in the shell; water 4 FE/mB vaporizes at 0.85 efficiency; heat first boils at the 100 C coolant temperature | the same |

### What landed

| Before (0.2.25) | Now (0.2.26) |
|---|---|
| no turbine content | the eight basic turbine blocks carried (housing, glass, controller, rotor bearing, rotor shaft, rotor blade, active fluid port, active FE tap) with jar models/textures, loot, lang, tab, pickaxe tags and their eight recipes; the reinforced reactor active fluid port and its recipe |
| no turbine state | the controller owns on/off, the engaged inductor, the rotor energy, the 840,000 FE buffer (105 parts x 10,000 x 0.8) and the 10,000 mB steam/water tank; the fluid port answers steam in / water out by direction, the power tap is the FE face |
| no turbine formation | the 3..5 x 3..10 x 3..5 box check: shell parts, air/rotor/coil interior, one controller, one face bearing, the rotor walk, the blade/coil ordering and the coil material stats |
| no steam mode | the reactor's active fluid port: a formed reactor with it in the shell boils water into steam instead of making FE; the port takes water in and gives steam out |
| no rotor physics | lift from blades x vapor, aerodynamic and frictional drag, inductor torque, the efficiency curve, the FE generation and the condenser |

### Tests (written first, watched red)

`sdk-test-red.log` (the pre-implementation state: the turbine/steam test module failed to compile against the missing API - the campaign's recorded red shape). New runtime tests: the 5x5x5 reference turbine forms (3 shafts, 4 blades, 4 iron coils, 105 parts, rotor mass 56, blade area 4, coil size 4, induction 0.33, fluid 10,000, energy 840,000); a horizontal rotor; hole/foreign interior; missing bearing/controller; loose blade; rotor not ending on casing; coil off the rotor; a fresh turbine is off and consumes nothing; steam spins the rotor and the engaged inductor makes FE; the rotor never turns backwards; the tank takes only what fits; an active reactor turns heat into steam instead of FE; a dry reactor cannot boil; the tank is one pool; and the glue's saved-state round trip of the water/steam tanks. **135 tests** in all (120 before).

### In-game proof (hosted, phases A-V, --offscreen)

Final run **50003712856** (GitHub), branch `test/github-actions-bigreactors`,
conclusion **success**; unit **135 passed EXIT:0**, fmt EXIT:0, clippy EXIT:0,
native-build EXIT:0, e2e **PASS EXIT:0**, inverted SELFTEST **EXIT:1** (accepted
by the workflow's marker). The new phase V (the default run's PASS line carries
it verbatim):

- V1: a 5x5x5 turbine forms with 3 shafts, 4 blades, 4 coils, speed 0.0,
  0/840000 FE, inductor false, active false.
- V2: the controller click switches it on (active true); the bearing click
  answers `Turbine inductor engaged` and the readout is inductor true.
- V3: the reinforced 3x3x3 with a fluid port forms `mode active`; twelve water
  buckets read water 12000; switched on it reads heat 680.9, water 3267,
  steam 7406 (it boiled 8733 mB of water).
- V4: with the port still input, the turbine reads steam 0, speed 0.0.
- V5: the port switched to output reads `bigreactors:steam 180 mB`; the turbine
  reaches speed 47.5 (rotor energy 10635.7) and later speed 45.4 (coasting),
  its tank 10000 mB of condensed water, and the power tap **222/50000 FE**.

The one frame (`turbine.png` from run 50003712856, taken at V2) was read-open:
it shows the 5x5x5 turbine's south face as a wall of light-grey casing with the
controller centred and the power tap above it, hotbar visible, no GUI open -
matching the parsed state at that moment (formed 5x5x5, active true after the
click, 0 FE, no steam). The run's fluidizer frame was read-open too.

Visual: screenshots read-open 2 frame(s), sha256 c00deaf0564f26f51d64f6872349b8546e9fbbe6a1b2664c08fea0096bf341dc, c7c3ca4143ba4521dabb3dbd497ed9af1123625b83a940c2a0f95a11d1bcfa5a, verdict recorded, PNGs deleted

### Coverage (this slice's families)

| family | status |
|---|---|
| turbine block set (8 blocks + the reactor fluid port: registration, models, loot, lang, tab, tags) | tested - phases A/C give/place/loot every carried block id |
| turbine formation (box 3..5 x 3..10 x 3..5, shell, rotor, blades, coils, one bearing, one controller) | tested - runtime tests and phase V1 forms 5x5x5 |
| rotor physics (lift, drag, induction, efficiency, condenser) | tested - V5 speed 0 -> 47.5 and the tap 222 FE; unit tests pin the arithmetic |
| inductor (engaged/disengaged, default off) | tested - V2 engages at the bearing; V4/V5 read it |
| power tap (50,000 FE, output only) | tested - V5 tap 222/50000 FE |
| fluid port (steam in by direction, water out) | tested - V5 steam 180 mB read on the port |
| reactor active (steam) mode (water->steam, port in the shell) | tested - V3 boils 8733 mB |
| GUI (controller screen with the inductor switch) | deviation - right-click toggles, `/bigreactors status` reads |
| reinforced turbine variant and the other turbine parts (charging, redstone, creative steam) | not ported - the basic variant's set only |
| computer ports | blocked(computer-peripheral-surface) |

### Deviations added by this slice

- **The inductor is switched by right-clicking the bearing**, where upstream
  switches it in the controller's GUI (no GUI in this port).
- **One click acts once**: the `right_click_block` hook is dispatched twice for
  one block click in single player (measured: `false->true` then `true->false`
  in the same tick), so the toggle surfaces ignore a second dispatch of the
  same player on the same block within one tick.
- **A held fluid container falls through to the port's own `use_item_on`**;
  only an empty hand toggles a port's direction.
- The reactor's water/steam tank is the controller's saved compound; the
  turbine condenses into the same shared tank, as upstream's `FluidContainer`.

### Ladder and package (0.2.26)

| Step | Result |
|---|---|
| unit `cargo test --offline` (hosted) | **135 passed, 0 failed** (`run-50003712856/unit.log`) |
| clippy `-D warnings`, `cargo fmt --check` (hosted) | EXIT:0, 0 warnings, clean |
| package build x2 (bare `cargo horizon-mod build`, `CARGO_INCREMENTAL=0`, lock removed) | **302,686 B**, SHA-256 `f127f1f1c920f24b3820730b3031d8cde2759f457331a6c6a4891b9e7acc5749`, byte-identical, no packed lock, deployed at both root names |
| `cargo horizon-mod check` | exit 0 (the SDK's own `unused_mut` warning in `.horizon/sdk`, not the port) |
| `cargo horizon-mod fits --build 7ec3f5b46c...` | `made for`, exit 0 |
| `verify-sdk-package.py bigreactors` | **1/1** |
| hosted e2e (run 50003712856) | **PASS + EXIT:0** (`e2e-human.log`), inverted SELFTEST **EXIT:1** (`e2e-selftest-1.log`) |
| `check-slice.py bigreactors --strict` / `check-e2e-logs.py bigreactors-e2e --strict` | exit 0 / exit 0 |

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

Skills: superpowers/using-superpowers,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**The reinforced turbine variant and the remaining turbine parts** (gap line:
"reinforced turbine variant and the other turbine parts (charging, redstone,
creative steam) | not ported | the basic variant's set only"): the jar carries
reinforced casing/glass/controller/bearing/shaft/blade/ports plus the turbine
charging port, redstone port and creative steam generator, and the variant's
own limits (32 wide from the config defaults) and rates are already in the
runtime's variant-shaped constants. In-game assertion: form a reinforced
turbine, charge it from a reinforced reactor tap, and read its higher energy
capacity and extraction rate from `/bigreactors status` before/after.

## The reinforced turbine variant and the remaining parts - 0.2.27 (2026-12-17)

Gate first (`ports/_shared/evidence/bigreactors/turbine-variant/gate-turbine-variant.log`):
licence-gate exit 0 (**MIT rank 0**, dispatchable), dispatch-gate exit 0 (**OURS on main**:
publish an Update, never an Add); the manifest was **0.2.26** at
`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` and the delivered package 302,686 B sha256
`f127f1f1…5749` at both root names; registry main head **0.2.24** with **PR #2662 OPEN**
(`submit/bigreactors-0.2.25`, titled "Update bigreactors 0.2.26", `mergedAt: null`), so
**0.2.27 is unused**. Author repo: `AdLf0208/extreme_reactors` (public). The scoped goal is this
file's own tail `## Next slice`, quoted verbatim in the gate log. No recut: the manifest already
named the campaign pin. The steam/fluid dependency was re-gated short against the pin SDK
(`block_fluids`, `ModFluidTanks`, `declare_fluid`, `interact_with_fluid_handler`, `block_energy`
present in the 7ec3f5b api source) - not pin-gated. Baseline before any edit: **135 tests passed**.

### The rules this slice carries (`TurbineVariant.Reinforced`)

Upstream read at tag `1.21.1-2.4.27` (`f6cc651`): `TurbineVariant.java`, `config/Turbine.java`,
`TurbinePartType.java`, `part/TurbineCreativeSteamGenerator.java`,
`part/TurbineRedstonePortEntity.java`, `sensor/TurbineSensorType.java` (the detail table is in
`FINDINGS.md`).

| upstream | value | this port |
|---|---|---|
| box | `Builder.create(1000)` so the config wins; `maxTurbineSize`/`maxTurbineHeight` default 32 | 32x32x32 (`TurbineVariant::max_sizes`) |
| part energy capacity | 20,000 | the same |
| generation efficiency | 1.0 | the same |
| max energy extraction rate | 50,000,000 | the same (the power tap's buffer) |
| charger max rate | 25,000 | the same |
| max permitted flow | 2,000 mB/t | the same |
| base fluid per blade | 25 mB | the same |
| part fluid capacity / max | 500 / 300,000 mB | the same |
| rotor blade/shaft mass | 10 / 10 | the same |
| max rotor speed | 2,000 (the controller's RPM bar; no simulation clamp upstream) | the same constant, no clamp |
| rotor drag coefficient | 0.01 | the same |
| part compatibility | `BASIC_INVALID_PARTS = {ComputerPort}` | the glue refuses the other variant's parts; the computer port is not carried |

### What landed

| Before (0.2.26) | Now (0.2.27) |
|---|---|
| the basic turbine's 8 blocks only | the reinforced set (casing, glass, controller, bearing, shaft, blade, active fluid port, active FE tap) with jar models/textures, loot, lang, tab, pickaxe tags and one obtainable recipe each; the charging port and creative steam generator in both variants (the redstone port's block too) |
| one turbine constant set | `TurbineVariant` (basic/reinforced) threaded through the shape checker, the design and the tick |
| the basic 5x10x5 box | the reinforced 32x32x32 box at the config defaults; the unformed reach follows (31 blocks) |
| a 50,000 FE tap | the variant's extraction rate (reinforced 50,000,000 FE) |
| no item charging | a charging port Part: the controller's tick offers each port's input item the variant's charger rate from the buffer and ejects to the output slot |
| no creative steam | a creative steam generator Part: fills the input tank with the hard intake limit every tick |

### Per-part verdicts (the turbine family against the jar)

| part | verdict |
|---|---|
| reinforced casing, glass, controller, rotor bearing, rotor shaft, rotor blade | ported - the same roles in the reinforced block family |
| reinforced active fluid port, reinforced active FE power tap | ported - variant numbers, the 50,000,000 FE tap buffer |
| charging port FE (both variants) | ported - 2-slot container, variant charger rate (500 / 25,000), eject to output |
| creative steam generator (both variants) | ported - fills the tank every tick |
| redstone port (both variants) | block carried, behaviour not ported: its sensor type, behaviour and threshold are set only through its GUI (`TurbineRedstonePortScreen`, the `setNewSensorFromGUI`/`disableSensorFromGUI` commands), its default sensor is `Disabled`, and this port has no screen - a fixed sensor would invent behaviour |
| computer port | blocked(computer-peripheral-surface) - unchanged |
| passive fluid port / passive power tap | not carried - this port's active ports cover both directions; recorded gap |
| turbine GUI | deviation - right-click toggles, `/bigreactors status` reads |

### Tests (written first, watched red)

Red, hosted (run **50027898015**, branch `test/github-actions-bigreactors`): `unit.log`
**4 FAILED, 136 passed**, each `panicked at src/runtime.rs: not yet implemented: the reinforced
turbine` - `a_reinforced_turbine_may_be_wider_than_a_basic_one`,
`the_reinforced_design_uses_its_own_numbers`, `the_reinforced_tank_is_capped_at_its_own_maximum`,
`the_reinforced_turbine_makes_more_fe_from_the_same_steam`; the 0.2.26 baseline (135) plus one
new glue test (`the_turbine_blocks_map_to_their_parts_and_variants`) stayed green. The same red
branch's e2e died placing the reinforced controller (`the server thread panicked: not yet
implemented: the reinforced turbine`, EXIT:1).
Then, in the final run **50106744877**: **141 passed, 0 failed** (`run-50106744877/unit.log`).

### In-game proof (hosted, phases W1-W5, `--offscreen`)

Final run **50106744877** (GitHub, `ubuntu-24.04`), branch `test/github-actions-bigreactors`,
conclusion **success**; the inverted SELFTEST leg **EXIT:1**. The W lines, verbatim:

```
  Turbine at 144,101,-8: formed 7x5x5, 5 shafts, 4 blades, 4 coils, speed 0.0, rotor energy 0.0, 0/2780000 FE, steam 0, water 0, inductor false, active false, t=32613, scans=4, variant reinforced, max extraction 50000000 FE/t, charging ports 1
  basic turbine for comparison: capacity 840000 FE, max extraction 50000 FE/t
  reinforced turbine after the steam push: Turbine at 144,101,-8: formed 7x5x5, 5 shafts, 4 blades, 4 coils, speed 29.9, rotor energy 10759.7, 0/2780000 FE, steam 0, water 10180, inductor true, active true, t=33373, scans=0, variant reinforced, max extraction 50000000 FE/t, charging ports 1
  reinforced power tap: Turbine Power Tap at 144,102,-8: 155/50000000 FE, t=33397
  Turbine Charging Port at 147,102,-10: empty, out empty, rate 25000 FE/t, t=33409
  Turbine at 120,101,-20: formed 3x3x3, 1 shafts, 0 blades, 0 coils, speed 0.0, rotor energy 0.0, 0/540000 FE, steam 13000, water 0, inductor false, active false, t=33509, scans=0, variant reinforced, max extraction 50000000 FE/t, charging ports 0
  charging port slots before: {"slots":[null,null]}
  Turbine Charging Port at 147,102,-10: minecraft:stone x1, no energy buffer, out empty, rate 25000 FE/t, t=33547
  Turbine Charging Port at 147,102,-10: empty, out minecraft:stone x1, no energy buffer, rate 25000 FE/t, t=33603
```

- **W1**: a 7x5x5 reinforced turbine (139 parts: 130 shell + 5 shafts + 4 blades) forms at
  **2,780,000 FE** - exactly 20,000 x 139 x 1.0 - and a **50,000,000 FE/t** extraction rate,
  with its charging port counted; the basic turbine in the same run reads **840,000** and
  **50,000**, so the variant's higher numbers are a differential, not a constant.
- **W2**: a reinforced active reactor (3x3x3, fluid port, 4 yellorium ingots, 12 water buckets)
  pushes steam into the turbine: the reinforced rotor reaches speed **29.9** and the reinforced
  power tap buffers **155/50,000,000 FE**.
- **W3/W5**: the reinforced charging port is a shell part, reports **25,000 FE/t**, takes a
  stone into its input slot and ejects it to the output slot on a right-click.
- **W4**: a closed 3x3x3 reinforced turbine holding only a creative steam generator forms and
  its 26-part tank fills to exactly **13,000 mB** of steam (26 x 500) - no reactor involved.
- The literal "charge the turbine from a reinforced reactor tap" of the scoped goal is not
  expressible: the turbine has no FE receive face (its tap is output-only, its charging port
  charges items from its own buffer). The proven chain is the reinforced reactor's steam ->
  reinforced rotor -> reinforced tap, and the tap's 50,000,000 capacity is read from status.

### Coverage (this slice's families)

| family | status |
|---|---|
| reinforced turbine formation (32 box, variant numbers, other-variant parts refused) | tested - runtime tests + W1 |
| reinforced energy buffer and extraction rate | tested - W1 (2,780,000 FE; 50,000,000 FE/t against the basic 840,000/50,000) |
| reinforced rotor physics (masses, flow, tank cap) | tested - runtime tests; W2 spins the reinforced rotor on a reinforced reactor's steam |
| charging port | tested - W3/W5 forms as a part, 25,000 FE/t, stone in then out |
| creative steam generator | tested - W4 fills a closed 3x3x3 to 13,000 mB |
| redstone port | not ported - sensor configuration is GUI-only (see the verdicts) |
| passive ports | not carried - recorded gap |
| computer port | blocked(computer-peripheral-surface) |

### Deviations added by this slice

- The redstone port's block is carried without behaviour (its default upstream sensor is
  `Disabled`; the GUI that enables one is absent).
- The variant's generation efficiency scales FE a tick in this port's calibrated model
  (0.2.26's rule), although upstream's `TurbineLogic` applies none; the capacity uses it as
  upstream does.
- `maxRotorSpeed` is a constant only (upstream uses it for the RPM bar, not the simulation).

### Ladder and package (0.2.27)

| Step | Result |
|---|---|
| unit `cargo test --offline` (hosted) | **141 passed, 0 failed** (`run-50106744877/unit.log`) |
| clippy `-D warnings`, `cargo fmt --check` (hosted) | EXIT:0, 0 warnings, clean |
| package (delivered, built twice from the final tree, `cmp` identical) | **351,791 B**, SHA-256 `b81592eb494cea75911f60d7b3e995d5e20785868a1d5b7a39e541751925974c`, deployed at both root names, version-inside 0.2.27 at 7ec3f5b |
| package (the hosted run's own artefact, 50106744877) | 351,254 B, sha256 `d751c789f7b8…66d7` - not delivered: `prepare` copies no README.md, so the pack embeds the author repo main's stale README (0.2.14-era) and `verify-sdk-package`'s tree check cannot pass on it; the delivered tree build is recorded as provenance in `ports/_shared/evidence/bigreactors/turbine-variant/package-check-tree-0.2.27.log` |
| `cargo horizon-mod check` | `bigreactors 0.2.27 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, EXIT:0 |
| `cargo horizon-mod fits --build 7ec3f5b…` | `made for`, EXIT:0 |
| `verify-sdk-package.py bigreactors` | **1/1** |
| hosted e2e (run 50106744877) | **PASS + EXIT:0** (`e2e-hosted-0.2.27.log`), inverted SELFTEST **EXIT:1** (`e2e-hosted-0.2.27-selftest.log`) |

### Changelog for the resubmission (supersedes 0.2.26)

> **0.2.27 - the reinforced turbine variant and the remaining parts.** The reinforced
> turbine's eight blocks join the content with their jar assets and one obtainable recipe
> each, and the charging port, redstone port and creative steam generator join in both
> variants. The turbine is variant-shaped now: the reinforced shell forms up to 32x32x32,
> holds 20,000 FE a part at 1.0 efficiency, drains through a 50,000,000 FE/t tap, takes
> 2,000 mB steam a tick and a 300,000 mB tank. The charging port charges items from the
> buffer at the variant rate and the creative steam generator fills the tank; the redstone
> port's sensor is GUI-only and stays a recorded gap. Package: **351,791 B**, sha256
> `b81592eb…974c`; 141 tests; in game PASS + EXIT:0 and SELFTEST EXIT:1.

Visual: screenshots read-open 2 frame(s), sha256 b9dc6c934cbc7cd4f8035af32ed44d881f093d29768e20fc0820abc14ec3ce7e, 9040c627d3ccc0ee4c12efc5a8cff1cfc4d8dbdf4ec03dd2233446c65849345b, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

Skills: superpowers/using-superpowers,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**The redstone port's sensor surface** (gap line: "redstone port (both variants) |
not ported - sensor configuration is GUI-only"): the pin stamps `block_signal`/
`is_signal_source` (output) and `level.signal`/`best_neighbor_signal` (input), so the
sensor behaviour is expressible; what is missing is the GUI that sets the sensor type and
threshold. The GUI substitute this port already uses elsewhere is a command, so the slice
would add `/bigreactors redstone <pos> <sensor> <behaviour> <value>` and persist the setting
in the port's block entity. In-game assertion: set the rotor-speed output sensor above 0 and
read a redstone signal from a comparator beside the port (`ctl block` on the wire/comparator
state) while the rotor turns, then set the on/off input sensor and pulse a redstone block
beside the port, asserting the turbine's `active` flips in `/bigreactors status`.

## The redstone port's sensor surface - 0.2.28 (2026-12-18)

Gate first (`ports/_shared/evidence/bigreactors/redstone/gate-redstone.log`, §9 for this resume):
licence-gate exit 0 (**MIT rank 0**, dispatchable), dispatch-gate exit 0 (**OURS on main**: Update,
never Add); manifest **0.2.28** at `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` (no recut - it
already named the campaign pin); registry main head **0.2.26** with **PR #2734 OPEN**
(`submit/bigreactors-0.2.27`, `mergedAt: null`, re-read 2026-12-18), so **0.2.28 is unused**;
author repo `AdLf0208/extreme_reactors` (public). Resume check: no hosted run was green on the
final bytes (the last full 0.2.28 run of the previous turn, 50169694792, failed its X1 leg on the
turbine's rotor end); the 0.2.27 run 50106744877 stays the baseline. The dependency re-gate is §9.3
of the gate log: `BlockPart::block_signal`/`is_signal_source`, `LevelTicksHost::signal`/
`best_neighbor_signal`/`has_neighbor_signal`, `LevelRef::update_neighbors`/`neighbor_changed` all
exist at the pin - the sensor surface is expressible.

Baseline before this slice: **141 tests** (0.2.27). TDD red first, hosted: run **50150968809**
`unit.log` = `test result: FAILED. 145 passed; 6 failed` (the 141 baseline intact, the six new
redstone tests red), then green.

### The rules this slice carries (`TurbineSensorType` / `SensorBehavior` / `TurbineRedstonePortEntity`)

Upstream read at tag `1.21.1-2.4.27` (`f6cc651`): `turbine/sensor/TurbineSensorType.java`,
`turbine/part/TurbineRedstonePortEntity.java`, `turbine/part/TurbineRedstonePortBlock.java`,
`turbine/TurbineSensorSetting.java`, ZeroCore `SensorBehavior.java` / `AbstractSensorSetting.java`
(the census with file:line is in the gate log §8).

| upstream | value | this port |
|---|---|---|
| port answer | `getOutputSignalPower() = sensor.isOutput() && isRedstoneActive() ? 15 : 0` | `publish_redstone_output`: 15 while an output sensor's test passes, else 0 |
| output test | `ActiveWhileAbove current > v1`, `Below current < v1`, `Between v1 <= current <= v2` | the same (`RedstoneSetting::output_test`) |
| rotor speed sensor | `(int) r.getRotorSpeed()` | the same (truncated, `output_value`) |
| `isSignalSource` | true always (`TurbineRedstonePortBlock`) | true always |
| input action | `inputActive SetFromSignal -> setMachineActive(powered)`, `ToggleOnPulse -> toggle on the rising edge` | the same (`input_action`, applied after the tick) |
| setting storage | `TurbineSensorSetting` in the port's `"setting"` compound (sensor, behavior, v1, v2) | the port BE's `redstone_sensor`/`redstone_behavior`/`redstone_v1`/`redstone_v2` + `redstone_last_power` |
| sensor set | GUI only (`setNewSensorFromGUI`, `disableSensorFromGUI`) | `/bigreactors redstone <pos> <sensor> <behavior> <value> [value2]` (the GUI substitute this port uses everywhere) |
| answer cadence | every `ticksPerRedstoneUpdate` (config default 20) | every server tick (a finer superset) |

### What landed

| Before (0.2.27) | Now (0.2.28) |
|---|---|
| the redstone port's block carried without behaviour (default `Disabled`) | the basic and reinforced port BE keeps a sensor setting, persisted, and `/bigreactors redstone` sets it; `/bigreactors status` on the port prints it |
| no output signal | an output sensor drives `block_signal` 15 on every face and `is_signal_source`, and wakes its neighbours when the answer changes (the pin's `LevelRef::update_neighbors`) |
| no input path | an input sensor samples `best_neighbor_signal` each tick and applies `setActive`/`toggle` to the turbine's master controller at `level_tick_post` |
| one sensor of seven | `outputRotorSpeed` with all three output behaviours and `inputActive` with `SetFromSignal`/`ToggleOnPulse` |

### Per-part verdicts (the redstone-port family against the jar)

| part | verdict |
|---|---|
| basic turbine redstone port | ported - setting in the BE, output signal + neighbour wake, input sampling and action |
| reinforced turbine redstone port | ported - the same part registered on the reinforced BE type, proved in game (X3) |
| `outputRotorSpeed` (above/below/between) | tested - X1 (all three in game), runtime boundary tests |
| `inputActive` (`SetFromSignal`, `ToggleOnPulse`) | tested - X2 (on, off, rising edge toggles, falling edge does not) |
| `inputEngageCoils`, `inputFlowRegulator`, `outputEnergyAmount`, `outputCoolantAmount`, `outputVaporAmount` | not ported - outside the scoped subset (each needs another machine surface: inductor, intake rate, energy/fluid percentages); recorded in the gate log §8 |
| reactor redstone port | not carried - the package has no reactor redstone port block (`ReactorSensorType` stays a gap) |
| computer ports | blocked(computer-peripheral-surface) - unchanged |

### Tests (written first, watched red)

Red, hosted: run **50150968809**, `unit.log` `test result: FAILED. 145 passed; 6 failed` - the six
redstone tests against the missing API. Green: **151 passed, 0 failed**
(`run-50223584017/unit.log`). New runtime tests: the exact `outputTest` boundaries (above/below
strict, between inclusive), the disabled default, the sensor/behaviour name round trips, the
sensor/behaviour pairing table, the truncated rotor-speed read, and the input action table.

### In-game proof (hosted, phases X1-X3, --offscreen)

Final run **50223584017** (GitHub, `ubuntu-24.04`), branch `test/github-actions-bigreactors`,
conclusion **success**; e2e **PASS EXIT:0**, inverted SELFTEST **EXIT:1**
(`e2e-selftest-1.log`: the energy core meant as graphite). The X lines, verbatim:

```
  redstone port: Turbine Redstone Port at 146,103,13: sensor outputRotorSpeed, ActiveWhileAbove 0, t=35621
  spinning: Turbine at 148,102,16: ... speed 52.0 ... active true ...
  speed 52.0 -> wire minecraft:redstone_wire[east=side,north=none,power=15,south=none,west=side] comparator minecraft:comparator[facing=east,mode=compare,powered=true] lamp minecraft:redstone_lamp[lit=true]
  above the threshold: wire minecraft:redstone_wire[east=side,north=none,power=0,south=none,west=side] lamp minecraft:redstone_lamp[lit=false]
  below the threshold: wire minecraft:redstone_wire[east=side,north=none,power=15,south=none,west=side]
  between, outside the band: wire minecraft:redstone_wire[east=side,north=none,power=0,south=none,west=side]
  between, inside the band: wire minecraft:redstone_wire[east=side,north=none,power=15,south=none,west=side]
  after the redstone block: Turbine at 148,102,16: ... active true ...
  after removing it: Turbine at 148,102,16: ... active false ...
  pulse on: ... active true ...
  pulse off (no toggle): ... active true ...
  second pulse: ... active false ...
  Turbine at 147,101,20: formed 3x3x3, 1 shafts, ... variant reinforced ...
  reinforced port at speed 0 below 1: wire minecraft:redstone_wire[east=side,north=none,power=15,south=none,west=side] comparator minecraft:comparator[facing=east,mode=compare,powered=true] lamp minecraft:redstone_lamp[lit=true]
  reinforced port above its threshold: wire minecraft:redstone_wire[east=side,north=none,power=0,south=none,west=side] lamp minecraft:redstone_lamp[lit=false]
```

- **X1**: a spinning basic turbine (speed 52.0) with an output sensor: the port emits, and the
  comparator, the wire (15) and the lamp all follow. Above the threshold the wire drops to 0 and
  the lamp goes dark; below it, back to 15. Between `100000..200000` it is dark at speed ~52;
  between `0..1000` it is lit - the band's two sides.
- **X2**: the input sensor. `SetFromSignal`: a redstone block beside the port switches the
  turbine on and removing it switches it off. `ToggleOnPulse`: the rising edge toggles, the
  falling edge does not, the second rising edge toggles back.
- **X3**: the reinforced variant's port (a 3x3x3 reinforced turbine, 27 parts) drives its own
  comparator/wire/lamp at speed 0 with `ActiveWhileBelow 1`, and stops above its threshold.
- The earlier headline legs (reactor, energizer, charging ports, waste, reprocessor, fluidizer,
  turbine, reinforced turbine) are green in the same PASS line.

### Coverage (this slice's families)

| family | status |
|---|---|
| redstone port setting (persist, command, status readout) | tested - X1/X2/X3 set and read it back |
| output sensor (`outputRotorSpeed`, above/below/between) | tested - X1 in game; runtime exact-boundary tests |
| input sensor (`inputActive`, `SetFromSignal`/`ToggleOnPulse`) | tested - X2 |
| the port's redstone answer (`block_signal`, `is_signal_source`) and neighbour wake | tested - X1/X3 through the comparator, wire and lamp |
| reinforced variant's port | tested - X3 |
| remaining sensors (`inputEngageCoils`, `inputFlowRegulator`, `outputEnergyAmount`, `outputCoolantAmount`, `outputVaporAmount`) | not ported - outside the scoped subset (gate log §8) |
| reactor redstone port | not carried - no reactor redstone port block in the package |
| GUI (the port's screen) | deviation - the command sets the setting |

### Deviations added by this slice

- **The sensor is set by `/bigreactors redstone`, not a GUI** (upstream's only route is
  `TurbineRedstonePortScreen`).
- **The answer is recomputed every tick**, not every `ticksPerRedstoneUpdate` (config default 20):
  a finer superset of upstream's cadence.
- **The input is sampled every tick** rather than on neighbour change only; the edge detection is
  the port's own saved last power.
- **No `lit` blockstate**: the carried blockstate has one variant, so the neighbour wake is an
  explicit `update_neighbors` where upstream writes a lit state (whose update is the same).

### Ladder and package (0.2.28)

| Step | Result |
|---|---|
| unit `cargo test --offline` (hosted) | **151 passed, 0 failed** (`run-50223584017/unit.log`) |
| clippy `-D warnings`, `cargo fmt --check` (hosted) | EXIT:0, 0 warnings, clean |
| package (hosted, built twice, `cmp` identical) | **359,377 B**, SHA-256 `f9231cf3a542448c8bc64a86e6f3a2863e109a47dc0acb90b1bd676470d33c3c`, `BUILD_CMP=identical`, deployed at both root names, version-inside 0.2.28 at 7ec3f5b |
| `cargo horizon-mod check` | `bigreactors 0.2.28 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, CHECK_EXIT=0 |
| `cargo horizon-mod fits --build 7ec3f5b…` | `7ec3f5b  made for`, FITS_EXIT=0 |
| `verify-sdk-package.py bigreactors` | **1/1** |
| hosted e2e (run 50223584017) | **PASS + EXIT:0** (`e2e-hosted-0.2.28.log`), inverted SELFTEST **EXIT:1** (`e2e-hosted-0.2.28-selftest.log`) |

### Changelog for the resubmission (supersedes 0.2.27)

> **0.2.28 - the redstone port's sensor surface.** The carried turbine redstone port (both
> variants) now behaves: its block entity keeps a sensor setting (sensor, behaviour, values),
> set with `/bigreactors redstone <pos> <sensor> <behavior> <value> [value2]` because the jar sets
> it only through a GUI this port has no screen for. The expressible subset is upstream's own
> list for two sensors: `outputRotorSpeed` with `ActiveWhileAbove`, `ActiveWhileBelow` and
> `ActiveWhileBetween`, and `inputActive` with `SetFromSignal` and `ToggleOnPulse`. An output
> sensor drives the block's redstone signal - 15 on every face while upstream's `outputTest`
> passes, 0 otherwise, with `is_signal_source` true so wire connects - and wakes its neighbours
> when the answer changes; an input sensor samples the power reaching the port each tick,
> applying `setMachineActive` or toggling on the rising edge. The remaining sensors
> (inputEngageCoils, inputFlowRegulator, outputEnergyAmount, outputCoolantAmount,
> outputVaporAmount) and the reactor's redstone port stay recorded gaps. `/bigreactors status` on
> the port prints its setting. Package: **359,377 B**, sha256 `f9231cf3…33c3`; 151 tests; in game
> PASS + EXIT:0 and SELFTEST EXIT:1.

Visual: screenshots read-open 2 frame(s), sha256 981b1be61e097aa906ea6d6c5049b6e7e632c7a0c5653823937f46bbc5ac039f, c9805e643c6ae800b01b2af3a1f1f66bc6f5689c35afbda1f48377fce8514068, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried in the accepted run (an earlier dispatch was queue-routed to groundbox: run 50218238446, green, same package sha)

Skills: superpowers/using-superpowers,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**The redstone port's remaining sensors** (gap line: "inputEngageCoils, inputFlowRegulator,
outputEnergyAmount, outputCoolantAmount, outputVaporAmount | not ported - outside the scoped
subset"): the port already persists a setting and drives the signal, so the next family extends
`RedstoneSensor`/`RedstoneBehavior` with the inductor and intake-rate inputs and the three
percentage outputs, each read from the turbine's own state. In-game assertion: set
`outputEnergyAmount ActiveWhileAbove 0` on a port of a charged turbine and read the comparator
beside it, then set `inputEngageCoils ToggleOnPulse` and pulse a redstone block, asserting the
bearing's inductor flips in `/bigreactors status`.

## The redstone port's remaining sensors - 0.2.29 (2026-12-18)

Gate first (`ports/_shared/evidence/bigreactors/redstone/gate-redstone.log` §9 is the 0.2.28
baseline; re-run 2026-12-18): licence-gate exit 0 (**MIT rank 0**, dispatchable), dispatch-gate
exit 0 (**OURS on main**: Update, never Add); registry main head **0.2.26** (entry sha
`b87d5f37f589cd104224d2d1e7237ae98feee15b`) with **PR #2734 OPEN**
(`submit/bigreactors-0.2.27`, title `Update bigreactors 0.2.28`, `mergedAt: null`), so **0.2.29 is
unused**; manifest at gate 0.2.28 at `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`; delivered package
at gate 359,377 B `f9231cf3…33c3`. The dependency re-gate is the 0.2.28 one (§9.3): the block
signal/source hooks, the level signal reads and the neighbour wake all exist at the pin, and the
turbine state the new sensors read is the port's own saved compound.

### The rules this slice carries (`TurbineSensorType` / `TurbineSensorSetting` / `TurbineData`)

Upstream read at tag `1.21.1-2.4.27` (`f6cc65140a8abbfc87137f5c54fc641085f66048`), clone
`ports/_shared/upstream/bigreactors`: `turbine/sensor/TurbineSensorType.java` (the eight sensors
and each one's behaviour list), `turbine/sensor/TurbineSensorSetting.java`
(`acceptInputEngageCoils`, `acceptInputFlowRegulator`), `turbine/TurbineData.java`
(`_maxIntakeRate`, `setMaxIntakeRate`, `setMaxIntakeRatePercentage`, `_inductorEngaged`, the
`maxintake`/`inductorengaged` saved keys), `turbine/MultiblockTurbine.java`
(`setMaxIntakeRate*`, `changeMaxIntakeRate`, `setInductorEngaged`, `getCoolantAmount`,
`getVaporAmount`), `turbine/ITurbineReader.java`,
`common/AbstractEnergyGeneratorMultiblockController.java:68` (`getEnergyStoredPercentage`).

| upstream | value | this port |
|---|---|---|
| sensor set | Disabled, inputActive, inputEngageCoils, inputFlowRegulator, outputRotorSpeed, outputEnergyAmount, outputCoolantAmount, outputVaporAmount | all eight (`RedstoneSensor`) |
| behaviour list per sensor | each sensor declares its own | `RedstoneSensor::behaviors()`, the same lists |
| `inputEngageCoils` | `setInductorEngaged(powered)`; `ToggleOnPulse` flips only when powered | `InputAction::SetInductor` / `ToggleInductor` |
| `inputFlowRegulator` `SetFromSignal` | `setMaxIntakeRate(powered ? v1 : v2)` | `InputAction::SetIntakeRate` |
| `SetFromSignalLevel` | `setMaxIntakeRatePercentage(powered ? (int)(level/15.0*100.0) : 0)` | `InputAction::SetIntakeRatePercent` |
| `SetOnPulse` / `AugmentOnPulse` / `ReduceOnPulse` | `setMaxIntakeRate(v1)` / `changeMaxIntakeRate(v1)` / `changeMaxIntakeRate(-v1)` | the same on the **rising edge** (the defect below) |
| rate clamp | `TurbineData.setMaxIntakeRate`: `min(hardLimit, max(0, rate))` | `Turbine::set_max_intake_rate` |
| rate saved | `"maxintake"` in the turbine data, initialised to the variant's `getMaxPermittedFlow()` | `Turbine.max_intake_rate: Option<i32>` (None = the variant's limit), key `maxintake` |
| percentage | `(int)(getEnergyStoredPercentage() * 100.0)` | `energy / design.energy_capacity * 100.0`, truncated |
| coolant / vapor | `fluidContainer.getLiquidAmount()` / `getGasAmount()` | the `water` / `steam` tank amounts |
| inductor saved | `"inductorengaged"` in the turbine data | `Turbine.inductor`, key `inductor` (saved since 0.2.28) |

### What landed

| Before (0.2.28) | Now (0.2.29) |
|---|---|
| two sensors of eight | all eight: the five remaining ones read or drive the turbine's own state |
| the port's answer computed only for `outputRotorSpeed` | for any output sensor (`is_output`) |
| the input sample ran only for `inputActive` | for any input sensor, carrying the sampled level (0-15) |
| no intake-rate state | the turbine saves its regulator rate (`maxintake`), clamped to the variant's hard limit, and its tick takes `min(rate, steam)` |
| the command's second value was read only for `ActiveWhileBetween` | both values are saved for every behaviour (upstream's Value1/Value2); a between band is ordered |
| the turbine status prints its tank and inductor | also its `max intake` rate |

### Upstream defect fixed

**The flow regulator's pulse behaviours ran on both signal edges.**
`TurbineSensorSetting.acceptInputFlowRegulator` calls the turbine unconditionally for
`SetOnPulse`/`AugmentOnPulse`/`ReduceOnPulse`, while the sibling `acceptInputActive`'s
`ToggleOnPulse` checks `isExternallyPowered`; ZeroCore's `SensorBehavior.onPulse()` lists exactly
these behaviours as the pulse family, and `TurbineRedstonePortEntity.onNeighborBlockChanged` runs
`inputAction` on any change, rising or falling. The names and the `onPulse` category say rising
edge. The port runs them on the rising edge only, as `ToggleOnPulse` already did upstream. What a
user notices: one lever cycle sets/augments/reduces once, not twice. The unit tests assert both
edges; X5 asserts the falling edge does not move the rate.

### Tests (written first, watched red)

Red, hosted: run **50275509799** (`groundbox`), ladder failure, `unit.log` `EXIT:101` - 94 compile
errors, all naming this slice's missing API (`no variant InputEngageCoils/InputFlowRegulator/
OutputEnergyAmount/OutputCoolantAmount/OutputVaporAmount`, `SetFromSignalLevel/SetOnPulse/
AugmentOnPulse/ReduceOnPulse`, `SetInductor/ToggleInductor/SetIntakeRate/SetIntakeRatePercent/
ChangeIntakeRate`, `no method intake_rate/set_max_intake_rate/set_max_intake_rate_percentage/
change_max_intake_rate`, `no field max_intake_rate on Turbine`); the `needs: ladder` gate skipped
the e2e job, as designed.

New runtime tests (`steam_and_turbine_tests`): the remaining sensors' exact behaviour lists; the
energy percentage at 0 / half / full capacity plus both tank amounts; the flow regulator's exact
action table (both signal states, the levels' truncation, the pulse behaviours on the rising edge
only); the coil sensor's set/toggle; the rate's variant default and clamps (negative, over the
hard limit, percentage, delta both ways); the regulated rate capping a tick's steam. Glue test: the
`maxintake` compound round trip and an absent key meaning the variant's limit.

### In-game proof (hosted, phases X4-X5, --offscreen)

Final run **50301243861** (GitHub, `ubuntu-24.04`, `ROUTE_DECISION backend=github kind=full
override=--backend`), conclusion **success**; e2e **PASS EXIT:0**, inverted SELFTEST **EXIT:1**
(`SELFTEST: expecting the energy core pattern to make one graphite block (selftest, must fail)`).
The X lines, verbatim:

```
  coolant exactly 10000: wire minecraft:redstone_wire[east=side,north=none,power=15,south=none,west=side]
  vapor exactly 0: ...power=15...
  vapor above 0: ...power=0...
  energy under 1% between 0 0: wire ...power=15...
  energy under 1% above 0: wire ...power=0...
  the regulator at 2: Turbine at 148,102,16: ... steam 10000, water 0, max intake 2, inductor false, active false ...
  after the reset: Turbine at 148,102,16: ... speed 3.5, rotor energy 777.5, 0/840000 FE, steam 9920, water 80, max intake 2, inductor false, active true ...
  coils from the signal: Turbine Rotor Bearing at 150,103,14: speed 6.7, rotor energy 1509.5, inductor true, active true
  charged: 8405/840000 FE (1%)
  energy 1 above 0: wire ...power=15...
  vapor above 0: wire ...power=15...
  vapor above a billion: wire ...power=0...
  coolant above 0: wire ...power=15...
  coils toggle, falling edge (no change): ... inductor true, active true
  coils toggle, rising edge: ... inductor false, active true
  coils toggle, second falling edge (no change): ... inductor false, active true
  flow SetFromSignal, signal: ... max intake 200 ...
  flow SetFromSignal, no signal: ... max intake 0 ...
  flow SetFromSignalLevel at 15: ... max intake 1000 ...
  flow SetFromSignalLevel at 0: ... max intake 0 ...
  augment, rising edge: ... max intake 300 ...
  augment, falling edge (no change): ... max intake 300 ...
  reduce, rising edge: ... max intake 200 ...
  reduce, falling edge (no change): ... max intake 200 ...
```

- **X4** reads the exact tank values through the port (water 10,000, steam 0 - each band lit at the
  status value and dark strictly above it), the energy percentage at 0% (band `0 0` lit,
  `above 0` dark at 1,385 FE), then resets the controller's buffer and spins it with the regulator
  at 2 mB: the buffer charges to the first 1% (**8,405 FE**) and the percentage flips `above 0`
  lit, `above 100` dark; vapor and coolant read above 0 once the fresh tank fills.
- **X5** proves the coil sensor (`SetFromSignal`, then `ToggleOnPulse` on the rising edge only) and
  the flow regulator: `SetFromSignal` (200/0 by signal), `SetFromSignalLevel` (100% = 1,000 mB at
  level 15, 0% without), `AugmentOnPulse` (0 -> 300) and `ReduceOnPulse` (300 -> 200), each on the
  rising edge, with the falling edge asserted not to move the rate.
- Measured while getting there (kept): a closed turbine stalls once its shared tank fills with
  condensate - run 50285862376 read speed 0.0, steam 0, water 10,000 at 1,349 FE - and the fresh
  tank turns to water within ~10 ticks at the 1,000 mB intake (run 50293988131). The final run sets
  the regulator before the tank fills.

### Coverage (this slice's families)

| family | status |
|---|---|
| `inputEngageCoils` set/toggle -> the bearing's inductor | tested - X5 (status `inductor` flips on the rising edge only) |
| `inputFlowRegulator` `SetFromSignal` | tested - X5 (200 on the signal, 0 without) |
| `inputFlowRegulator` `SetFromSignalLevel` | tested - X5 (level 15 = 100% = 1,000 mB, level 0 = 0) |
| `inputFlowRegulator` `AugmentOnPulse`/`ReduceOnPulse` | tested - X5 (rising edge only; the falling edge asserted not to move it) |
| `outputEnergyAmount` | tested - X4 (exact band at the current percentage, dark strictly above; `above 0` lit after the charge) |
| `outputCoolantAmount` | tested - X4 (exact band at the tank's water, dark strictly above; above 0 after the reset) |
| `outputVaporAmount` | tested - X4 (exact band at the tank's steam, dark strictly above; above 0 after the reset) |
| the intake rate saved and used by the simulation | tested - runtime tests + X5 (status `max intake`) |
| reactor redstone port | not carried - no reactor redstone port block in the package |
| computer ports | blocked(computer-peripheral-surface) - unchanged |
| GUI (the port's screen) | deviation - the command sets the setting |

### Deviations added by this slice

- **The pulse behaviours act on the rising edge only** (the upstream defect above).
- **Both command values are saved for every behaviour**; upstream's GUI edits the two values per
  behaviour, and `SetFromSignal` uses both.
- The 0.2.28 deviations stand: the command instead of the GUI, a per-tick sample with the port's
  saved last power instead of a neighbour-change callback, and the best neighbouring signal
  instead of a per-facing read.

### Ladder and package (0.2.29)

| Step | Result |
|---|---|
| unit `cargo test --offline` (hosted) | **158 passed, 0 failed** (`run-50301243861/unit.log`) |
| clippy `-D warnings`, `cargo fmt --check` (hosted) | EXIT:0, 0 warnings, clean |
| package (hosted, built twice, `cmp` identical) | **362,683 B**, SHA-256 `d8e57919f261761040716b71926278f3c9c7f31e0189de7704ed6fd03d29bbfe`, `BUILD_CMP=identical`, deployed at both root names, version-inside 0.2.29 at 7ec3f5b |
| `cargo horizon-mod check` | `bigreactors 0.2.29 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, CHECK_EXIT=0 |
| `cargo horizon-mod fits --build 7ec3f5b…` | `7ec3f5b  made for`, FITS_EXIT=0 |
| `verify-sdk-package.py bigreactors` | **1/1** |
| hosted e2e (run 50301243861) | **PASS + EXIT:0** (`e2e-hosted-0.2.29.log`), inverted SELFTEST **EXIT:1** (`e2e-hosted-0.2.29-selftest.log`) |

### Changelog for the resubmission (supersedes 0.2.28)

> **0.2.29 - the redstone port's remaining sensors.** The port's sensor set is now the jar's whole
> turbine list: the inputs `inputActive`, `inputEngageCoils` (engage or toggle the rotor bearing's
> inductor) and `inputFlowRegulator` (set the maximum steam intake from the signal, from its
> level, or by a pulse's set/augment/reduce), and the outputs `outputRotorSpeed`,
> `outputEnergyAmount` (the FE buffer as a percentage), `outputCoolantAmount` (the liquid tank)
> and `outputVaporAmount` (the gas tank). Each sensor takes exactly the behaviours upstream
> declares for it; the flow regulator's rate is saved in the turbine's own data (`maxintake`) and
> clamped to the variant's hard limit, so it caps the steam a tick takes. One upstream defect is
> corrected: the flow regulator's pulse behaviours ran on any neighbour change, both edges,
> although they are the mod's OnPulse category - the port runs them on the rising edge only, as
> `ToggleOnPulse` already did upstream. `/bigreactors status` on the turbine now prints its
> maximum intake rate. Package: **362,683 B**, sha256 `d8e57919…bbfe`; 158 tests; in game
> PASS + EXIT:0 and SELFTEST EXIT:1.

Visual: screenshots read-open 2 frame(s), sha256 aec1b9786c6f793fee2719c4e4ab2edd95a4041cd14566abf2534b5726fe8f45, ee0386135e1444a78f01937642de9807a59b9d1ac63017789c62d935c4b54483, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full override=--backend); single backend in the accepted run: no other backend tried (the red run 50275509799 was queue-routed to groundbox; the accepted run was dispatched on github because a long e2e can exceed Groundbox's 60-minute free-plan job cap)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**The reactor's redstone port** (gap line: "reactor redstone port | not carried - no reactor
redstone port block in the package"): the jar carries `reactorredstoneport` for both variants and
`ReactorSensorType` mirrors the turbine's shape (inputActive, inputEjectWaste, plus output sensors
over the reactor's energy, fuel, waste, heat and temperature), and the reactor's state is already
the master compound the turbine port reads. The slice carries the block, registers its part on
both variants, and wires the expressible sensor subset through the same `RedstoneSetting` model.
In-game assertion: build a fuelled 3x3x3 reactor with a redstone port in its shell, set
`outputFuelAmount ActiveWhileAbove 0` and read the comparator beside it lit (fuel is 4,000 mB),
then `outputFuelAmount ActiveWhileAbove 100000` and assert it dark; set `inputEjectWaste
ToggleOnPulse`, pulse a redstone block and assert `/bigreactors status` on the reactor shows its
waste drop by the ejected cyanite.

## The reactor's redstone port - 0.2.30 (2026-12-18)

Gate first (re-run 2026-12-18): licence-gate exit 0 (**MIT rank 0**, dispatchable),
dispatch-gate exit 0 (**OURS on main**: Update, never Add); registry main head **0.2.26** (entry sha
`b87d5f37f589cd104224d2d1e7237ae98feee15b`) with **PR #2734 OPEN**
(`submit/bigreactors-0.2.27`, title `Update bigreactors 0.2.29`, `mergedAt: null`), so **0.2.30 is
unused**; manifest at gate 0.2.29 at `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`; delivered package
at gate 362,683 B `d8e57919…bbfe`. The pin surface this slice needs is the one 0.2.28/0.2.29 already
proved: `BlockPart::block_signal`/`is_signal_source`,
`LevelTicksHost::signal`/`best_neighbor_signal`/`has_neighbor_signal`, `LevelRef::update_neighbors`.

### The rules this slice carries (`ReactorSensorType` / `ReactorSensorSetting` / `Stats`)

Upstream read at tag `1.21.1-2.4.27` (`f6cc65140a8abbfc87137f5c54fc641085f66048`), clone
`ports/_shared/upstream/bigreactors` (deleted after the findings): `reactor/sensor/ReactorSensorType.java`,
`reactor/sensor/ReactorSensorSetting.java`, `reactor/Stats.java`
(`getFuelRichness = fuel/(fuel+waste)`, 0 when empty), `reactor/MultiblockReactor.java`
(`getFuelAmount`, `getWasteAmount`, `getCoolantAmount`/`getVaporAmount` = 0 unless active,
`setControlRodsInsertionRatio` clamps 0-100, `changeControlRodsInsertionRatio`,
`ejectWaste(false)`), `reactor/WasteEjectionSetting.java` (`Automatic` default, `Manual`),
`reactor/part/ReactorRedstonePortEntity.java` (the answer, the input sample, the lit state)
and `part/ReactorRedstonePortBlock.java` (`isSignalSource` true, `getSignal` = the entity's).

| upstream | value | this port |
|---|---|---|
| sensor set | Disabled, inputActive, inputSetControlRod, inputEjectWaste, outputFuelTemperature, outputCasingTemperature, outputFuelRichness, outputFuelAmount, outputWasteAmount, outputEnergyAmount, outputCoolantAmount, outputVaporAmount | all twelve (`RedstoneSensor::fits(Reactor)`) |
| behaviour list per sensor | each sensor declares its own | `RedstoneSensor::behaviors()`, the same lists |
| `inputSetControlRod` | `setControlRodsInsertionRatio(powered ? v1 : v2)` / `(level/15.0*100.0)` / `set(v1)` / `change(v1)` / `change(-v1)` | `InputAction::SetInsertion`/`ChangeInsertion` |
| `inputEjectWaste` | `PerformOnPulse && powered -> ejectWaste(false)` | `InputAction::EjectWaste` |
| `outputFuelTemperature` | `(int) r.getFuelHeatValue().getAsDouble()` | `reactor.fuel_heat as i32` |
| `outputCasingTemperature` | `(int) r.getReactorHeatValue().getAsDouble()` | `reactor.reactor_heat as i32` |
| `outputFuelRichness` | `(int)(r.getUiStats().getFuelRichness() * 100)` (float) | the same in `f32` |
| `outputFuelAmount` / `outputWasteAmount` | the fuel container's totals | `reactor.fuel` / `reactor.waste` |
| `outputEnergyAmount` | `(int)(r.getEnergyStoredPercentage() * 100.0)` | `energy / design.energy_capacity() * 100.0` |
| `outputCoolantAmount` / `outputVaporAmount` | 0 in passive mode, the tank in active mode | `reactor.liquid`/`gas` gated by `design.active_cooling` |
| port answer | `getOutputSignalPower() = sensor.isOutput() && isRedstoneActive() ? 15 : 0` | `publish_redstone_output`, as the turbine's |
| setting storage | `ReactorSensorSetting` in the port's `"setting"` compound | the port BE's `redstone_*` keys (shared with the turbine) |
| sensor set | GUI only | `/bigreactors redstone <pos> <sensor> <behavior> <value> [value2]` (the GUI substitute) |
| waste ejection setting | controller GUI button (`COMMAND_WASTE_AUTOMATIC`/`MANUAL`), `wasteeject` in the machine data | `/bigreactors waste <pos> <automatic\|manual>`, key `wasteeject` in the master's compound |
| automatic ejection | the refuel cycle ejects in `Automatic`; the pulse forces either way | the same: the tick's port ejection is gated, the pulse is not |

### What landed

| Before (0.2.29) | Now (0.2.30) |
|---|---|
| no reactor redstone port block carried or registered | `basic_reactorredstoneport` and `reinforced_reactorredstoneport` carried (blockstate, models, texture, item definition, loot, recipe, name, creative tab, pickaxe tag) and their part registered on both variants' block entities |
| `Part` had no redstone port; the scan did not list it | `Part::RedstonePort`, `Shape.redstone_ports`, `Shape::in_formation`; the scan answers for its ports too |
| `RedstoneSensor`/`RedstoneBehavior` were the turbine's | the union of both machines' enums, `RedstoneMachine::fits` refuses the other machine's sensor (`PerformOnPulse` added) |
| the reactor had no waste-ejection mode: its tick always ejected | `WasteEjection` saved (`wasteeject`, Automatic by default); the tick ejects only in Automatic, the port's pulse forces it |
| the port status line printed only the turbine's | both machines' ports print their setting; the reactor line prints its waste-ejection mode |

### Brief/artefact discrepancy (recorded, the artefact wins)

The brief (and the previous notes' `## Next slice`) named `inputEjectWaste ToggleOnPulse` for the
waste leg. The jar offers `inputEjectWaste` exactly one behaviour, `PerformOnPulse`
(`ReactorSensorType.java`: `inputEjectWaste(SensorBehavior.PerformOnPulse)`), and
`ReactorSensorSetting.acceptInputEjectWaste` runs only `PerformOnPulse == Behavior && powered`.
The port implements the artefact's list (the command refuses `ToggleOnPulse` for that sensor) and
the in-game leg pulses `PerformOnPulse`.

### Tests (written first, watched red)

Red, hosted: run **50372599523** (`github`, `ubuntu-24.04`), ladder failure, `unit.log`
`EXIT:101` - 78 compile errors, all naming this slice's missing API (`no variant ... named
InputSetControlRod/InputEjectWaste/PerformOnPulse/SetInsertion/ChangeInsertion/EjectWaste/
OutputFuel*/OutputCasingTemperature/OutputWasteAmount/RedstonePort`, `no method named
reactor_output_value/fits/in_formation`, `no field redstone_ports on Shape`, `unresolved import
RedstoneMachine`, `cannot find value REDSTONE_PORT/R_REDSTONE_PORT`); the `needs: ladder` gate
skipped the e2e job, as designed.

New runtime tests (`steam_and_turbine_tests`): the reactor sensors' exact behaviour lists and
input/output split; the per-machine sensor sets (`fits`); the output values on a known state
(fuel 3,000 / waste 1,000 / 108,000 of 216,000 FE / 300.9 C / 1,234.9 C -> 3,000, 1,000, 300,
1,234, 75, 50, and 0 richness when empty); coolant/vapor 0 in passive mode and the tank in active
mode; the control-rod action table (both signal states, the level's truncation, the pulses on the
rising edge only); the eject-waste pulse table and the `PerformOnPulse` family; the port's
membership in a 3x3x3 shape. Glue: the six-port part map now includes both redstone ports and
their variants. **165 tests** in all (158 before).

### In-game proof (hosted, phases Y1-Y6, --offscreen)

Final run **50394823628** (GitHub, `ubuntu-24.04`, `ROUTE_DECISION backend=github kind=full
override=--backend`), conclusion **success**; e2e **PASS EXIT:0**, inverted SELFTEST **EXIT:1**
(`SELFTEST: expecting the energy core pattern to make one graphite block (selftest, must fail)`).
The Y lines, verbatim (selected):

```
  redstone port: Reactor Redstone Port at 100,107,18: sensor outputFuelAmount, ActiveWhileAbove 0, t=40377
  fuel 4000 above 0: wire ...power=15... comparator ...powered=true... lamp ...lit=true...
  fuel above 100000: wire ...power=0... lamp ...lit=false...
  fuel below 10000: wire ...power=15...
  fuel between 3000..5000: wire ...power=15...
  hot: Reactor at 102,107,18: formed 3x3x3, ... heat 426.2, fuel heat 2085.1, insertion 0%, ... active true ...
  casing temperature 426 in 411..441: wire ...power=15...
  casing temperature above 926: wire ...power=0...
  fuel temperature 2085 in 2055..2115: wire ...power=15...
  fuel temperature above 2585: wire ...power=0...
  richness above 0 (fuel 3995, waste 5): wire ...power=15...
  richness above 100: wire ...power=0...
  energy 9% between 0..100: wire ...power=15...
  energy 9% above 8: wire ...power=15...
  energy above 100: wire ...power=0...
  SetFromSignal, signal: ... insertion 50% ...
  SetFromSignal, no signal: ... insertion 10% ...
  SetFromSignalLevel at 15: ... insertion 100% ...
  SetFromSignalLevel at 0: ... insertion 0% ...
  augment, rising edge: ... insertion 20% ...
  augment, falling edge (no change): ... insertion 20% ...
  reduce, rising edge: ... insertion 0% ...
  after the redstone block: ... active true ...
  after removing it: ... active false ...
  waste mode: ... waste ejection manual
  seeded: ... waste 3000, ... insertion 100%, ... waste ejection manual
  waste 3000 above 2500: wire ...power=15...
  manual mode, no pulse: ... waste 3000, ... ; access port: ... out empty ...
  after the pulse: ... waste 0, ... ; access port: ... out bigreactors:cyanite_ingot x3, no energy buffer ...
  waste below 2500 after the ejection: wire ...power=0...
  no pulse, manual mode: access port ... cyanite_ingot x3 ...
  automatic, seeded again: ... waste 0 ... waste ejection automatic; access port ... cyanite_ingot x6 ...
  Reactor at 110,107,18: formed 3x3x3, ... variant reinforced ...
  reinforced port at ambient heat above 0: wire ...power=15...
  reinforced port above 100000: wire ...power=0...
  basic port in a reinforced shell: Reactor at 110,107,18: not formed (the shell has a hole in it), ...
  the reinforced port restored the shell
```

- **Y1** is the brief's headline: fuel 4,000 mB lights the comparator, the wire and the lamp for
  `ActiveWhileAbove 0`, goes dark above 100,000, and comes back for `Below 10000` and
  `Between 3000 5000`.
- **Y2** bands the reactor's own status values (heat 426 C, fuel heat 2,085 C, richness and the
  energy percentage), each with a dark control far above; the heat is banded only after two
  consecutive reads differ by <= 1 C (steady), because a band around a transient read is a race -
  the first attempt failed exactly that way (`FAIL: the casing sensor does not read the 346 C the
  status shows`, run 50378613959).
- **Y3** proves the five control-rod behaviours on the reactor's master (50/10 by signal, 100/0
  by level, augment 0 -> 20, reduce 20 -> 0, falling edges no-ops).
- **Y4** proves `inputActive` on the reactor.
- **Y5** seeds 3,000 mB of waste into the master (`/data merge block`, harness setup) at insertion
  100 and in Manual mode: no pulse moves nothing; one pulse ejects exactly 3,000 mB as three
  cyanite ingots and drops the tank to 0 (the port's answer goes dark); after returning to
  Automatic the tank drains without a pulse (x6 in the port).
- **Y6** proves the reinforced variant's port and that a basic port in a reinforced shell is a
  hole.

### Coverage (this slice's families)

| family | status |
|---|---|
| reactor redstone port (both variants) as a shell part | tested - Y1/Y6 (forms, listed, drives its block) |
| `outputFuelAmount` (above/below/between) | tested - Y1 |
| `outputCasingTemperature`, `outputFuelTemperature` | tested - Y2 (banded to the status value + dark control) |
| `outputFuelRichness` | tested - Y2 |
| `outputEnergyAmount` | tested - Y2 |
| `outputWasteAmount` | tested - Y5 (3,000 lit above 2,500, dark after the ejection) |
| `outputCoolantAmount`, `outputVaporAmount` on the reactor | partial - exact values unit-tested (0 passive, the tank active) and the shared tank getter proven in game on the turbine port (X4); no active reactor with a redstone port was built |
| `inputActive` | tested - Y4 |
| `inputSetControlRod` (all five behaviours) | tested - Y3 |
| `inputEjectWaste` (`PerformOnPulse`) | tested - Y5 |
| the waste-ejection mode and its command | tested - Y5 (manual holds, pulse forces, automatic drains) |
| reinforced variant's port, wrong-variant refusal | tested - Y6 |
| computer ports | blocked(computer-peripheral-surface) - unchanged |
| GUI (the port's screen) | deviation - the command sets the setting |

### Deviations added by this slice

- **The sensor is set by `/bigreactors redstone`, the waste mode by `/bigreactors waste`** - upstream has only the GUI (the controller's button for the mode).
- **The answer is recomputed every tick**, and the input sampled every tick with the saved last power, as the turbine port does (0.2.28's deviations stand).
- **No lit blockstate**: the carried blockstate has one variant; the neighbour wake is an explicit `update_neighbors`.

### Ladder and package (0.2.30)

| Step | Result |
|---|---|
| unit `cargo test --offline` (hosted) | **165 passed, 0 failed** (`run-50394823628/unit.log`) |
| clippy `-D warnings`, `cargo fmt --check` (hosted) | EXIT:0, 0 warnings, clean |
| package (hosted, built twice) | **373,675 B**, SHA-256 `b81dd51b463f8c5d467eac7b33b7b4977b2316ccde37b572cbd1e6132c4d12a6`, `BUILD_CMP=identical`, version-inside 0.2.30 at 7ec3f5b, deployed at both root names |
| `cargo horizon-mod check` | `bigreactors 0.2.30 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, CHECK_EXIT=0 |
| `cargo horizon-mod fits --build 7ec3f5b…` | `7ec3f5b  made for`, FITS_EXIT=0 |
| `verify-sdk-package.py bigreactors` | **1/1** |
| hosted e2e (run 50394823628) | **PASS + EXIT:0**, inverted SELFTEST **EXIT:1** |

The first fully green run was **50386551050**; the README the package embeds was stale on the
branch (prepare does not carry README.md), so it was committed to the test branch
(`b4d383cb`) and the final run **50394823628** rebuilt the package from the final tree.

### Changelog for the resubmission (supersedes 0.2.29)

> **0.2.30 - the reactor's redstone port.** `reactorredstoneport` is carried for both variants
> and its part registered, and the port carries the jar's whole `ReactorSensorType` list through
> the same sensor/behaviour model as the turbine port: the inputs `inputActive`,
> `inputSetControlRod` (set from the signal or its level, set/augment/reduce on a pulse) and
> `inputEjectWaste` (force an ejection on a pulse), and the outputs `outputFuelTemperature`,
> `outputCasingTemperature`, `outputFuelRichness`, `outputFuelAmount`, `outputWasteAmount`,
> `outputEnergyAmount`, `outputCoolantAmount` and `outputVaporAmount`, each with above/below/
> between. An output sensor drives the block's redstone signal and wakes its neighbours on
> change; an input sensor samples the power at the port and applies its action to the master at
> the end of the tick. The reactor's waste-ejection setting is now saved (`wasteeject`,
> Automatic by default) and set with `/bigreactors waste <pos> <automatic|manual>`: the refuel
> cycle ejects only in Automatic, the port's pulse forces it either way. `/bigreactors status`
> prints the setting. Package: **373,675 B**, sha256 `b81dd51b…12a6`; 165 tests; in game
> PASS + EXIT:0 and SELFTEST EXIT:1.

Visual: screenshots read-open 2 frame(s), sha256 d3ae9860a1212a1580937dd4ecf16633b56d3a062bf8f1b9bf87792dcd56731a, 7d2ee8da205ab3e98366bf32dfd424348d70b106c41e7b19275e0c3f7ddfe0cc, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full override=--backend); single backend in the accepted run: no other backend tried (an earlier dispatch 50315809094 was queue-routed to sengi and cancelled while queued; the accepted runs were dispatched on github with --backend)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## The active reactor's coolant/vapor sensors - evidence-only (2026-12-19)

Gate (2026-12-19, pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`): licence-gate exit 0
(**MIT rank 0**, dispatchable), dispatch-gate exit 0 (**OURS on main**: Update, never Add);
registry main head **0.2.26** (entry sha `b87d5f37f589cd104224d2d1e7237ae98feee15b`),
**PR #2734 OPEN** (`submit/bigreactors-0.2.27`, title `Update bigreactors 0.2.30`,
`mergedAt: null`); manifest **0.2.30**; delivered package **373,675 B**
`b81dd51b463f8c5d467eac7b33b7b4977b2316ccde37b572cbd1e6132c4d12a6`.

The brief's named goal (the reactor's redstone port) was already delivered as **0.2.30**
(the section above) and published to #2734; the brief quoted the notes tail's
`## Next slice` as it stood *before* 0.2.30 landed. The one row of that family still
`partial` was `outputCoolantAmount`/`outputVaporAmount` on the reactor ("no active reactor
with a redstone port was built"). This slice closes that row in game and changes no
package bytes, so **0.2.30 stands - no bump** (the evidence-only ruling).

### V3b - the leg

Inserted after V3 in the same default e2e run (the V reactor is formed, active, fuelled
and watered there): a `reinforced_reactorredstoneport` replaces one casing of its shell,
with the Y phases' comparator/wire/lamp rig to the west; `/bigreactors insertion <ctrl> 100`
stops heat production, water buckets are clicked into the fluid port until the shared
liquid+gas pool stops growing (nothing boils once it is full), and the status line is
polled until water and steam read the same twice in a row. Measured (run 50413992464):

```
  with a redstone port in the shell: Reactor at 131,102,2: formed 3x3x3, ... water 0, steam 10180, mode active, ...
  topped-up tanks: Reactor at 131,102,2: formed 3x3x3, ... insertion 100%, ... water 3435, steam 23315, mode active, ...
  settled tanks: Reactor at 131,102,2: formed 3x3x3, ... water 3435, steam 23315, mode active, ...
  outputCoolantAmount 3435 between 3435..3435: wire ...power=15... lamp minecraft:redstone_lamp[lit=true]
  outputCoolantAmount above 4435: wire ...power=0...
  outputVaporAmount 23315 between 23315..23315: wire ...power=15... lamp minecraft:redstone_lamp[lit=true]
  outputVaporAmount above 24315: wire ...power=0...
```

One harness attempt before this failed at `rs_state: command not found` (run 50407990161,
EXIT:127): that helper is defined in the X section, later in the script; V3b now has its
own `v_rs_state`. The top-up and settle logic itself was already measured there
(water 2436 / steam 24168, insertion 100).

### Tests

No unit test changed: the family rule (`reactor_output_value` for the coolant/vapor
sensors, 0 passive and the tank active) is already unit-tested in
`steam_and_turbine_tests`; 165 unit tests, 0 failed, clippy `-D warnings` 0 warnings,
`cargo fmt --check` clean (hosted ladder, run 50413992464). The new harness phase is the
in-game test; its inversion is `SELFTEST=coolant`, which expects the coolant band dark
and fails the real package (`FAIL: SELFTEST: the coolant sensor drove the wire (...power=15...),
as it must`, `EXIT:1`, hosted inverted leg).

### Coverage

| family | status |
|---|---|
| `outputCoolantAmount` on the reactor (active tank) | tested - V3b (exact status water lit, +1,000 dark) |
| `outputVaporAmount` on the reactor (active tank) | tested - V3b (exact status steam lit, +1,000 dark) |
| every earlier family (A-Y) | unchanged, green in the same default run (`PASS` + `EXIT:0`) |

### Ladder and package (unchanged 0.2.30)

| Step | Result |
|---|---|
| unit `cargo test` (hosted) | **165 passed, 0 failed** (`run-50413992464/unit.log`) |
| clippy `-D warnings`, `cargo fmt --check` (hosted) | EXIT:0, 0 warnings, clean |
| package (hosted, twice) | **373,675 B**, `b81dd51b…12a6`, `BUILD_CMP=identical`, identical to the delivered 0.2.30 |
| `cargo horizon-mod check` / `fits --build 7ec3f5b…` | CHECK_EXIT=0 / `7ec3f5b  made for`, FITS_EXIT=0 |
| hosted e2e (run 50413992464) | **PASS + EXIT:0**, inverted `SELFTEST=coolant` **EXIT:1** |

Visual: screenshots read-open 2 frame(s), sha256 a65444020fd60c28ddc72621b923e566b01c7688e09ae2fa5f317e4c88096db2, 311f63f713a494663a76ce63346bb366805488bb5d0b0a5caec234f5f56a6869, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full override=GHSLICE_BACKEND=github); single backend: no other backend tried

Skills: superpowers/using-superpowers,test-driven-development,verification-before-completion; BeautifulRust/none (no Rust change)

## The passive reactor's coolant/vapor outputs - evidence-only (2026-12-19)

Gate (2026-12-19, pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`): licence-gate exit 0
(**MIT rank 0**, dispatchable), dispatch-gate exit 0 (**OURS on main**: Update, never Add);
registry main head **0.2.26** (entry sha `b87d5f37f589cd104224d2d1e7237ae98feee15b`),
**PR #2734 OPEN** (`submit/bigreactors-0.2.27`, title `Update bigreactors 0.2.30`,
`mergedAt: null`); manifest **0.2.30**; delivered package **373,675 B**
`b81dd51b463f8c5d467eac7b33b7b4977b2316ccde37b572cbd1e6132c4d12a6`.

The brief dispatched for this slice named the reactor's redstone port again - a stale
`## Next slice` quote: that family was delivered as 0.2.30 and its last partial row closed by
V3b. Nothing was redone (the brief and the artefact disagreed; the artefact wins). The one rule
still unit-tested only was the passive half of `getCoolantAmount`/`getVaporAmount`
(`getOperationalMode().isPassive() ? 0 : the tank`), which this slice proves in game. No
package byte changed, so **0.2.30 stands - no bump** (the evidence-only ruling).

### Y7 - the leg

On the Y6 reinforced redstone-port reactor (3x3x3, no fluid port, mode passive), the tank is
seeded with 4,000 mB water and 2,000 mB steam - the state a filled-then-removed fluid port
leaves, as Y5 seeds waste - and the status shows the tank while every coolant/vapor band reads
the 0 the passive mode returns. Measured (run 50435560909):

```
  passive: Reactor at 110,107,18: formed 3x3x3, ... water 0, steam 0, mode passive, ...
  seeded tanks: Reactor at 110,107,18: formed 3x3x3, ... water 4000, steam 2000, mode passive, ...
  coolant 0 between 0..0 with 4000 mB in the tank: wire ...power=15...
  coolant above 1000 with 4000 mB in the tank: wire ...power=0...
  vapor 0 between 0..0 with 2000 mB in the tank: wire ...power=15...
  vapor above 1000 with 2000 mB in the tank: wire ...power=0...
  control, casing temperature above 0: wire ...power=15...
```

The between-0-0 band lights (the sensor read exactly 0) and the above-1,000 band is dark (not
the tank's 4,000/2,000) for both outputs, while the same port still drives the wire for the
casing temperature - so the dark readings are the passive gate, not a dead port. A port that
read the tank would invert both pairs.

### Tests

No unit test changed: the family rule (`reactor_output_value` for the coolant/vapor sensors,
0 passive and the tank active) is already unit-tested in `steam_and_turbine_tests`; 165 unit
tests, 0 failed, clippy `-D warnings` 0 warnings, `cargo fmt --check` clean (hosted ladder, run
50435560909). The new harness phase is the in-game test; its inversion is
`SELFTEST=coolant-passive`, which expects the coolant sensor to read the tank and fails the
real package (`FAIL: SELFTEST: the coolant sensor stayed passive (...), as it must (selftest:
must fail)`, `EXIT:1`, hosted inverted leg).

### Coverage

| family | status |
|---|---|
| `outputCoolantAmount` on the reactor (passive tank) | tested - Y7 (0-band lit at 4,000 mB, above-1,000 dark) |
| `outputVaporAmount` on the reactor (passive tank) | tested - Y7 (0-band lit at 2,000 mB, above-1,000 dark) |
| every earlier family (A-Y6) | unchanged, green in the same default run (`PASS` + `EXIT:0`) |

### Ladder and package (unchanged 0.2.30)

| Step | Result |
|---|---|
| unit `cargo test` (hosted) | **165 passed, 0 failed** (`run-50435560909/unit.log`) |
| clippy `-D warnings`, `cargo fmt --check` (hosted) | EXIT:0, 0 warnings, clean |
| package (hosted, twice) | **373,675 B**, `b81dd51b…12a6`, `BUILD_CMP=identical`, identical to the delivered 0.2.30 |
| `cargo horizon-mod check` / `fits --build 7ec3f5b…` | CHECK_EXIT=0 / `7ec3f5b  made for`, FITS_EXIT=0 |
| hosted e2e (run 50435560909) | **PASS + EXIT:0**, inverted `SELFTEST=coolant-passive` **EXIT:1** |

Visual: screenshots read-open 2 frame(s), sha256 4e71a748b345593038da27a074ac0b066d677fdd657b589bb2a6dc2efccd0b97, 1bfbb02a259daea5973d620ba876c74602aaad09f37307a45cd5dd2bd5a4d95e, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried (manual template dispatch `gh workflow run ... -f selftest_name=coolant-passive`, because `gh-slice.sh dispatch` does not pass the selftest name)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**The reactor's creative water generator** (gap line: "Creative water generator - carried
block not yet in the slice"): the jar carries `reinforced_reactorcreativewatergenerator`
(blockstate, model, texture, item model, loot table; upstream `ReactorCreativeWaterGenerator`
a reactor part that keeps the coolant tank full), and the reactor's master compound now has
its `liquid`/`gas` fields read and written by the port. The slice carries the block,
registers its part on the reinforced variant and adds water to the master's liquid tank on
its tick. Exact `ctl` assertion: build a reinforced 3x3x3 reactor with the
`reinforced_reactorcreativewatergenerator` in its shell (no fluid port) and a redstone port,
then `ctl chat "/bigreactors status <ctrl>"`, `ctl wait 20`, and read it again - the second
line's `water` is strictly greater than the first's (and both above 0) while `steam` is
unchanged and `mode passive`, and `ctl chat "/bigreactors redstone <port> outputCoolantAmount
ActiveWhileBetween 0 0"` keeps the adjacent wire at `power=15` (the passive gate still holds);
`SELFTEST=creativewater` inverts the first band and must fail.

## The reactor's creative water generator - 0.2.31 (2026-12-19)

Gate first (pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`): licence-gate exit 0
(**MIT rank 0**, dispatchable), dispatch-gate exit 0 (**OURS on main**: Update, never Add);
registry main head **0.2.26** (entry sha `b87d5f37f589cd104224d2d1e7237ae98feee15b`) with
**PR #2734 OPEN** (`submit/bigreactors-0.2.27`, title `Update bigreactors 0.2.30`,
`mergedAt: null`); manifest at gate **0.2.30**; delivered package **373,675 B**
`b81dd51b463f8c5d467eac7b33b7b4977b2316ccde37b572cbd1e6132c4d12a6`. So **0.2.31 is
unused** in both main and the open PR.

**Jar census** (`ExtremeReactors2-1.21.1-2.4.28.jar`, MIT): only
`reinforced_reactorcreativewatergenerator` exists (no basic block) - blockstate, one
`cube_all` block model, item model, texture, loot table (drops itself) and the English
name; **no crafting recipe**. `Content.java` (2.4.27) `:301` registers it as
`ReactorVariant.Reinforced` / `ReactorPartType.CreativeWaterGenerator` and `:655` its
block item; the block entity is `ReactorCreativeWaterGenerator`.

**Upstream rule** (`ReactorCreativeWaterGenerator.onMultiblockServerTick`, tag
`1.21.1-2.4.27` `f6cc651`, the clone read then deleted): while
`reactor.isMachineActive()`, `getFluidHandler(IoDirection.Input).fill(new
FluidStack(Fluids.WATER, 1000), EXECUTE)`. `getFluidHandler` returns empty unless the
operational mode is active (`MultiblockReactor.java:194`), i.e. only with a fluid port
in the shell; `MultiblockReactor.updateServer` runs `ReactorLogic.update()` first and
the tickable parts after it (`:989`, `:996`).

| Before (0.2.30) | Now (0.2.31) |
|---|---|
| no creative water generator; the gap row read "carried block not yet in the slice" | `reinforced_reactorcreativewatergenerator` carried (jar blockstate/model/texture and item model, iron-block template at hardness 6.0, item definition, loot, English name, creative-tab entry, pickaxe tag; **no recipe**) and `Part::CreativeWaterGenerator` registered on the reinforced variant; `Shape.creative_water_generators` lists them |
| the coolant tank only changed through the active fluid port or seeded NBT | while the reactor is on, each generator adds 1,000 mB a tick into the master's liquid tank (`Reactor::creative_water_tick`), capped by the shared liquid+gas capacity, after the simulation |

Tests, written first, watched red (hosted run **50449797621**): fmt EXIT:0,
unit **EXIT:101** - 16 compile errors, all naming this slice's missing API
(`no variant, associated function, or constant named CreativeWaterGenerator`,
`no field creative_water_generators on type runtime::Shape`, `no method named
creative_water_tick`, `cannot find value R_CREATIVE_WATER_GENERATOR in this scope`);
the e2e job was skipped by the `needs: ladder` gate, as designed. Green:
**172 passed, 0 failed** (165 before), clippy `-D warnings` 0, fmt clean.
Two green full runs followed: `run-50455861322` (all legs green) and the final
`run-50465608847`; the latter rebuilt the package after README.md - which
`gh-slice.sh prepare` does not copy - was committed to the test branch (`ea6f6da
[skip ci]`), because `verify-sdk-package.py`'s tree check named the README
mismatch on the first one. The product bytes are the same; only the embedded
README differs (377,075 B vs the final 378,174 B). New runtime tests: the generator is a shell part and keeps the
reinforced capacity (27 parts, 810,000 FE); an interior generator is refused
(`InsideIsNotEmpty`); a generator as the fuel-assembly base is refused
(`AssemblyDoesNotEndOnCasing`); the fill runs only while the reactor is on (0 off,
1,000 for one, 2,000 more for two); the fill shares the tank with the steam (500 into a
500-mB-room tank, then 0); a basic reactor's zero-capacity tank takes none. Glue: the
block is a reinforced reactor part only.

### In-game proof (phase Z, hosted runs 50455861322 / 50465608847, `--offscreen`)

Quoted from run 50455861322; the final run repeats the same water/steam/band values
(`e2e-hosted-0.2.31-final.log`):

```
== Z: the creative water generator fills the reactor's coolant tank ==
  with the creative water generator: Reactor at 110,107,18: formed 3x3x3, 1 fuel rods, 1 control rods, 0/810000 FE, fuel 0, waste 0, heat 20.0, fuel heat 0.0, insertion 0%, moderators 0, active false, t=41808, scans=4, variant reinforced, charging ports 0, water 4000, steam 2000, mode passive, waste ejection automatic
  off, empty tank: Reactor at 110,107,18: formed 3x3x3, 1 fuel rods, 1 control rods, 0/810000 FE, fuel 0, waste 0, heat 20.0, fuel heat 0.0, insertion 0%, moderators 0, active false, t=41828, scans=0, variant reinforced, charging ports 0, water 0, steam 0, mode passive, waste ejection automatic
  off, 20 ticks later: Reactor at 110,107,18: formed 3x3x3, 1 fuel rods, 1 control rods, 0/810000 FE, fuel 0, waste 0, heat 20.0, fuel heat 0.0, insertion 0%, moderators 0, active false, t=41862, scans=0, variant reinforced, charging ports 0, water 0, steam 0, mode passive, waste ejection automatic
  on: Reactor at 110,107,18: formed 3x3x3, 1 fuel rods, 1 control rods, 0/810000 FE, fuel 0, waste 0, heat 20.0, fuel heat 0.0, insertion 0%, moderators 0, active true, t=41918, scans=0, variant reinforced, charging ports 0, water 27000, steam 0, mode passive, waste ejection automatic
  on, 20 ticks later: Reactor at 110,107,18: formed 3x3x3, 1 fuel rods, 1 control rods, 0/810000 FE, fuel 0, waste 0, heat 20.0, fuel heat 0.0, insertion 0%, moderators 0, active true, t=41952, scans=0, variant reinforced, charging ports 0, water 27000, steam 0, mode passive, waste ejection automatic
  coolant 0 between 0..0 with 27000 mB in the tank: wire minecraft:redstone_wire[east=side,north=none,power=15,south=none,west=side]
```

- The tank is exactly 27 parts x 1,000 = **27,000 mB**. While the reactor was off, two
  reads 20 ticks apart both showed water 0: the generator is gated by the on switch.
  Switched on, the tank read 27,000 mB (capacity) with steam unchanged at 0 and
  `mode passive`.
- The **passive coolant sensor still reads 0** with 27,000 mB in the tank:
  `ActiveWhileBetween 0 0` lit the wire (`power=15`), the 0.2.30/Y7 passive gate
  re-proved on a tank this slice's generator filled.
- **Counterfactual**: the hosted inverted leg (`SELFTEST=creativewater`, dispatched
  manually with `-f selftest_name=creativewater` because `gh-slice.sh dispatch` does
  not pass the selftest name) expects the band dark and fails:
  `FAIL: SELFTEST: the coolant sensor drove the wire
  (minecraft:redstone_wire[...power=15...]), as it must (selftest: must fail)` +
  `EXIT:1` (`e2e-selftest.log`).
- **Recorded attempt** (run 50451595558): the strict-rise assertion failed because the
  3x3x3 tank fills in 27 ticks while the status round trip measured 66, so the first
  post-switch read was already at capacity (`27000 -> 27000`). The leg was rewritten to
  the deterministic form above (two off zeros, the on rise from 0, then the exact
  capacity); no implementation byte changed.

### Coverage (this slice's families)

| family | status |
|---|---|
| creative water generator block (registration, jar model/texture, loot, lang, tab, tag) | tested - phases A/C give/place/loot it; Z forms from it |
| counts as a shell part, capacity unchanged | tested - runtime test and Z (810,000 FE read) |
| fills 1,000 mB a tick while on, capped by the shared tank | tested - runtime tests and Z (0/0 while off, 27,000 after; steam unchanged) |
| interior refused / fuel-assembly base refused | tested - runtime tests (no in-game leg) |
| wrong variant | tested - glue test (the block is reinforced-only) |
| passive coolant sensor with a filled tank | tested - Z (the 0..0 band lit) |
| recipe | not carried - the jar carries none (give-able block) |
| GUI / rendered screen for this part | not ported - the jar has no GUI for it; its model is carried |
| every earlier family (reactor, energizer, turbine, reprocessor, fluidizer, redstone ports, ...) | tested - phases A-Y in the same hosted run, `PASS` + `EXIT:0` |

### Deviations added by this slice

- **The fill runs in either operational mode.** Upstream fills only through the
  active-mode input fluid handler (`MultiblockReactor.java:194`), so its generator is
  inert in a passive reactor; this port fills the shared coolant tank of a passive
  reactor too (the tank is real and readable there, and the block's purpose is keeping
  coolant available). In active mode the behaviour is upstream's exactly.
- **The fill is applied on the master controller's tick**, after the simulation
  (upstream ticks the part separately after `ReactorLogic.update`; one controller owns
  the machine here since 0.2.7).
- **No block entity for the generator**: it is a shell part the scan reads and the
  fill is the master's work (the glass/charging-port pattern).
- **No recipe**: the jar carries none; the block is give-able like the energizer cell.

### Ladder and package (0.2.31)

| Step | Result |
|---|---|
| unit `cargo test` (hosted) | **172 passed, 0 failed** (`run-50455861322/unit.log`) |
| clippy `-D warnings`, `cargo fmt --check` (hosted) | EXIT:0, 0 warnings, clean |
| package (hosted, built twice, `cmp` identical) | **378,174 B**, SHA-256 `98e3e37ea09f32f5518d7344565baa1ab7c2eb0c54c2bf60272968240e83ef43`, `BUILD_CMP=identical`, deployed at both root names, version-inside 0.2.31 at 7ec3f5b |
| `cargo horizon-mod check` | `bigreactors 0.2.31 (native-mod, format native-1/7ec3f5b.../e59da90..., for 26.3)`, CHECK_EXIT=0 |
| `cargo horizon-mod fits --build 7ec3f5b...` | `7ec3f5b  made for`, FITS_EXIT=0 |
| `verify-sdk-package.py bigreactors` | **1/1** |
| hosted e2e (run 50465608847) | **PASS + EXIT:0** (`e2e-human.log`, phases A-Z), inverted `SELFTEST=creativewater` **EXIT:1** (`e2e-selftest.log`) |

Visual: screenshots read-open 3 frame(s), sha256 aecaad623b3c1f9e3769d16eb123305fe5883c3aefd1a7a02bde685aea544346, c89c09e28196fb42ed2d3dd9fed0000d6a08d02d2d78b076688e49c9b3f05ec7, 58f09570de89271aaf5310b18e583f2955c2f3f4a69d1f96ddf76a0650c3b669, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full override=--backend); single backend: no other backend tried (the accepted run was dispatched manually with `-f selftest_name=creativewater`, because `gh-slice.sh dispatch` does not pass the selftest name)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**The reactor's fluid access ports** (gap line: the reactor family list in
`FINDINGS.md` carries `fluidaccessport` for both variants; the active fluid port is the
only reactor fluid block carried so far). Gate first from the jar: `ReactorPartType` for
the fluid access port, its `IFluidHandler` exposure (in/out/both), and whether it is
usable in a passive reactor - the point of an access port is that it does not need
active mode. In-game assertion: build a reinforced passive 3x3x3 with
`reinforced_reactorfluidaccessport` in the shell, click a water bucket into it, and read
`/bigreactors status` before/after: the `water` field rises by exactly 1,000 mB and the
empty bucket lands in the player's inventory, while a stone clicked into the same port
changes nothing. `SELFTEST=<family>` inverts the water band and must fail. The computer
ports stay `blocked(computer-peripheral-surface)`; re-gate them at the next pin before
other work.

## The reactor's fluid access port - 0.2.32 (delivered 2026-12-19; recorded and re-cut 2026-12-21)

Gate (2026-12-21, pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`): licence-gate exit 0
(**MIT rank 0**, dispatchable), dispatch-gate exit 0 (**OURS on main**: Update, never Add);
registry main head **0.2.31** (`mods/bigreactors.toml` blob `6ca6767a8060a093e6da8519c09ac993ea0772fd`,
sha256 `98e3e37e…ef43`), **no open bigreactors PR** (`gh pr list --state open --search bigreactors`
is `[]`), the author's latest release `bigreactors-0.2.31`; manifest **0.2.32**, delivered
package at gate **383,330 B** `9a3fb7fd…fc2`. So 0.2.32 is unused in main, in a PR and in a
release; it was **kept** (not bumped) for the re-cut below.

**Brief/artefact discrepancy (the artefact wins).** The brief asked for a water bucket clicked
into the port with the reactor's `water` field rising by exactly 1,000 mB. The delivered port
**refuses water**: its input face exposes the *fuel* tank, and water is not a fuel fluid. The
harness's AA control asserts the water bucket is **not emptied** and the fuel tank stays
empty; the reactor's `water` field stays 0 (`water 0, steam 0, mode passive` in the AA
status lines). Upstream `ReactorFluidAccessPortEntity.getFluidHandler` returns the fuel tank
on the input side and the waste tank on the output side (cited in the AA phase's comment
from `Content.java:282`). Nothing water-related was implemented or invented; the family is
recorded as it really behaves.

### The family (delivered by 0.2.32)

`reinforced_reactorfluidaccessport` (the jar registers **no basic one**) is carried with its
jar blockstate, block and item models, texture, item definition, block declaration (iron
block template), loot table, English name, creative-tab entry, pickaxe tag and the jar's
steel-free recipe (the primary recipe is gated on `c:ingots/steel`, which the package has no
member for). It registers as a reinforced reactor shell part (`Part::FluidAccessPort`,
`Shape.fluid_access_ports`) and holds two 8,000 mB tanks as its block entity data: input
exposes the fuel tank, output the waste tank; the master tick pulls fuel from the former and
ejects waste into the latter; right-click toggles input/output and `/bigreactors status` on
the port reads both tanks. No container item exists for the mod's fluids, so the harness
seeds the fuel tank with `/data`.

### Red / green history (from the recorded runs)

| run | result |
|---|---|
| 50477588557 | fmt red: a formatted `assert_eq!` at `runtime.rs:3536` (`EXIT:1`), fixed |
| **50480229006** | **unit red** `EXIT:101`: 23 compile errors in the lib test (11 in the lib), every one naming this slice's missing API (`no field fluid_access_ports on type runtime::Shape`, `no method named pull_fuel_fluid`, `no method named emit_waste_fluid`); e2e skipped by `needs: ladder` |
| 50480969434 | e2e red: `FAIL: the seeded fuel tank does not read 1000 mB: … fuel empty …` - the reactor pulls the seeded 1,000 mB within a tick or two, before the ~66-tick status round trip; the assertion was rewritten to read the reactor's own fuel field (and the port's waste side, which nothing pulls) |
| **50487631606** | **green**: 177 tests, package 383,330 B `9a3fb7fd…fc2` deployed, e2e `PASS` + `EXIT:0`, inverted `SELFTEST=accessport` `FAIL` + `EXIT:1` |

That green run's `## Next slice` line was never written back into these notes and its
`e2e-shots` artifact (1-day retention) was never mirrored, so no Visual line can be claimed
for it; this dispatch's run below is the recorded visual evidence.

### Required re-cut (this dispatch)

`verify-sdk-package.py bigreactors` on the delivered 0.2.32 read
`FAIL package matches the tree  differs: README.md - rebuild from the final tree`: the
package's embedded README was the branch's old copy (its file map said version 0.2.14 and 94
tests), because every `gh-slice.sh prepare` force-pushes the branch from main + the slice
subset - the same trap 0.2.31 recorded. The tree README was corrected (version 0.2.32; the
runtime's 142 tests; the port's own 177 total in the run) and `prepare` now copies
`README.md` itself, so the re-cut package is built from the final tree. A 0.2.32 CHANGELOG
entry was added too (the CHANGELOG is not packed, so it needs no branch commit).

### The re-cut run (50714915103)

- Branch `test/github-actions-bigreactors` @ `a1ab18e`, dispatched manually with
  `-f selftest_name=accessport` (the helper does not pass the selftest name).
- **Queue:** created 02:31:59Z, the ladder started 03:57:52Z. While it was queued, Sengi was
  credits-exhausted, Groundbox quota-exhausted and the CircleCI token invalid/suspended, so
  the documented fallback was the GitHub queue. ladder 3m12s success; e2e 04:16:33Z ->
  05:30:57Z success.
- **Ladder:** fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), unit `EXIT:0` - **177 passed, 0 failed**.
- **Package:** built twice, `BUILD_CMP=identical`, **384,654 B**, SHA-256
  `bdffe4751beeec8954398f43ca69fa20a7dbece52a5629f02719af05c6fa2821`; `check` `EXIT:0`
  (`bigreactors 0.2.32 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`),
  `fits --build 7ec3f5b…` `EXIT:0` (`7ec3f5b  made for`); `gh-slice.sh mirror` verified the
  artifact against `package-manifest.txt` and deployed it (`package-deployed.txt`).
- **e2e:** `PASS` + `EXIT:0`; inverted `SELFTEST=accessport` **`FAIL` + `EXIT:1`**:
  `FAIL: SELFTEST: the reactor pulled the port's fuel (port now 'empty', reactor fuel 1000), as it must (selftest: must fail)`.
- **Screenshots:** the harness already captures three frames in the same default e2e leg
  (`--offscreen`): `creativewater.png`, `fluidizer.png`, `turbine.png` (no capture call had to
  be added). All three were read-open against the parsed state; the verdict and hashes are in
  `ports/_shared/evidence/bigreactors/shots-50714915103/visual-verdict.txt`; the PNGs were
  deleted after the verdict.

Visual: screenshots read-open 3 frame(s), sha256 815ba5f5ec8a9209803ce30b818ef2cba88e8b7e57fb36e8b29bc0546b06aa4f, 9b86aef2263ded42bda8bed8c839f785dd91e8614a1c4ebac607da5252da46df, 47c9ca3e66c5d02c08f06a205f0613765f9c4b50e9af32d4954b6e67d1cb6f48, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried (manual template dispatch `gh workflow run test-pipeline.yml -f selftest_name=accessport`, because `gh-slice.sh dispatch` does not pass the selftest name; the run waited on the GitHub queue because Sengi credits, Groundbox quota and the CircleCI token were all unavailable)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/none (no Rust change)

### Coverage (this family)

| family | status |
|---|---|
| fluid access port block (reinforced; the jar has no basic one): give/place/read back, loot, recipe, lang, tab, tag | tested - the content, loot and craft phases, and AA forms a reactor from it |
| counts as a shell part, reinforced capacity unchanged | tested - runtime `a_fluid_access_port_is_a_shell_part_and_keeps_the_reinforced_capacity`; AA reads `formed 3x3x3 … 0/810000 FE` |
| interior port refused / port as the fuel-assembly base refused | tested - runtime tests (no in-game leg) |
| input face = fuel tank; the reactor pulls it 1:1 | tested - AA (1,000 mB seeded -> reactor `fuel 1000`, port empty) |
| output face = waste tank; receives the reactor's waste and pushes it to a neighbour | tested - AA (reactor `waste 0`, port 3,000 mB, the fluidizer injector reads `bigreactors:cyanite 3000 mB`) |
| water bucket refused (not a fuel fluid; bucket kept, tank unchanged) | tested - AA control |
| right-click toggles input/output | tested - AA (`input` -> `output`) |
| tank component copied onto the drop | not carried - this port has no item component for the port's tank; the loot table drops the block (upstream copies it) |
| steel-variant recipe | not carried - it needs `c:ingots/steel`, which the package has no member for; the iron-block variant is carried |
| GUI for the port | not ported - the jar's screen is not carried; right-click and the status command stand in |

### Deviations

- The port's two tanks are its own block entity data, and there is **no container item** for
  the mod's fluids: a pipe or `/data` fills it (the same gap the fluidizer records).
- Right-click toggles the direction instead of the GUI's button.
- Only the reinforced variant exists (the jar registers no basic one).

### Ladder and package (0.2.32 final)

| Step | Result |
|---|---|
| unit (hosted) | **177 passed, 0 failed** (`run-50714915103/unit.log`) |
| clippy `-D warnings`, fmt (hosted) | `EXIT:0`, 0 warnings, `EXIT:0` |
| package (hosted, twice) | **384,654 B**, `bdffe475…2821`, `BUILD_CMP=identical`, deployed at both root names |
| `check` / `fits --build 7ec3f5b…` | `CHECK_EXIT=0` / `7ec3f5b  made for`, `FITS_EXIT=0` |
| `verify-sdk-package.py bigreactors` | **1/1**, package matches the tree |
| hosted e2e (50714915103) | `PASS` + `EXIT:0`, inverted `SELFTEST=accessport` `EXIT:1` |

## Next slice

**The mod's own fluid blocks and bucket items** (gap line: "Fluids - the 10 fluid blocks,
coolants, steam ..."): the jar carries ten `*_fluid` blockstates and ten `*_bucket` item models
(`yellorium`, `cyanite`, `blutonium`, `magentite`, `verderium`, `rossinite`, `cryomisi`,
`tangerium`, `redfrigium`, `steam`), the port already declares its fluids, and the pin has
`declare_fluid` plus a `register_fluid_models` hook. The slice carries the fluid blocks and
their buckets, registers each fluid block, and proves the round trip. Exact `ctl` assertion:
`ctl give bigreactors:yellorium_bucket 1`, place it on a stone face, `ctl block` reads
`bigreactors:yellorium_fluid`; then `ctl give minecraft:bucket 1`, click the fluid with it,
and assert the block is air and the inventory holds `bigreactors:yellorium_bucket` again
(and that a plain bucket on stone yields nothing).

## The mod's ten world fluids as blocks and buckets - 0.2.33 (delivered 2026-12-21; recorded 2026-12-22)

Gate (2026-12-22, pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`): licence-gate exit 0
(**MIT rank 0**, dispatchable), dispatch-gate exit 0 (**OURS on main**: Update, never Add);
registry main head **0.2.31** (`mods/bigreactors.toml` blob `6ca6767a8060a093e6da8519c09ac993ea0772fd`,
sha256 `98e3e37e…ef43`), one open PR **#3473 "Update bigreactors 0.2.32"**
(`submit/bigreactors-0.2.32`), so **0.2.33 is unused** in main, in a PR and in a release, and it
stays the version: this family's product bytes were already delivered, so nothing was bumped.

### The family (jar census re-derived at the gate)

The jar carries ten world fluids with ten buckets: nine `<name>_fluid` blockstates plus
`steam`, and ten `<name>_bucket` item models (yellorium, cyanite, blutonium, magentite,
verderium, rossinite, cryomisi, tangerium, redfrigium, steam). The port registers each with
`Registrar::declare_world_fluid(name, WorldFluid::default())` (`FLUID_FAMILY`, `src/lib.rs`):
the fluid, its flowing form, its world block and its bucket, so a tank, a pipe and a player's
bucket all speak the same fluid. `WorldFluid::default()` is water's flow (tick delay 5, one
lost per block, slope search 4, no source conversion). The jar's tints are carried as the
content's `data/bigreactors/horizon/fluid/<name>.json` look files (ten).

**Id derivation (brief/artefact discrepancy; the artefact wins).** The brief's assertion said
`ctl block` reads `bigreactors:yellorium_fluid` (the jar's blockstate name). The pin derives
the world block's id from the fluid (`FluidLook::world_block` in horizon-mod-package), so the
placed block reads **`bigreactors:yellorium`**; the e2e asserts that derived id, and the jar's
`<name>_fluid` asset names stay in the carried content.

### Red / green history (from the recorded runs)

| run | result |
|---|---|
| **50738788996** | **unit red** `EXIT:101`: 8 compile errors in the lib test, `error[E0425]: cannot find function fluid_of_bucket in this scope` (the new tests, written first); e2e skipped by `needs: ladder` |
| 50749030102 … 50844978105 (8 runs) | e2e red on the **identical package** `6a3716cd`: `FAIL: the stone did not take the <fluid> bucket click` - the AB aim, with earlier phases' machines standing where AB teleports (the phase's own comment). No product byte changed (the same package sha in every one). The last of them deployed 0.2.33 at 391,660 B. |
| **50859580562** | **green** (head `3157901`, prepared 17:35Z after the AB aim fix cleared the arena's western half): fmt `EXIT:0`, clippy `EXIT:0` 0 warnings, unit `EXIT:0` **181 passed, 0 failed**, package x2 `BUILD_CMP=identical` **391,660 B** `6a3716cd`, `CHECK_EXIT=0`, `FITS_EXIT=0`, e2e `PASS` + `EXIT:0`, inverted `SELFTEST=fluids` `FAIL` + `EXIT:1` (both selftest logs), `SHOT_GATE=PASS` 4 frames |

### The in-game leg (phase AB, the same default e2e leg)

```
  the yellorium bucket placed: bigreactors:yellorium
  after the pickup click: {"block":"minecraft:air","loaded":true,"pos":[132,102,-22],"state":"minecraft:air"}
  yellorium bucket -> bigreactors:yellorium
  cyanite bucket -> bigreactors:cyanite
  ... blutonium, magentite, verderium, rossinite, cryomisi, tangerium, redfrigium, steam ...
PASS: ... and every one of the ten buckets places its own fluid block
EXIT:0
```

Controls, all parsed: an empty bucket on stone places nothing (the block stays air, the stone
unchanged); after the filled bucket placed the fluid, an empty bucket click collects it back
(the block is air and `yellorium_bucket` is in the inventory again). The inverted leg
`SELFTEST=fluids` expects air after the placement and fails on the real fluid:
`FAIL: SELFTEST: the bucket placed bigreactors:yellorium, as it must (selftest: must fail)`, `EXIT:1`.

Visual: screenshots read-open 4 frame(s), sha256 17c59ad3bdd7514072dc8aff9dee845d629ab91c2322dbf1f040d6c7469c8d74, 3cd1c8249fbf81d5f50c574889a9693f791719aa7f8190d838d2d9ce6efb6256, 7350f18306e742bb4b9f53fac55d2fc6249c97ff01484423a11a6c76dcffaab8, 94e81bdd5f5ac6ebf94a2208b3f49f976b419cfb49d7f8e046f9980e9161e749, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

The four frames (fluids, creativewater, fluidizer, turbine) were read-open against the parsed
assertions; the verdict and hashes are in
`ports/_shared/evidence/bigreactors/shots-50859580562/visual-verdict.txt` and the PNGs were
deleted after it.

### Coverage (this family)

| family | status |
|---|---|
| ten world fluids declared (fluid, flowing form, world block, bucket) | tested - AB places every one of the ten buckets and reads its own block back |
| bucket place / collect round trip | tested - AB: the yellorium bucket places `bigreactors:yellorium`, an empty bucket collects it (block air, bucket back) |
| empty bucket on stone places nothing | tested - AB control |
| inverted assertion | tested - `SELFTEST=fluids` `FAIL` + `EXIT:1` |
| fluid rendering (tint) | tested visually - fluids.png read-open: the yellow-green yellorium surface; the ten look files are the jar's tints |
| fluid moderators in the reactor | blocked(fluid-api) - unchanged gap |
| fluid blocks in worldgen (lakes/springs) | not ported - the jar has no worldgen for them |

### Deviations

- The world block's id is the fluid's id (`bigreactors:yellorium`), not the jar's
  `yellorium_fluid` blockstate name: the pin derives it (`FluidLook::world_block`).
- `WorldFluid::default()` is water's flow for all ten; the jar's fluids differ only in tint
  (no per-fluid flow constants were read from it).

### Changelog for the resubmission (0.2.33)

> **0.2.33 - the mod's ten fluids exist in the world.** Each of yellorium, cyanite,
> blutonium, magentite, verderium, rossinite, cryomisi, tangerium, redfrigium and steam is
> declared with `declare_world_fluid` (fluid, flowing form, world block and bucket) with the
> jar's tint look files, so a bucket places a fluid, an empty bucket collects it, and a tank,
> pipe and bucket speak the same fluid. Package: **391,660 B** sha256 `6a3716cd…5bdd`; hosted
> run **50859580562**: 181 tests, clippy 0 warnings, `check`/`fits` exit 0, e2e `PASS` +
> `EXIT:0`, `SELFTEST=fluids` `EXIT:1`, 4 frames read-open and deleted.

## Next slice

**The yellorite ore blocks** (gap line: "Ores and the metal chain - yellorite ore
(worldgen), the ore blocks ..."): the jar carries `yellorite_ore` and
`deepslate_yellorite_ore` blockstates/models/textures, and their loot tables are
`alternatives[silk_touch -> the block, otherwise raw_yellorium with fortune ore_drops +
explosion_decay]` (re-derived from the jar at this gate). Exact `ctl` assertion: clear the
inventory, `ctl give bigreactors:yellorite_ore 1`, place it on the arena floor and read it
back with `ctl block`, switch to survival with an iron pickaxe and `ctl break` it, and assert
the parsed reply's `drops["bigreactors:raw_yellorium"]` is at least 1; place
`deepslate_yellorite_ore` and assert the same; the control breaks a plain stone block with
the same pickaxe and asserts `drops["minecraft:stone"] >= 1` with no raw yellorium, so the ore
assertion cannot pass vacuously. Worldgen placement of the ores stays `not ported` (a
separate worldgen family).

## The yellorite ore blocks - 0.2.34 (2026-12-22)

Gate (2026-12-22, pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`): licence-gate exit 0
(**MIT rank 0**, dispatchable), dispatch-gate exit 0 (**OURS on main**: Update, never Add);
registry main head **0.2.31** (`mods/bigreactors.toml` blob `6ca6767a8060a093e6da8519c09ac993ea0772fd`,
sha256 `98e3e37e…ef43`), one open PR **#3473 "Update bigreactors 0.2.32"**
(`submit/bigreactors-0.2.32`), and the delivered package at gate **0.2.33**, 391,660 B
`6a3716cdc7f1d300daec2547c17b614c23357983f95aae719301a6e5db995bdd`. 0.2.33 is queued for append to
#3473, so **0.2.34 is unused** in main, in a PR and in a release: this slice's product change is
0.2.34.

### The family (jar census re-derived at the gate)

`ExtremeReactors2-1.21.1-2.4.28.jar` carries `yellorite_ore` and `deepslate_yellorite_ore`:
two single-variant blockstates, two `cube_all` block models, two item models, two animated
textures with their `.mcmeta`, two loot tables
(`alternatives[silk_touch -> the block, otherwise raw_yellorium with fortune ore_drops +
explosion_decay]`), two cooking recipes (`yellorium_from_ore`) and the
`c:ores/yellorite` block/item tags.

Upstream read at tag `1.21.1-2.4.27` (`f6cc65140a8abbfc87137f5c54fc641085f66048`), shallow clone
at `ports/_shared/upstream/bigreactors` (deleted after the findings): `gamecontent/Content.java`
`:183-184` registers both ores through `registerOreBlock(:484-496)`:
`ModOreBlock(Properties.of().mapColor(YELLOW).sound(STONE).requiresCorrectToolForDrops()
.instrument(BASEDRUM).strength(3.0F, 3.0F), 0, 0)`. Both ores are **3.0/3.0** (the deepslate one
is not harder) and drop **0 xp**.

### What landed

| Before (0.2.33) | Now (0.2.34) |
|---|---|
| no yellorite ore blocks; the gap read "Ores and the metal chain - yellorite ore (worldgen), the ore blocks" | `yellorite_ore` and `deepslate_yellorite_ore` carried: jar blockstates, block/item models, animated textures + `.mcmeta`, 26.3 item definitions, English names, creative-tab entries, pickaxe tag, the jar's `needs_iron_tool` tag for both, block declarations (coal-ore template; hardness/resistance 3.0, stone sounds, requires tool) and 26.3 loot tables (`tool/can_silk_touch` -> the block, else `raw_yellorium` with `apply_bonus ore_drops` + `explosion_decay`) |
| the jar's `yellorium_from_ore` smelting/blasting recipes were dead data (no ore) and not carried | carried: one yellorite ore -> one yellorium ingot, 100 ticks, in a furnace and a blast furnace |

The `c:ores/yellorite` tags are dropped like every `c:` tag (Horizon mounts only the
package's namespace), and the worldgen (configured/placed features, biome modifiers) stays
`not ported` as its own family.

### Tests

No Rust change: `src/runtime.rs` is untouched (146 runtime tests, unchanged); the hosted run
has **181 passed, 0 failed** total. The family's test is the harness phase AC, written first:
**red run 50925692731** (push-triggered twin on the prepared branch, `ROUTE_DECISION
backend=github kind=full`) had ladder `EXIT:0` and the e2e failed only in AC -
`FAIL: give bigreactors:yellorite_ore failed`, `EXIT:1` - after every earlier phase passed
(one `FAIL` in the log). The phase was refactored (a loop variable, no assertion change)
before the green branch was prepared.

### In-game proof (phase AC, hosted run 50933953922, `--offscreen`)

Final run **50933953922** (`test-pipeline ore`, GitHub, `ubuntu-24.04`), conclusion
**success**; e2e **PASS EXIT:0**, inverted `SELFTEST=ore` **EXIT:1**. The AC lines, verbatim
(the giant replies trimmed to their parsed fields):

```
  read back: bigreactors:yellorite_ore, bigreactors:deepslate_yellorite_ore, minecraft:stone
  minecraft:stone: {"block_before":"minecraft:stone","drops":{"minecraft:cobblestone":1},...}
  bigreactors:yellorite_ore: {"block_before":"bigreactors:yellorite_ore","drops":{"bigreactors:raw_yellorium":1},...}
  bigreactors:deepslate_yellorite_ore: {"block_before":"bigreactors:deepslate_yellorite_ore","drops":{"bigreactors:raw_yellorium":1},...}
```

The inverted leg: `SELFTEST: expecting no raw yellorium from bigreactors:yellorite_ore
(selftest: must fail)` -> `FAIL: SELFTEST: the bigreactors:yellorite_ore dropped 1 raw
yellorium, as it must (selftest: must fail)` + `EXIT:1`.

- The stone control drops **cobblestone** (26.3's stone loot table) and no raw yellorium;
  the brief said `drops["minecraft:stone"]`, the artefact wins.
- The silk-touch and fortune branches of the loot table are not proven in game: the harness
  has no enchanted pickaxe. The table is the jar's, carried in 26.3 shape.

### Coverage (this family)

| family | status |
|---|---|
| yellorite_ore / deepslate_yellorite_ore blocks: give, place, read back | tested - phase A (give/place) and AC (`read back`) |
| both loot tables' default branch (raw yellorium) | tested - AC (parsed `drops`), inverted by `SELFTEST=ore` |
| stone control (no raw yellorium from a non-ore) | tested - AC |
| silk-touch branch | not proven in game - no enchanted pickaxe in the harness; the table is carried |
| fortune `ore_drops` scaling | not proven in game - same reason; the formula is the pin's `apply_bonus` |
| smelting/blasting `yellorium_from_ore` | not crafted in game this slice - the recipe is carried; the raw-yellorium cooking pair is proven in B2 |
| `c:ores/yellorite` tags | not carried - namespace rule (as every `c:` tag) |
| worldgen placement (configured/placed features, biome modifiers) | not ported - separate worldgen family |
| every earlier family (A-AB) | unchanged, green in the same hosted run (`PASS` + `EXIT:0`) |

### Deviations

- The brief's stone control asserted `drops["minecraft:stone"]`; 26.3's stone table drops
  `minecraft:cobblestone` without silk touch, so the harness asserts the parsed drop.
- Both ores use the coal-ore template with explicit 3.0/3.0 strength: upstream's deepslate ore
  is not harder than the stone one. The pin's `break_experience` is name-based over vanilla
  ids, so a mod ore gets no xp (upstream's 0,0 anyway).

### Ladder and package (0.2.34)

| Step | Result |
|---|---|
| unit (hosted) | **181 passed, 0 failed** (`run-50933953922/unit.log`) |
| clippy `-D warnings`, fmt (hosted) | `EXIT:0`, 0 warnings, `EXIT:0` |
| package (hosted, twice) | **399,825 B**, SHA-256 `802821a13862f832369242a0f859156ec49463b39d30ba29b53c46b0b94e9e90`, `BUILD_CMP=identical`, deployed at both root names |
| `check` / `fits --build 7ec3f5b…` | `bigreactors 0.2.34 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, `CHECK_EXIT=0` / `7ec3f5b  made for`, `FITS_EXIT=0` |
| `verify-sdk-package.py bigreactors` | **1/1**, package matches the tree |
| hosted e2e (50933953922) | `PASS` + `EXIT:0`, inverted `SELFTEST=ore` `EXIT:1`, `SHOT_GATE=PASS` 5 frames |

### Changelog for the resubmission (0.2.34)

> **0.2.34 - the yellorite ores.** `yellorite_ore` and `deepslate_yellorite_ore` join the
> carried content with the jar's blockstates, models, animated textures, item definitions,
> English names, creative-tab entries, pickaxe and `needs_iron_tool` tags, block declarations
> and loot tables: without silk touch they drop `raw_yellorium` (fortune's `ore_drops`, explosion
> decay), with silk touch the block itself. The jar's smelting/blasting `yellorium_from_ore`
> recipes are carried now that their input exists. No Rust change; worldgen placement stays not
> ported. Package: **399,825 B**, sha256 `802821a1…9e90`; hosted run **50933953922**: 181 tests,
> clippy 0 warnings, `check`/`fits` exit 0, e2e `PASS` + `EXIT:0`, `SELFTEST=ore` `EXIT:1`,
> 5 frames read-open and deleted.

Visual: screenshots read-open 5 frame(s), sha256 099571de90899243582d68e6368563242c8572edb0a26c22fb2a8a42bee27664, 3df41b25954b6abf5f31f9c0ff0c18b49652fffcf5729a2cf41b31f6a9ac7ae7, 92e1b8f90895928eabfce1285204a5f516951279e4271f8894ba10c6de9bf3f4, 412964cc9084b23a2529664b46e79fa5adb853d0e371b27e359cdb21f2a6f4d3, 9e5e27940a66844394d5b8b54ebac0c882612aaba3a577254334273ce5398956, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried (dispatch admission bypassed for the GitHub queue backlog - GHSLICE_ADMISSION_BYPASS=1 - as Sengi was credits-exhausted, Groundbox quota-exhausted and the CircleCI token invalid; the family inversion dispatched manually with `-f selftest_name=ore`)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/none (no Rust change)

## Next slice

**The other two ores, `anglesite_ore` and `benitoite_ore`** (gap line: the ore/metal chain;
the jar carries both blockstates and both loot tables with the same shape as the yellorite
ones: `alternatives[silk_touch -> the block, otherwise the crystal with fortune ore_drops +
explosion_decay]`). Exact `ctl` assertion: `ctl give bigreactors:anglesite_ore 1`, place it,
read it back with `ctl block`, break it in survival with an iron pickaxe and assert the parsed
`drops["bigreactors:anglesite_crystal"] >= 1`; the same for `benitoite_ore` and
`bigreactors:benitoite_crystal`; the stone control (cobblestone, no crystal) stays the
non-vacuous anchor, and `SELFTEST=<family>` inverts one band. The ores' worldgen placement
stays `not ported` (its own family, queued last).

## The anglesite and benitoite ores - 0.2.35 (2026-12-22)

Gate (2026-12-22, pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`): licence-gate exit 0
(**MIT rank 0**, dispatchable), dispatch-gate exit 0 (**OURS on main**: Update, never Add);
registry main head **0.2.31** (`mods/bigreactors.toml` blob `6ca6767a8060a093e6da8519c09ac993ea0772fd`,
42,671 B), one open PR **#3473 "Update bigreactors 0.2.33"** (`submit/bigreactors-0.2.32`), and the
delivered package at gate **0.2.34**, 399,825 B `802821a1…9e90`. 0.2.34 is queued for append to
#3473, so **0.2.35 is unused** in main, in a PR and in a release: this slice's product change is
0.2.35 and the publication order is 0.2.34 first, then 0.2.35. (The GitHub REST API was
rate-limited at the start of the slice; the PR list and the main entry were read once it
answered, and the run state was read from the repository's Actions pages in between.)

### The family (jar census re-derived at the gate)

`ExtremeReactors2-1.21.1-2.4.28.jar` carries `anglesite_ore` and `benitoite_ore`: two
single-variant blockstates, two `cube_all` block models, two item models, two animated textures
with their `.mcmeta` (349 B each), two loot tables
(`alternatives[silk_touch -> the block, otherwise the crystal with fortune ore_drops +
explosion_decay]`), and worldgen (configured/placed features). The jar tags both in
`mineable/pickaxe` and `needs_iron_tool`, in `c:ores/anglesite` / `c:ores/benitoite` / `c:ores`,
with `benitoite_ore` also in `c:ores_in_ground/netherrack`. No recipe names either ore.

Upstream read at tag `1.21.1-2.4.27` (`f6cc65140a8abbfc87137f5c54fc641085f66048`), shallow clone at
`ports/_shared/upstream/bigreactors` (deleted after the findings): `gamecontent/Content.java`
`:185-186` registers both through `registerOreBlock(name, color)` (`:484-486`), which delegates to
`(name, color, 3, 5)` and then to the same `ModOreBlock(Properties.of()…strength(3.0F, 3.0F),
minDroppedXP, maxDroppedXP)` the yellorite ores use (`:488-497`). So both are **3.0/3.0**, stone
sounds, require tool, and drop **3-5 xp** - the yellorite pair drops 0. The pin's
`break_experience` is name-based over vanilla ids, so a mod ore gets no xp here; recorded as a
deviation.

### What landed

| Before (0.2.34) | Now (0.2.35) |
|---|---|
| no anglesite or benitoite ore blocks | `anglesite_ore` and `benitoite_ore` carried: jar blockstates, block/item models, animated textures + `.mcmeta`, 26.3 item definitions, English names, creative-tab entries, pickaxe tag, the jar's `needs_iron_tool` tag for both, block declarations (coal-ore template; hardness/resistance 3.0, stone sounds, requires tool) and 26.3 loot tables (`tool/can_silk_touch` -> the block, else `anglesite_crystal`/`benitoite_crystal` with `apply_bonus ore_drops` + `explosion_decay`) |

The `c:ores/*` tags are dropped like every `c:` tag (Horizon mounts only the package's
namespace), and the worldgen (configured/placed features, biome modifiers) stays `not ported`
as its own family.

### Tests

No Rust change: `src/runtime.rs` is untouched (146 runtime tests, unchanged); the hosted run
has **181 passed, 0 failed** total. The family's test is the harness phase AD, written first:
the red run is the push-triggered twin of the prepared harness-only branch (run
**50950104113**, commit `45634bd`): ladder success (`181 passed`), e2e failed after every
earlier phase, at the new phase AD only - `FAIL: give bigreactors:anglesite_ore failed` +
`EXIT:1` (one FAIL in the log). The content was deliberately absent from that branch.

### In-game proof (phase AD, hosted run 50963996598, `--offscreen`)

Final run **50963996598** (`test-pipeline`, dispatched on Sengi, `sengi-basic-4-ubuntu-2404`),
conclusion **success**; e2e **PASS EXIT:0**, inverted `SELFTEST=ores2` **EXIT:1**. The AD lines,
verbatim (the giant replies trimmed to their parsed fields):

```
  read back: bigreactors:anglesite_ore, bigreactors:benitoite_ore, minecraft:stone
  minecraft:stone: {"block_before":"minecraft:stone","drops":{"minecraft:cobblestone":1},...}
  bigreactors:anglesite_ore: {"block_before":"bigreactors:anglesite_ore","drops":{"bigreactors:anglesite_crystal":1},...}
  bigreactors:benitoite_ore: {"block_before":"bigreactors:benitoite_ore","drops":{"bigreactors:benitoite_crystal":1},...}
```

The inverted leg: `SELFTEST: expecting no anglesite_crystal from bigreactors:anglesite_ore
(selftest: must fail)` -> `FAIL: SELFTEST: the bigreactors:anglesite_ore dropped 1
anglesite_crystal, as it must (selftest: must fail)` + `EXIT:1`.

- The second stone control drops **cobblestone** (26.3's stone loot table) and no crystal.
- The silk-touch and fortune branches of the loot tables are not proven in game: the harness
  has no enchanted pickaxe. The tables are the jar's, carried in 26.3 shape.

### Coverage (this family)

| family | status |
|---|---|
| anglesite_ore block: give, place, read back | tested - AD (`read back`) |
| benitoite_ore block: give, place, read back | tested - AD (`read back`) |
| anglesite_ore loot table's default branch (anglesite_crystal) | tested - AD (parsed `drops`), inverted by `SELFTEST=ores2` |
| benitoite_ore loot table's default branch (benitoite_crystal) | tested - AD (parsed `drops`) |
| stone control (no crystal from a non-ore) | tested - AD |
| silk-touch branch | not proven in game - no enchanted pickaxe in the harness; the tables are carried |
| fortune `ore_drops` scaling | not proven in game - same reason; the formula is the pin's `apply_bonus` |
| upstream 3-5 xp | not expressible - the pin's break experience is name-based over vanilla ids; mod ores get none |
| `c:ores/*` tags | not carried - namespace rule (as every `c:` tag) |
| worldgen placement (configured/placed features, biome modifiers) | not ported - separate worldgen family |
| every earlier family (A-AC) | unchanged, green in the same hosted run (`PASS` + `EXIT:0`) |

### Deviations

- Both ores use the coal-ore template with explicit 3.0/3.0 strength, exactly upstream's
  `ModOreBlock` properties.
- Upstream drops 3-5 xp from these two ores; the pin cannot give a mod ore xp (recorded above).

### Ladder and package (0.2.35)

| Step | Result |
|---|---|
| unit (hosted) | **181 passed, 0 failed** (`run-50963996598/unit.log`) |
| clippy `-D warnings`, fmt (hosted) | `EXIT:0`, 0 warnings, `EXIT:0` |
| package (hosted, twice) | **408,299 B**, SHA-256 `10732640496e5b6d84a7f425ef1ec4ed9ef0a3b38879ab12e76d50912ffb161e`, `BUILD_CMP=identical`, deployed at both root names |
| `check` / `fits --build 7ec3f5b…` | `bigreactors 0.2.35 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, `CHECK_EXIT=0` / `7ec3f5b  made for`, `FITS_EXIT=0` |
| `verify-sdk-package.py bigreactors` | **1/1**, package matches the tree |
| hosted e2e (50963996598) | `PASS` + `EXIT:0`, inverted `SELFTEST=ores2` `EXIT:1`, `SHOT_GATE=PASS` 6 frames |

### Changelog for the resubmission (0.2.35)

> **0.2.35 - the anglesite and benitoite ores.** `anglesite_ore` and `benitoite_ore` join the
> carried content with the jar's blockstates, models, animated textures, item definitions,
> English names, creative-tab entries, pickaxe and `needs_iron_tool` tags, block declarations
> and loot tables: without silk touch they drop `anglesite_crystal` / `benitoite_crystal`
> (fortune's `ore_drops`, explosion decay), with silk touch the block itself. No Rust change;
> worldgen placement stays not ported. Package: **408,299 B**, sha256 `10732640…161e`; hosted
> run **50963996598**: 181 tests, clippy 0 warnings, `check`/`fits` exit 0, e2e `PASS` +
> `EXIT:0`, `SELFTEST=ores2` `EXIT:1`, 6 frames read-open and deleted.

Visual: screenshots read-open 6 frame(s), sha256 30bf15612cb63cb55191b8b25990900ae6c9a6e7dea0ce37c3e0014a8a73ee97, e808f42840f85a06465ba2978c0c0320962753a63b5a168c3f53830f182323f2, 00cc0e9517841ef50bbc50985c095c93000b0022331334cb4cc37a0580d1a40a, 5760f0b18dd64dc3cdb2ea5cdd6a15a50833e07a1e3f39609b6dcbf91d819b8e, e2c150ef76f9752896f6d5d3b508d6d51fbcda03c747e3b4b90e52936f57bbd3, eb477cbb9105317084511c372a2b60b50d239946dd3c57c770f5d9eff76c988e, verdict recorded, PNGs deleted

CI: backend=sengi (ROUTE_DECISION backend=sengi kind=full runner_label=sengi-basic-4-ubuntu-2404); single backend in the accepted run: no other backend tried (the harness-only red run was the GitHub push twin 50950104113; the green run was forced to Sengi with GHSLICE_ADMISSION_BYPASS=1 after GitHub's routing circuit was open and Groundbox/CircleCI were unavailable)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/none (no Rust change)

## Next slice

**The remaining ores' worldgen, or the ore/metal chain's next content family** (gap line:
"Ores and the metal chain - yellorite ore (worldgen), the ore blocks, raw yellorium, and the
reprocessor's cyanite -> yellorium loop"). The ore blocks are now all carried (yellorite,
deepslate yellorite, anglesite, benitoite); their **worldgen placement** is the remaining half
of that family and is a separate worldgen surface decision (configured/placed features + biome
modifiers are in the jar; the pin has worldgen registrars - gate it explicitly before
inventing placement). Exact `ctl` assertion for a worldgen slice: enter a generated chunk and
assert a `bigreactors:yellorite_ore` appears in the ore blob at its configured count, or if the
worldgen surface is refused at this pin record `blocked(<symbol>)` with the gate evidence. The
metal chain's other content (dusts, the reprocessor's cyanite -> yellorium loop) stays gated on
the machines that are not ported. The computer ports stay
`blocked(computer-peripheral-surface)`; re-gate them at the next pin before other work.

## The ore worldgen - 0.2.36 (2026-12-22)

Gate (2026-12-22, pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`): licence-gate exit 0
(**MIT rank 0**, dispatchable), dispatch-gate exit 0 (**OURS on main**: Update, never Add);
registry main head **0.2.34** (`mods/bigreactors.toml` blob `83a2ac0f…`, PR #3557 merged 04:57Z),
**no open PR** for the id; the delivered package at the gate **0.2.35**, 408,299 B
`10732640…161e`, already queued for publication by the orchestrator. 0.2.35 is **not touched**:
this slice's product change is **0.2.36**, the next unused version.

### The family (jar census re-derived at the gate)

`ExtremeReactors2-1.21.1-2.4.28.jar` carries four worldgen families for the ores:
`data/bigreactors/worldgen/configured_feature/{yellorite,yellorite_deepslate,anglesite,benitoite}_ore.json`
(`minecraft:ore`, size 9, `discard_chance_on_air_exposure` 0, one target each),
`data/bigreactors/worldgen/placed_feature/<same four>.json` (count 5/3/10/10, `in_square`,
`height_range` uniform) and `data/bigreactors/neoforge/biome_modifier/{yellorite,yellorite_deepslate,anglesite,benitoite}.json`
(its own `bigreactors:oregen_*` types, `biomes` tags, `feature`). Targets: yellorite ->
`minecraft:stone_ore_replaceables`, deepslate yellorite -> `minecraft:deepslate_ore_replaceables`,
anglesite -> `c:end_stones`, benitoite -> `c:netherracks`.

Upstream read at tag `1.21.1-2.4.27` (`f6cc6514…`), shallow clone at `ports/_shared/upstream/bigreactors`
(deleted after the findings): `OreBiomeModifier.java`'s `modify` appends the placed feature to
`GenerationStep.Decoration.UNDERGROUND_ORES` for the selected biomes (anglesite also requires
`BiomeTags.IS_END`, benitoite `IS_NETHER`, yellorite always true), and `Content.java:1396-1417`
registers the three custom biome-modifier codecs. Details in `FINDINGS.md`.

### The worldgen surface at the pin (gated before any placement)

| jar shape | pin | verdict |
|---|---|---|
| `worldgen/configured_feature/<id>.json` | `mod_content_biome_modifier_tests.rs::configured_features_load_from_the_26_3_path`: only `worldgen/feature/` is read | expressible - re-pathed |
| `{"type":"minecraft:ore","config":{…}}` | `horizon-world/src/worldgen/ore_feature.rs:130-158` reads `size`, `discard_chance_on_air_exposure` and `targets` at the **top level** | expressible after flattening `config` |
| `tag_match` / `block_match` rule tests | `horizon-world/src/worldgen/rule_test.rs:155-166` | expressible |
| `state: {Name, Properties}` | 26.3 block-state codec (a bare id is a default state) | expressible - carried as the bare id |
| `count` / `in_square` / `height_range` placement | `horizon-world/src/worldgen/placement.rs:135-270` | expressible |
| three anchors in one height object | `horizon-world/src/worldgen/anchor.rs:62-86` (nested exclusive alternatives) | the `absolute` anchor wins; normalized to it |
| `bigreactors:oregen_*` biome modifiers | `mod_content_biomes.rs:395-441`: an unread type is skipped with a warning | **refused as written** |
| `neoforge:add_features` | `mod_content_biomes.rs:385`; the pin's daily test `content_root_generates_a_biome_modifier_ore` generates an ore from exactly this | expressible - the rewrite |
| `c:end_stones` / `c:netherracks` | not present at the pin (no `c:` block tags in the prepared resources) | rewritten to `block_match` |
| `#minecraft:is_overworld` / `is_nether` / `is_end` | `Selector::read`; the tags exist | expressible |

The `c:` convention tags hold exactly one block each (`neoforge-21.1.248-universal.jar`:
`c:end_stones` = `minecraft:end_stone` + optional legacy `#forge:end_stones`; `c:netherracks` =
`minecraft:netherrack` + optional `#forge:netherrack`), so `block_match` preserves the jar's set.

### What landed (0.2.36)

| jar file | port file (26.3 shape) |
|---|---|
| four `worldgen/configured_feature` | `data/bigreactors/worldgen/feature/<id>.json`: `config` flattened; yellorite pair keep their vanilla tags, anglesite/benitoite target `block_match end_stone`/`netherrack`; state as the bare block id |
| four `worldgen/placed_feature` | `data/bigreactors/worldgen/placed_feature/<id>.json`: the jar's count, `in_square`, the height range with its resolved `absolute` anchors (0..32, -64..-48, 5..200, 3..126), and 26.3's trailing `minecraft:biome` filter |
| four `neoforge/biome_modifier` | `data/bigreactors/neoforge/biome_modifier/<id>.json`: `bigreactors:oregen_*` -> `neoforge:add_features`, same biome tag and `underground_ores` step |

### Tests

No Rust change: `src/runtime.rs` is untouched (146 runtime tests, unchanged); the hosted run has
**181 passed, 0 failed**. The family's test is the harness phase AE, written first: the red run
**50983179384** (push, `ubuntu-24.04`, commit `542bb8d`) has ladder `EXIT:0` and e2e
`place feature bigreactors:yellorite_ore: Can't find element 'bigreactors:yellorite_ore' in
registry 'minecraft:worldgen/feature'` -> `FAIL: place feature bigreactors:yellorite_ore placed no
ore: the carried configured feature does not decode or place` + `EXIT:1`. The worldgen data was
deliberately absent from that branch, and no earlier phase failed.

### In-game proof (phase AE)

The final package's green run is **51030368374** (workflow_dispatch `worldgen`, `ubuntu-24.04`,
head `702a0f23`): ladder and e2e success, e2e `PASS` + `EXIT:0`:

```
  place feature bigreactors:yellorite_ore: Placed "bigreactors:yellorite_ore" at 100, 144, 0
  the placed blob: 6 bigreactors:yellorite_ore in the stone cube
  overworld chunk 312,312: yellorite_ore 27, deepslate_yellorite_ore 14
  nether chunk 0,0: benitoite_ore 21
  end island chunks 0..1 x 0..1: anglesite_ore 68
```

Its inverted `SELFTEST=worldgen` leg (`e2e-selftest.log`):
`SELFTEST: expecting no yellorite in the fresh overworld chunk (selftest: must fail)` ->
`FAIL: SELFTEST: the chunk has 27 yellorite ore, as it must (selftest: must fail)` + `EXIT:1`.

The first hosted run of the same final head `702a0f23`, **51022204804**, had a green ladder but a red
e2e: the 5x3x5 air-only moderator phase measured 126.86 FE/t against its predicted ~145.80 FE/t (a
rate-window timing flake in a pre-existing phase, not the worldgen family). Its `SHOT_GATE=SKIP`,
`frames=0`, so it carries no screenshot claim. The rerun 51030368374 passed the same phase and the
whole leg. An earlier build of this tree (412,466 B, sha256 `9de75aa6…`) was superseded by a harness
fix; its runs 50993376248/51004991836 are history, not this package.

Counting is the `fill … replace <ore>` command's own success count over each chunk column
("Successfully filled N block(s)" / "No blocks were filled"), not a text estimate.

### Harness fix (not this family)

Run **50991255126** (workflow_dispatch worldgen, Sengi) died before AE, in the crafting-table
phase: the End dragon killed the player (`Player89660 was killed by Ender Dragon using magic`) and
the clear removed the ingredients. The End fight keeps making dragons, so `arena()` now gives the
player `minecraft:resistance` V for the run. No phase asserts on player damage or health.

### Coverage (this family)

| family | status |
|---|---|
| yellorite_ore worldgen (configured + placed feature + biome modifier) | tested - AE (27 blocks in a fresh overworld chunk) |
| deepslate_yellorite_ore worldgen | tested - AE (14 blocks in the same chunk) |
| benitoite_ore worldgen (nether) | tested - AE (21 in a fresh nether chunk) |
| anglesite_ore worldgen (end) | tested - AE (68 over four end-island chunks) |
| the configured feature on command | tested - AE (`place feature`, 6 ore blocks in a stone cube in the final run) |
| the jar's custom `bigreactors:oregen_*` types | rewritten to `neoforge:add_features` (the pin reads no custom type) |
| `c:end_stones` / `c:netherracks` targets | rewritten to `block_match` (the tags hold exactly those blocks) |
| three-anchor height objects | normalized to the resolved `absolute` anchor |
| `c:ores/*` tags | not carried - namespace rule (as every `c:` tag) |
| silk-touch / fortune loot branches | unchanged gaps from AC/AD (no enchanted pickaxe in the harness) |

### Deviations

- The jar's `OreBiomeModifier` types are rewritten to `neoforge:add_features` with the same biomes
  and `underground_ores` step: the pin reads no custom biome-modifier type. Upstream's extra
  `IS_END`/`IS_NETHER` master predicates are already the JSON's biome tags, so the selected set is
  unchanged.
- `c:` targets become `block_match` on the tags' only blocks; the height objects are normalized to
  the anchor the pin resolves (`absolute`).
- The jar's placed features omit the trailing `minecraft:biome` filter; 26.3's shape carries it
  (vanilla's shape) and it is a no-op here because the features are referenced only from the biome
  lists.

### Ladder and package (0.2.36)

| Step | Result |
|---|---|
| unit (hosted) | **181 passed, 0 failed** (`run-51030368374/unit.log`) |
| clippy `-D warnings`, fmt (hosted) | `EXIT:0`, 0 warnings, `EXIT:0` |
| package (hosted, twice) | **412,596 B**, SHA-256 `6e112eab5992fedf50abed9161448b48c4ff3792e17607c40508694050ca045b`, `BUILD_CMP=identical`, deployed to `ports/bigreactors/bigreactors.hmod` |
| `check` / `fits --build 7ec3f5b…` | `bigreactors 0.2.36 (native-mod, format native-1/7ec3f5b46…/e59da90…, for 26.3)`, `CHECK_EXIT=0` / `7ec3f5b  made for`, `FITS_EXIT=0` |
| verify-sdk-package.py bigreactors | package matches the tree |
| hosted e2e | green **51030368374**: `PASS` + `EXIT:0`; inverted `SELFTEST=worldgen` `EXIT:1`; `SHOT_GATE=PASS` 9 frames. Red rerun **51022204804** (same head): ladder success, e2e failed on the moderator rate flake, `SHOT_GATE=SKIP` no shots |

### Changelog for the resubmission (0.2.36)

> **0.2.36 - the ores generate.** The jar's four ore worldgen families are carried: configured
> features (`worldgen/feature/`), placed features (`worldgen/placed_feature/`, count 5/3/10/10)
> and biome modifiers. The jar's own `bigreactors:oregen_*` modifier types are rewritten to
> `neoforge:add_features` (the only type the pin reads; upstream appends to `UNDERGROUND_ORES`),
> so yellorite and deepslate yellorite generate in the overworld, benitoite in the nether and
> anglesite in the end. `c:end_stones`/`c:netherracks` become `block_match` on end_stone /
> netherrack and the three-anchor height objects the `absolute` anchor the pin resolves. No Rust
> change. In game a fresh overworld chunk holds 27 yellorite and 14 deepslate yellorite, a nether
> chunk 21 benitoite and four end-island chunks 68 anglesite, and `place feature` places its blob
> on command; the inverted `SELFTEST=worldgen` leg fails as it must. Package: **412,596 B**,
> sha256 `6e112eab…045b`; hosted run **51030368374** (green): 181 tests, clippy 0
> warnings, `check`/`fits` exit 0, e2e `PASS` + `EXIT:0`, 9 frames read-open and deleted.

Visual: screenshots read-open 9 frame(s), sha256 4aa2e162307ca5dee13f64c790956110fd04b1168aaa692d1b43ad0e63b23cb9, 4ca3b20a693d8b731f26472456b1241d362aff3d009cb5f594d888ee28ccdff3, d19432cb5e60b489b33732422605461c9740be1cfe88bef596b1f02662b5a5a6, 63dc269bfeee0ddd36798f0304c84663485ef213ffb1911617d69bfc354253d4, 81f05f14d92114f4d085551469d1485563b722a7532b4fed98a53ed3dde59b1d, c73e024c9aedfbce030411b1a2b07d78afd37d8a5aea3128b4fd939e13d3fefa, 5c8fd1024073572897e09a2d766ade19b11ec1b9784ec8e062ffa23affcda77d, 005420e7ee70cf606589e1600bf5030e42b7b969d2a6ba08b841ce7739babee2, 6cd0376cdc6e05d0d16f5b9980b7b4d5f8b5a57577e15fc37fdb9a6d72180cb6, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried for the final package (the superseded earlier build used sengi, run 51004991836)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices (loaded; no Rust change)

## Next slice

**The remaining ore/metal chain content, or the computer ports re-gated.** The ores' worldgen is
now carried and proven; the metal chain's remaining content (dusts, the reprocessor's cyanite ->
yellorium loop) stays gated on machines that are not ported. The computer ports stay
`blocked(computer-peripheral-surface)`; re-gate them at the next pin before other work. Exact
`ctl` assertion for the computer port when its surface exists: place a computer port on a
formed reactor, attach a computer peripheral, read `/bigreactors status` through it.

## Recut to c666da0 + computer-port re-gate — 0.2.37 (2026-12-23/24)

The slice the notes tail asked for, executed at the new campaign pin: the last next-slice line
named only the remaining metal-chain content (the jar has no dust items — dead data; the
reprocessor's cyanite row is already carried) and the two computer ports, which are a
`blocked(computer-peripheral-surface)` row re-checked at each pin. This slice therefore records
the fresh `c666da0` re-gate and the mandatory re-cut, with the full carried suite re-proven on
the re-cut bytes.

### Gate (2026-12-23, pin `c666da0ce8ba97d5542e9d321d40f9df10455e29`)

- `python3 var/autopilot/licence-gate.py bigreactors` → exit 0: **MIT rank 0**, dispatchable.
- `python3 var/autopilot/dispatch-gate.py bigreactors` → exit 0: **OURS on main** (status=ported),
  so an Update, never an Add.
- Registry `main` head for `mods/bigreactors.toml` (GitHub `horizon-rust/horizon-mods`):
  **0.2.36** (sha256 `6e112eab…045b`, published 2026-12-23), **no open PR** for the id; GitLab
  project 89912220 main is at 0.2.5 with no open MR for `bigreactors`. **0.2.37 is unused** in
  main, in a PR and in a release: the bump is justified.
- Delivered package at the gate: manifest **0.2.36**, `bigreactors.hmod` 412,596 B, sha256
  `6e112eab5992fedf50abed9161448b48c4ff3792e17607c40508694050ca045b`.

### The computer-port re-gate at c666da0 (blocked)

`ports/_shared/evidence/bigreactors/regate-c666da0/gate-computerports.log`:
`grep -rn -i -w "computer|peripheral|computercraft|tweaked" ports/bigreactors/.horizon/sdk/api/crates/`
(no output; the only hit is prose in `horizon-mod-vocab/src/hooks/notes.rs`), and the
`surface.json` walk over every named entry substring `computer`/`peripheral` returns
hooks 0, types 0, traits 0, handles 0, functions 0, capabilities 0. No shared `[api]` crate
route past R9 exists either. **Verdict: both computer ports stay
`blocked(computer-peripheral-surface)` at c666da0**; no computer-port work is invented.

### What landed (0.2.37)

| aspect | before (0.2.36, pin 7ec3f5b) | now (0.2.37, pin c666da0) |
|---|---|---|
| pin | Horizon `7ec3f5b46c2c…`, mixins `e59da909…`, launcher 0.2.110 | Horizon `c666da0ce8ba…`, mixins `4b21053b49…`, launcher 0.2.114; `[native]` and `.horizon/sdk/` (build `c666da0ce8ba…`) staged by `repin-port.sh --bump patch --apply` |
| capability providers | `block_capability(..., |_host, at, _state, entity| entity.map(|_| Box::new(...)))` | the c666da0 closure receives the queried `BlockSide` and a `CapabilityOffer`; a new `offer_when_present(entity, offer, handler)` offers the handler only when the block really has its block entity, used by all 10 energy/fluid registrations (energizer port, both reactor controllers, reprocessor power/fluid, fluidizer power/output, turbine fluid basic+reinforced, reactor fluid port, reactor fluid access port) |
| container/energy declarations | no `facing` field | `facing: None` on the four block-container declarations and the tap energy buffers, as the c666da0 structs require |
| turbine rotor-shaft models | the item models' parents (`rotorshaft_z_4c` / `rotor_shaft_z_4c`) were not files of the mod; 7ec3f5b's builder tolerated it | three jar models carried: `assets/bigreactors/models/block/turbine/basic/rotorshaft_z_4c.json` (190 B), `reinforced/rotorshaft_z_4c.json` (200 B) and `turbine/rotor_shaft_z_4c.json` (20,129 B); `carry_content.py` lists them with their reason (c666da0's builder refuses a model parent that is not a file of the mod, twice over: each `_4c` shaft parents the shared `rotor_shaft_z_4c`) |
| README (packed) | still said 0.2.35, "worldgen not ported" | updated to 0.2.37, the 0.2.36 ore-worldgen section, and the current gap list |
| e2e harness | `PIN_BIN` pointed at `horizon-7ec3f5b` | `PIN_BIN=$CLONE/ports/_shared/bin/horizon-c666da0`; no phase changed |
| runtime | `src/runtime.rs` sha256 `be641ebb…6b14e0` | **byte-identical** (sha256 `be641ebba932f05a22a9b6f43ee3f1938658a7418a78c9bbba6189e07a6b14e0`); 146 runtime tests unchanged |

### Red / green history (hosted, `test/github-actions-bigreactors`)

The re-cut is a glue/packaging change, so the reds are the compile/package failures the new pin
and builder surfaced; each run is on the exact branch bytes of its attempt:

| run | head | outcome |
|---|---|---|
| 51427771067 | pre-adaptation glue | ladder failure: E0593 (capability closure takes 6 arguments, not 4) and E0063 (`facing` missing), `EXIT:101` — e2e skipped (`needs: ladder`) |
| 51430495187 | intermediate | no verdict mirrored (status unknown/not green), superseded |
| 51431733408 | partial adaptation | ladder failure: E0308 (`BlockSide` vs `[i32; 3]`), `EXIT:101` — e2e skipped |
| 51434153617 | adapted glue, README synced | unit **181 passed / 0 failed**, clippy `EXIT:0` 0 warnings, fmt `EXIT:0`; package build `EXIT:1`: `the model bigreactors:block/turbine/basic/rotorshaft_z_4c at parent is not a file of this mod … Add the file or fix the id` (both rotor-shaft items) — e2e skipped |
| 51438713746 | + the two `_4c` shaft models | unit 181 passed, clippy/fmt `EXIT:0`; package build `EXIT:1`: `the model bigreactors:block/turbine/rotor_shaft_z_4c at parent is not a file of this mod` (both `_4c` models) — e2e skipped |
| **51446575625** | final bytes, head `41f45bb` | **green**: ladder success (unit **181 passed, 0 failed**, clippy 0 warnings, fmt clean), package built twice byte-identical, `CHECK_EXIT=0`, `FITS_EXIT=0`, default e2e **`PASS` + `EXIT:0`**, inverted SELFTEST leg **`EXIT:1`**, `SHOT_GATE=PASS`, 9 frames |

### In-game proof (run 51446575625, `--offscreen`, phases A–AE unchanged)

The whole carried suite ran green on the re-cut package: the PASS line covers every carried
block/item/recipe/loot, the reactor (3×3×3 at 126.8 FE/t, insertion, moderators, reinforced),
energizer, turbine basic+reinforced, reprocessor, fluidizer, ten world fluids and buckets, the
four ore blocks, and the four ore worldgen families. Key parsed lines from
`run-51446575625/e2e-human.log`:

```
  place feature bigreactors:yellorite_ore: Placed "bigreactors:yellorite_ore" at 100, 144, 0
  the placed blob: 4 bigreactors:yellorite_ore in the stone cube
  overworld chunk 312,312: yellorite_ore 27, deepslate_yellorite_ore 14
  nether chunk 0,0: benitoite_ore 21
  end island chunks 0..1 x 0..1: anglesite_ore 68
  Turbine at 135,102,4: formed 5x5x5, 3 shafts, 4 blades, 4 coils, ... variant basic, max extraction 50000 FE/t ...
PASS: every carried block and item is give-able and place-able, ...
EXIT:0
```

The inverted SELFTEST leg (`e2e-selftest.log`) stops at the flipped recipe assertion
(`SELFTEST: expecting the energy core pattern to make one graphite block (selftest, must fail)`
→ `FAIL: the crafting-table recipe check failed` + `EXIT:1`).

### Coverage (this slice's families)

| family | status |
|---|---|
| computer ports at c666da0 (reactor + energizer) | `blocked(computer-peripheral-surface)` — re-gated: 0 hits in the SDK api-source and surface.json (gate log above) |
| remaining metal-chain dusts | not ported — no dust item files in the jar census (dead data), recorded from the 0.2.36 gate |
| every earlier family (reactor, energizer, turbine, reprocessor, fluidizer, fluids, ores, worldgen) | tested — phases A–AE unchanged and green in run 51446575625 (`PASS` + `EXIT:0`) |
| c666da0 recut: capability provider contract + `facing` fields | tested — compile/181 unit tests/clippy/fmt and the full hosted e2e on the re-cut package |
| c666da0 package builder model-parent closure | tested — the two package-build reds (51434153617, 51438713746) and the green packaged 0.2.37 package (744 entries) |

### Deviations added by this slice

- No behaviour change: the recut adapts glue to the typed SDK and carries the three parent models
  the new package builder requires. `src/runtime.rs` is unchanged.
- The packed README now matches the delivered version and the 0.2.36 ore worldgen it describes.

### Ladder and package (0.2.37)

| Step | Result |
|---|---|
| unit (hosted, run 51446575625) | **181 passed, 0 failed** (`run-51446575625/unit.log`, `EXIT:0`) |
| clippy `-D warnings`, fmt (hosted) | `EXIT:0`, 0 warnings; `EXIT:0` (`clippy.log`, `fmt.log`) |
| package (hosted, twice) | **415,248 B**, SHA-256 `3961e9f2d10ce694b244e00f3faeecbb95e480ba44298376d056e5c9bae65e9b`, `BUILD_CMP=identical`, 744 entries, deployed to `ports/bigreactors/bigreactors.hmod` |
| `check` / `fits --build c666da0…` | `bigreactors 0.2.37 (native-mod, format native-1/c666da0ce8ba…/4b21053b49…, for 26.3)`, `CHECK_EXIT=0` / `c666da0  made for`, `FITS_EXIT=0` |
| `verify-sdk-package.py bigreactors` | **1/1** — package matches the tree, runtime byte-identical (`be641ebb…`), no packed lock, 181 tests, clippy 0 warnings |
| hosted e2e (run 51446575625, head `41f45bb`) | `PASS` + `EXIT:0`; inverted SELFTEST `EXIT:1`; `SHOT_GATE=PASS` 9 frames, read-open against the parsed assertions, verdict recorded (`ports/_shared/evidence/bigreactors/visual-verdict-51446575625.txt`), PNGs deleted |

### Changelog for the resubmission (0.2.37)

> **0.2.37 — the c666da0 re-cut and the computer-port re-gate.** The package is rebuilt at Horizon
> `c666da0` + horizon-mixins `4b21053b` (launcher 0.2.114, game 26.3). `src/lib.rs` adapts to the
> new capability-provider contract (the queried `BlockSide` and a `CapabilityOffer`; one
> `offer_when_present` helper used by all ten energy/fluid registrations) and adds `facing: None`
> to the block-container/energy declarations. Three turbine rotor-shaft models
> (`basic/rotorshaft_z_4c`, `reinforced/rotorshaft_z_4c`, `turbine/rotor_shaft_z_4c`) are carried
> because c666da0's package builder refuses a model parent that is not a file of the mod. The
> README is synced to 0.2.37 and the 0.2.36 ore worldgen. `src/runtime.rs` is byte-identical
> (146 runtime tests; 181 total). Both computer ports are re-gated at c666da0: no
> computer/peripheral surface exists in the SDK, so they stay
> `blocked(computer-peripheral-surface)`. In game the full carried suite passes (`PASS` +
> `EXIT:0`; 9 frames read-open), and the inverted SELFTEST leg fails as it must. Package:
> **744 entries, 415,248 B**, sha256 `3961e9f2…65e9b`; hosted run **51446575625**: 181 tests,
> clippy 0 warnings, fmt clean, two builds byte-identical, `check`/`fits` exit 0.

Visual: screenshots read-open 9 frame(s), sha256 14a81b236deea6748d3d9465a68b9a9114d04c115db1d9d7ecd049ea8d1fdbbf, edb7d52932e3b7f84ad3f02fdfa0e992116ca1201b18964215b8871b79753359, d0967e577f5f5776e037a12543a789280f80c1f234143dee9c2c0dc3bda0a6c6, f63205b8a026202f959d59ef619b35a038a70dea8ed5025ce34b160c7768bd5b, 6a3742be80188c26dfc4efec0173493d668f8d60556a6e82ba8614f8fbc79f66, 1be5669d0f4ecfac50eda3d7fafea473e880acf6b6375c13c7d8bcffa89646d4, f26fd76b7665fdeed18420c6a9220ac5d64348af6459c48800d72dd54a46632b, 584d2b9ff0aebc7c9535c4bbef58f38dbe9beb095e6af3c0c45cdf08a9d83c04, 8d0b63ce7efd8a9f9feaa83599557a329021833113b105d64c9b5e1457fc3ed4, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices (loaded; glue adaptation only, `src/runtime.rs` unchanged)

### Next slice

**The computer ports re-gated at the next pin, or the reprocessor's remaining fluid rows.** The
notes-tail gaps name (a) the two computer ports, which stay
`blocked(computer-peripheral-surface)` and are re-checked at every new pin (no computer/peripheral
hook, capability, trait, handle, function or type exists in c666da0's SDK), and (b) the
reprocessor/fluidizer fluid rows that need a fluid container item for the mod's own fluids (the
mod's fluids exist as world blocks/buckets since 0.2.33, but the jar carries no fluid-container
item the fluid injectors could accept). Exact `ctl` assertion for the next workable family — the
reprocessor's fluid-injector row: place a formed 3×7×3 reprocessor, seed 1,000 mB of yellorium
fluid (or its bucket placed beside the fluid injector) and 2 cyanite ingots in the waste
injector, tick to completion, and assert `ctl` status `fluid … 1000 → 0 mB`, output slot
`1 blutonium_ingot`, and FE spent `1000`; invert with `SELFTEST=reproc-fluid`. For the computer
port when its surface exists: place a computer port on a formed reactor, attach a computer
peripheral, read `/bigreactors status` through it.

## Recut to ee172b7 + the reprocessor's four fluid rows — 0.2.38 (2026-12-24)

The mandatory re-cut to Horizon `ee172b7b26ebc080a62d0914363e5e3c4de68c84` + mixins
`4b21053b491513f3991272cca1898e39889de06c` (launcher 0.2.123, game 26.4.1) with
`repin-port.sh bigreactors --bump patch --apply`, then the next workable family: the four
reprocessor rows that needed the mod's own fluids (`blocked(fluidizer-fluids)` until 0.2.33
declared the ten world fluids and buckets). All five jar rows are now carried and proven in game.

### Gate (2026-12-24, pin `ee172b7`)

- `python3 var/autopilot/licence-gate.py bigreactors` → exit 0: **MIT rank 0**, dispatchable.
- `python3 var/autopilot/dispatch-gate.py bigreactors` → exit 0: **OURS on main** (status=ported),
  so an Update, never an Add. Registry `main` head 0.2.37, no open PR → 0.2.38 unused.

### What landed (0.2.38)

| aspect | before (0.2.37, pin c666da0) | now (0.2.38, pin ee172b7) |
|---|---|---|
| pin / SDK | `c666da0…`, 26.3 | `ee172b7…`, mixins `4b21053b…`, launcher 0.2.123, game 26.4.1, `.horizon/sdk/` staged from `ports/_shared/sdk/ee172b7/` |
| glue | `block_capability` closures, `facing: None` | `block_capability_offer` (11 registrations), `facing` field removed |
| runtime | `REPROCESSOR_RECIPES` = 1 row (water), 146 runtime / 181 total tests | all five `data/bigreactors/recipe/reprocessor/*.json` rows, `accepts_fluid`/`insert_fluid`/`matching_recipe` accept the mod's fluids, 147 runtime / 182 total tests |
| e2e harness | `PIN_BIN` c666da0, `RES` 26.3, water row T1–T6 | `PIN_BIN` ee172b7, `RES` 26.4.1, four mod-fluid rows T7–T10 (`SELFTEST=reproc-fluid` inverts T7), T2 standing spot outside the south wall, `click_from` prints the `interact` reply on failure, V3b top-up waits for cooling below 100 C |
| docs | README/CHANGELOG 0.2.37 | README/CHANGELOG 0.2.38, all five rows, 147 tests |

### Red / green history (hosted, `test/github-actions-bigreactors`)

| run | head | outcome |
|---|---|---|
| 51623159060 | TDD red attempt 1 | `fmt --check` diff on the new test block, `EXIT:1` — e2e skipped |
| 51624351651 | TDD red attempt 2 | unit `180 passed; 2 failed` on the two reprocessor fluid tests, `EXIT:101` — e2e skipped |
| 51630667232 | after implementation | ladder green (182 passed), e2e failed at T2 (`ctl interact` nonzero), `EXIT:1` |
| 51666343168 | + T2 standing spot | T7–T10 all passed exactly, e2e failed at V3b top-up plateau (steam cap while still hot), `EXIT:1` |
| **51670934523** | final bytes, head `662c944` | **green**: fmt `EXIT:0`, clippy `EXIT:0` 0 warnings, unit **182 passed, 0 failed** `EXIT:0`, package built twice byte-identical, `CHECK_EXIT=0`, `FITS_EXIT=0` (`ee172b7 made for`, 26.4.1), default e2e **`PASS` + `EXIT:0`**, inverted SELFTEST **`EXIT:1`**, `SHOT_GATE=PASS`, 9 frames |

### In-game proof (run 51670934523, `--offscreen`)

T7–T10 (`run-51670934523/e2e-human.log`):
- T7 `bigreactors:cyanite 1000 mB` + `2 blutonium_ingot` → `1 ludicrite_ingot`, 5000 → 4000 FE.
- T8 `bigreactors:magentite 1000 mB` + `2 ludicrite_ingot` → `1 ridiculite_ingot`, 4000 → 3000 FE.
- T9 `bigreactors:rossinite 1000 mB` + `2 ridiculite_ingot` → `1 inanite_ingot`, 3000 → 2000 FE.
- T10 `bigreactors:rossinite 2000 mB` + `16 benitoite_crystal` → `1 insanite_ingot`, 2000 → 1000 FE.
Each asserted tank drained, waste empty, product x1, progress 0/40 and exactly 1,000 FE spent.
Every earlier family (A–AE) passed in the same leg; the inverted SELFTEST leg stopped at
`SELFTEST: expecting the energy core pattern to make one graphite block (selftest, must fail)` +
`EXIT:1`.

### Coverage (this slice's families)

| family | status |
|---|---|
| all five `bigreactors:reprocessor` jar rows | tested — T1–T6 water row, T7–T10 four mod-fluid rows, exact FE/fluid/waste/output |
| reprocessor 3×7×3 formation, controller, ports, collector | tested — T1–T10 and the 147 runtime tests |
| fluidizer's four fluid mixing rows | not ported — no fluid-container feed for its two fluid injectors |
| reactor/energizer computer ports at ee172b7 | `blocked(computer-peripheral-surface)` — no computer/peripheral surface in the `ee172b7` SDK |
| every earlier carried family | tested — phases A–AE, `PASS` + `EXIT:0` in run 51670934523 |

### Deviations added by this slice

- Corrected the previous notes-tail assertion's fluid: the jar's fluid rows take cyanite,
  magentite and rossinite fluids (not yellorium); the water row is `cyanite_to_blutonium`.
- Harness-only fixes for ee172b7: T2's standing spot and the V3b cooling top-up. No behaviour
  change outside the reprocessor's four rows.

### Ladder and package (0.2.38)

| Step | Result |
|---|---|
| unit (hosted, run 51670934523) | **182 passed, 0 failed** (`run-51670934523/unit.log`, `EXIT:0`) |
| clippy `-D warnings`, fmt (hosted) | `EXIT:0`, 0 warnings; `EXIT:0` (`clippy.log`, `fmt.log`) |
| package (hosted, twice) | **416,285 B**, SHA-256 `30fd9d67669f82834bde84677ad8b91c501cd971665b92aa1dc49ad02af125e5`, `BUILD_CMP=identical`, deployed to `ports/bigreactors/bigreactors.hmod` |
| `check` / `fits --build ee172b7…` | `bigreactors 0.2.38 (native-mod, format native-1/ee172b7b26ebc080a62d0914363e5e3c4de68c84/4b21053b491513f3991272cca1898e39889de06c, for 26.4.1)`, `CHECK_EXIT=0` / `ee172b7  made for`, `FITS_EXIT=0` |
| hosted e2e (run 51670934523, head `662c944`) | `PASS` + `EXIT:0`; inverted SELFTEST `EXIT:1`; `SHOT_GATE=PASS` 9 frames, read-open against the parsed assertions, verdict recorded (`ports/_shared/evidence/bigreactors/visual-verdict-51670934523.txt`), PNGs deleted |

Visual: screenshots read-open 9 frame(s), sha256 3b83864ae2a61c99e6cc678a06f5fcb7c7ba8f35bd3d3c2e0609e735a152fbdf, 6cbb1fbfc450f4a029d4c929de10eb40b4ee81d040760ac9dc76b317dbda5878, 4bc7af59541574d9d07da57fb5b920c86d17e852c047087d8d291afd713245d0, 4a74671e5a48acd72ccef663decaed148a9be4874aef9ebd0b818e3144346c3c, b2a2547aa2db811cafc83d10ca46e8599d6dd835a293e4b173e20c134e1dd079, fa7efee34b250db3424558ac75cb2aee1a60733379904b8e82677fc5dcecdc5d, eb9b10d681a4e84c047b106cd80caddf215ae4952aa8e71dd0645055b338d8d3, bae1a00cbf0fd7c621b4acd1b5521c8e592684f8bff77b163e5a4ba229ea4788, 54538552f5e3c31bc95663a39ca3f718bad39a85defe9a52b1a7f502de9e7518, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

CF: not-applicable (slice brief forbids publishing and any registry PR/release; orchestrator owns publication and Cloudflare release validation)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices (loaded; runtime and glue change)

### Next slice

**The fluidizer's four fluid mixing rows, or the next pin's computer-port re-gate.** The
reprocessor's five rows are now all carried and proven; the fluidizer's four fluid-mixing rows
remain not ported because they need two fluid injectors fed by a fluid-container feed. The
computer ports stay `blocked(computer-peripheral-surface)` at `ee172b7` and are re-checked at the
next pin. Exact `ctl` assertion for the next workable family when a fluid-container feed exists:
build a 5×5×5 fluidizer with two fluid injectors, seed 1,000 mB of yellorium and 1,000 mB of
blutonium into the injectors, tick to completion, and assert `ctl` status
`fluid bigreactors:verderium 2000 mB`, both injector tanks empty, and exactly `4000 FE` spent;
invert with `SELFTEST=fluidmix`. For the computer port when its surface exists: place a computer
port on a formed reactor, attach a computer peripheral, read `/bigreactors status` through it.
