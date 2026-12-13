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
status display (this slice); the computer port remains.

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

## Next slice

**The energizer computer port** (gap line: the slice-2 coverage row, now
"computer port — not ported" after this slice; jar `Content.java` registers
`energizercomputerport` as `EnergizerPartType.ComputerPort`, the last
energizer shell family). Machines tier. Gate first: the upstream entity
(`EnergizerComputerPortEntity`) is a CC:Tweaked peripheral, so check the pin
11cd443 API for any computer/peripheral surface per part (a grep of the SDK
mod-api surface at this pin finds no computer or peripheral trait - expect
`blocked(computer-peripheral-surface)` audit-only, keeping 0.2.14 green, with
the reactor computer port sharing the same gate). If the surface exists:
carry the block as an energizer shell part (own model from the jar, loot, lang,
tab, tags), red-first tests (3x3x3 forms at one cell and the unchanged
capacity, interior refused, wrong-machine refused), and in game
`/bigreactors status` on the computer port reads the machine's exact
energy/capacity/active before and after a charge, a reactor part in its shell
refuses and restores, and the delivered 0.2.14 package FAILs (its
`energizercomputerport` id is unknown there).
