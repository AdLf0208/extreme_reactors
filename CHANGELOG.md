# Changelog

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
