//! Extreme Reactors for Horizon — slice 1, the basic passive reactor.
//!
//! The master Controller (the lowest coordinate of the machine's shell) is the machine: fuel,
//! waste, heat and the energy buffer live in its saved compound, and only it ticks — a shell
//! of several controllers simulates once. The Solid Access Port is the inventory fuel goes in
//! through, and the Active Forge Energy Power Tap is where FE leaves through a
//! `Capabilities.Energy.BLOCK` buffer.
//!
//! A block entity is out of the world during its own tick, so the tap queues its position in
//! [`TAP_QUEUE`] and moves its FE to its neighbours at `level_tick_post`.
//!
//! Formation is upstream's `MultiblockReactor.isMachineWhole`, restricted to the one fuel
//! assembly this slice simulates: a 3..5 block shell, control rods on one face, and under every
//! control rod one or more fuel rods ending on casing. The rule and every number are in
//! [`runtime`], which has no `mod_api` types and is tested with `cargo test` alone.
pub mod runtime;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use mod_api::*;
// Named explicitly beside the glob: the neighbour update the redstone port
// wakes its comparator with (the pin re-exports it from the world surface).
use mod_api::NeighbourUpdate;

use crate::runtime::{
    BASIC_MAX_EXTRACTION_RATE, COIL_COPPER, COIL_GOLD, COIL_IRON, COIL_NETHERITE, CoilMaterial,
    Design, ENERGIZER_MAX_SIDE, Energizer, EnergizerDesign, EnergizerPart, EnergizerShape,
    FLUID_FAMILY, FLUIDIZER_ENERGY_CAPACITY, FLUIDIZER_INJECTOR_CAPACITY, FLUIDIZER_MAX_SIDE,
    Fluidizer, FluidizerInjectors, FluidizerPart, FluidizerShape, FluidizerStep, InputAction,
    IoDirection, MODERATOR_COPPER_BLOCK, MODERATOR_DIAMOND_BLOCK, MODERATOR_EMERALD_BLOCK,
    MODERATOR_GLASS_BLOCK, MODERATOR_GOLD_BLOCK, MODERATOR_ICE, MODERATOR_IRON_BLOCK,
    MODERATOR_NETHERITE_BLOCK, Moderator, Part, REINFORCED_TURBINE_MAX_EXTRACTION_RATE,
    REINFORCED_TURBINE_MAX_SIZES, REPROCESSOR_ENERGY_CAPACITY, REPROCESSOR_FLUID_CAPACITY,
    REPROCESSOR_TICKS, Reactor, ReactorVariant, RedstoneBehavior, RedstoneMachine, RedstoneSensor,
    RedstoneSetting, Reprocessor, ReprocessorPart, ReprocessorShape, ReprocessorStep, Shape,
    TURBINE_MAX_EXTRACTION_RATE, TURBINE_MAX_SIZES, Turbine, TurbineCell, TurbineDesign,
    TurbinePart, TurbineShape, TurbineVariant, WasteEjection, check_energizer_shape,
    check_fluidizer_shape, check_reprocessor_shape, check_shape_variant,
    check_turbine_shape_variant,
};

/// The six blocks of the slice (`ReactorPartType` in the jar's own registry).
const CASING: &str = "bigreactors:basic_reactorcasing";
const GLASS: &str = "bigreactors:basic_reactorglass";
const CONTROLLER: &str = "bigreactors:basic_reactorcontroller";
const FUEL_ROD: &str = "bigreactors:basic_reactorfuelrod";
const CONTROL_ROD: &str = "bigreactors:basic_reactorcontrolrod";
const ACCESS_PORT: &str = "bigreactors:basic_reactorsolidaccessport";
const POWER_TAP: &str = "bigreactors:basic_reactorpowertapfe_active";
const CHARGE_PORT: &str = "bigreactors:basic_reactorchargingportfe";
/// The redstone port of both variants (`ReactorPartType.RedstonePort`): its own
/// sensor setting, the block's redstone answer and the machine's input actions.
const REDSTONE_PORT: &str = "bigreactors:basic_reactorredstoneport";
const R_REDSTONE_PORT: &str = "bigreactors:reinforced_reactorredstoneport";
/// The reinforced variant's six blocks (`Content.java` region "reactor reinforced").
const R_CASING: &str = "bigreactors:reinforced_reactorcasing";
const R_GLASS: &str = "bigreactors:reinforced_reactorglass";
const R_CONTROLLER: &str = "bigreactors:reinforced_reactorcontroller";
const R_FUEL_ROD: &str = "bigreactors:reinforced_reactorfuelrod";
const R_CONTROL_ROD: &str = "bigreactors:reinforced_reactorcontrolrod";
const R_ACCESS_PORT: &str = "bigreactors:reinforced_reactorsolidaccessport";
const R_POWER_TAP: &str = "bigreactors:reinforced_reactorpowertapfe_active";
const R_CHARGE_PORT: &str = "bigreactors:reinforced_reactorchargingportfe";
/// The creative water generator (`ReactorPartType.CreativeWaterGenerator`): the
/// reinforced variant's shell part that tops the coolant tank up while the
/// reactor is on (`ReactorCreativeWaterGenerator`).
const R_CREATIVE_WATER_GENERATOR: &str = "bigreactors:reinforced_reactorcreativewatergenerator";
/// The one item the access port turns into fuel (upstream's Yellorium reactant).
const YELLORIUM_INGOT: &str = "bigreactors:yellorium_ingot";
/// The item waste leaves as (upstream's Cyanite reactant, 1000 mB per ingot).
const CYANITE_INGOT: &str = "bigreactors:cyanite_ingot";
/// The basic tap's buffer: one tick's extraction rate, upstream's `maxEnergyExtractionRate`.
const TAP_CAPACITY: i32 = BASIC_MAX_EXTRACTION_RATE;
/// The reinforced tap's buffer: its variant's extraction rate, 50,000,000 FE/t.
const R_TAP_CAPACITY: i32 = crate::runtime::REINFORCED_MAX_EXTRACTION_RATE;
/// The access port's slots (upstream's solid port carries a fuel inventory
/// and a waste inventory of one slot each): slot 0 takes fuel in, slot 1
/// receives ejected cyanite.
const PORT_SLOTS: usize = 2;
const PORT_INPUT_SLOT: usize = 0;
const PORT_OUTPUT_SLOT: usize = 1;
/// The charging port's slots (upstream `IChargingPortHandler.create(system,
/// this, 1, 1)`): slot 0 is charged, slot 1 receives the finished item.
const CHARGE_SLOTS: usize = 2;
const CHARGE_INPUT_SLOT: usize = 0;
const CHARGE_OUTPUT_SLOT: usize = 1;
/// The readout's usage and operator level. It names a container's contents at
/// player-chosen coordinates, so it is a gamemaster tool (level 2), as `/data` is.
const STATUS_USAGE: &str = "bigreactors status <pos:block_pos>";
/// The insertion setter's usage: upstream's control-rod GUI slider, as a command
/// (this port's established substitute for a GUI button). Same level as status:
/// it changes a machine's state at player-chosen coordinates.
const INSERTION_USAGE: &str = "bigreactors insertion <pos:block_pos> <percent:integer>";
/// The waste-ejection setter's usage: upstream's controller GUI button
/// (Automatic/Manual), as a command - the same GUI substitute as insertion.
const WASTE_USAGE: &str = "bigreactors waste <pos:block_pos> <mode:word>";
/// The redstone-port setter's usage: upstream's redstone-port GUI (sensor, behaviour,
/// threshold), as a command - the same GUI substitute as insertion. Same level.
const REDSTONE_USAGE: &str = "bigreactors redstone <pos:block_pos> <sensor:word> <behavior:word> <value:integer> [value2:integer]";
/// What an incomplete `/bigreactors redstone` answers.
const REDSTONE_HINT: &str =
    "Usage: /bigreactors redstone <x> <y> <z> <sensor> <behavior> <value> [value2]";
const STATUS_LEVEL: u8 = 2;

/// The energizer's four blocks (`EnergizerPartType` in the jar's registry).
const ENERGIZER_CASING: &str = "bigreactors:energizercasing";
const ENERGIZER_CELL: &str = "bigreactors:energizercell";
const ENERGIZER_CONTROLLER: &str = "bigreactors:energizercontroller";
const ENERGIZER_PORT: &str = "bigreactors:energizerpowerportfe";
/// The energizer's item charger (`EnergizerPartType.ChargingPortFE`; the item
/// id is `energizerchargingport_fe`, as the jar declares both).
const ENERGIZER_CHARGE_PORT: &str = "bigreactors:energizerchargingportfe";
/// The energizer's readout face (`EnergizerPartType.StatusDisplay`; the item
/// id is `energizerstatus`, as the jar declares both).
const ENERGIZER_STATUS: &str = "bigreactors:energizerstatus";

/// The reprocessor's eight blocks (`ReprocessorPartType` in the jar's registry;
/// every item id is the block id, as the jar's item models declare).
const REPROCESSOR_CASING: &str = "bigreactors:reprocessorcasing";
const REPROCESSOR_GLASS: &str = "bigreactors:reprocessorglass";
const REPROCESSOR_CONTROLLER: &str = "bigreactors:reprocessorcontroller";
const REPROCESSOR_WASTE: &str = "bigreactors:reprocessorwasteinjector";
const REPROCESSOR_FLUID: &str = "bigreactors:reprocessorfluidinjector";
const REPROCESSOR_OUTPUT: &str = "bigreactors:reprocessoroutputport";
const REPROCESSOR_POWER: &str = "bigreactors:reprocessorpowerport";
const REPROCESSOR_COLLECTOR: &str = "bigreactors:reprocessorcollector";
/// The reprocessor's fixed box is 3 x 7 x 3, so an unformed group can reach six
/// blocks from its controller (the largest side, less one).
const REPROCESSOR_REACH: i32 = 6;
/// One slot on each of the waste injector (input) and the output port (output).
const REPROCESSOR_SLOTS: usize = 1;

/// The fluidizer's seven blocks (`FluidizerPartType` in the jar's registry).
const FLUIDIZER_CASING: &str = "bigreactors:fluidizercasing";
const FLUIDIZER_GLASS: &str = "bigreactors:fluidizerglass";
const FLUIDIZER_CONTROLLER: &str = "bigreactors:fluidizercontroller";
const FLUIDIZER_SOLID: &str = "bigreactors:fluidizersolidinjector";
const FLUIDIZER_FLUID: &str = "bigreactors:fluidizerfluidinjector";
const FLUIDIZER_OUTPUT: &str = "bigreactors:fluidizeroutputport";
const FLUIDIZER_POWER: &str = "bigreactors:fluidizerpowerport";
/// The fluidizer's box is 3..16 on a side (config defaults), so an unformed
/// group can reach fifteen blocks from its controller.
const FLUIDIZER_REACH: i32 = FLUIDIZER_MAX_SIDE - 1;
/// One input slot on the solid injector.
const FLUIDIZER_SLOTS: usize = 1;

// ---------------------------------------------------------------------------
// The turbine and the reactor's active (steam) mode (0.2.26)
// ---------------------------------------------------------------------------

/// The turbine blocks this slice carries (the basic variant's shell, rotor and
/// two active ports; `TurbinePartType` in the jar's registry).
const TURBINE_CASING: &str = "bigreactors:basic_turbinecasing";
const TURBINE_GLASS: &str = "bigreactors:basic_turbineglass";
const TURBINE_CONTROLLER: &str = "bigreactors:basic_turbinecontroller";
const TURBINE_BEARING: &str = "bigreactors:basic_turbinerotorbearing";
const TURBINE_SHAFT: &str = "bigreactors:basic_turbinerotorshaft";
const TURBINE_BLADE: &str = "bigreactors:basic_turbinerotorblade";
const TURBINE_FLUID_PORT: &str = "bigreactors:basic_turbinefluidport_forge_active";
const TURBINE_POWER_PORT: &str = "bigreactors:basic_turbinepowertapfe_active";
/// The reinforced turbine's set (`TurbineVariant.Reinforced`'s blocks): the same
/// roles in the other block family, 32 wide and 32 tall at the config defaults.
const RT_CASING: &str = "bigreactors:reinforced_turbinecasing";
const RT_GLASS: &str = "bigreactors:reinforced_turbineglass";
const RT_CONTROLLER: &str = "bigreactors:reinforced_turbinecontroller";
const RT_BEARING: &str = "bigreactors:reinforced_turbinerotorbearing";
const RT_SHAFT: &str = "bigreactors:reinforced_turbinerotorshaft";
const RT_BLADE: &str = "bigreactors:reinforced_turbinerotorblade";
const RT_FLUID_PORT: &str = "bigreactors:reinforced_turbinefluidport_forge_active";
const RT_POWER_PORT: &str = "bigreactors:reinforced_turbinepowertapfe_active";
/// The remaining turbine parts, in both block families: the item charger, the
/// redstone port and the creative steam generator (`TurbinePartType`).
const T_CHARGING_PORT: &str = "bigreactors:basic_turbinechargingportfe";
const RT_CHARGING_PORT: &str = "bigreactors:reinforced_turbinechargingportfe";
const T_REDSTONE_PORT: &str = "bigreactors:basic_turbineredstoneport";
const RT_REDSTONE_PORT: &str = "bigreactors:reinforced_turbineredstoneport";
const T_CREATIVE_STEAM: &str = "bigreactors:basic_turbinecreativesteamgenerator";
const RT_CREATIVE_STEAM: &str = "bigreactors:reinforced_turbinecreativesteamgenerator";
/// The reinforced reactor's active fluid port: the only reactor fluid port the jar
/// declares (the basic shell has none), and what puts a reactor in steam mode.
const R_FLUID_PORT: &str = "bigreactors:reinforced_reactorfluidport_forge_active";
/// The reinforced reactor's fluid access port (`ReactorFluidAccessPortEntity`):
/// its fuel tank on the input face, its waste tank on the output one. The jar
/// carries no basic one (Content.java registers only the reinforced block).
const R_FLUID_ACCESS_PORT: &str = "bigreactors:reinforced_reactorfluidaccessport";
/// The port's own gas and the vanilla liquid it condenses to.
const STEAM: &str = "bigreactors:steam";
const WATER: &str = "minecraft:water";
/// The mod's own fluid fuel (`c:yellorium` upstream is what the reactor maps to
/// its Fuel reactant; the port declares this fluid for its tanks).
const YELLORIUM: &str = "bigreactors:yellorium";
/// The mod's own fluid waste (`c:cyanite` upstream is what the reactor maps to
/// its Waste reactant).
const CYANITE_FLUID: &str = "bigreactors:cyanite";
/// The basic turbine's box is 5 x 10 x 5 at most, so an unformed group can reach
/// nine blocks from its controller (the tallest axis); the reinforced reaches 31.
const TURBINE_REACH: i32 = TURBINE_MAX_SIZES[1] - 1;
const RT_REACH: i32 = REINFORCED_TURBINE_MAX_SIZES[1] - 1;
/// The turbine tap's own buffer: one tick of the variant's extraction rate.
const TURBINE_TAP_CAPACITY: i32 = TURBINE_MAX_EXTRACTION_RATE;
const RT_TAP_CAPACITY: i32 = REINFORCED_TURBINE_MAX_EXTRACTION_RATE;

/// A fluid-port position queued for this tick's fluid moves (the port is out of the
/// world during its own tick, as the energy tap is).
static FLUID_QUEUE: Mutex<Vec<(LevelRef, [i32; 3])>> = Mutex::new(Vec::new());

/// A tap position queued for this tick's energy moves. A ticked block entity is out of the
/// world, so its own tick cannot hand FE to a neighbour; `level_tick_post` can.
static TAP_QUEUE: Mutex<Vec<(LevelRef, [i32; 3])>> = Mutex::new(Vec::new());

/// A formation answer. The machine record is shared: every controller of one machine,
/// and every port it answers for, holds the *same* allocation. A 32³ energizer's shell
/// can be 5,768 controller/port blocks, so a per-controller copy of the coordinate
/// list was 381 MiB of duplicate data (review 2026-11-21, finding 1).
type Answer<T> = Result<Arc<T>, Arc<str>>;

/// One machine type's proven formations, by controller position.
type Proofs<T> = Mutex<Option<Formations<(LevelRef, [i32; 3]), T>>>;

/// Controller formations, proven once per topology. Every controller of one machine
/// shares the scan, a committed block change drops only the proofs whose box it can
/// touch (see [`change_affects`]), and [`SCAN_BUDGET`] bounds the re-proofs a tick may
/// run. The key carries the `LevelRef` (the world epoch and the level's generation),
/// so a reloaded world can never read an old entry.
static FORMED: Proofs<Formed> = Mutex::new(None);

/// Energizer formations, proven exactly like the reactor's.
static ENERGIZER_FORMED: Proofs<EnergizerFormed> = Mutex::new(None);

/// A formed energizer: its simulated design and where its parts are.
#[derive(Clone)]
struct EnergizerFormed {
    design: EnergizerDesign,
    shape: EnergizerShape,
}

/// Reprocessor formations, proven exactly like the other two machines'.
static REPROCESSOR_FORMED: Proofs<ReprocessorFormed> = Mutex::new(None);

/// A formed reprocessor: where its parts are (its state lives in the controller).
#[derive(Clone)]
struct ReprocessorFormed {
    shape: ReprocessorShape,
}

/// Fluidizer formations, proven exactly like the other machines'.
static FLUIDIZER_FORMED: Proofs<FluidizerFormed> = Mutex::new(None);

/// A formed fluidizer: where its parts are (its state lives in the controller).
#[derive(Clone)]
struct FluidizerFormed {
    shape: FluidizerShape,
}

static TURBINE_FORMED: Proofs<TurbineFormed> = Mutex::new(None);

/// One click already acted on: the player and block, and the tick it was seen.
type ActedClick = ((u128, [i32; 3]), i64);

/// The clicks acted on already, so one click toggles once: the
/// `right_click_block` hook is dispatched twice for one block click in single
/// player (measured 2026-12-17: `false->true` then `true->false` in the same
/// tick), and a plain toggle would cancel itself. A second dispatch of the same
/// player on the same block within one tick is the same click.
static CLICKS_ACTED: Mutex<Vec<ActedClick>> = Mutex::new(Vec::new());

/// Whether this is the first dispatch of a click on `pos` by `player` in this
/// tick (or the one after it, the packet's own delay); records it if so.
fn act_once_per_click(player: u128, pos: [i32; 3], now: i64) -> bool {
    let mut acted = CLICKS_ACTED
        .lock()
        .expect("the click guard lock is held for one check");
    acted.retain(|(_, tick)| now.saturating_sub(*tick) <= 1);
    let key = (player, pos);
    if acted.iter().any(|(seen, _)| *seen == key) {
        return false;
    }
    acted.push((key, now));
    true
}

/// A formed turbine: its parts and the rotor/coil parameters precalculated from
/// them (`TurbineData.update`); its state lives in the master controller.
#[derive(Clone)]
struct TurbineFormed {
    shape: TurbineShape,
    design: TurbineDesign,
}

/// Fresh formation scans one level tick may run, across every machine in that level.
/// A scan that starts always finishes (an energizer's 32³ box walk is the most
/// expensive one), so this bounds how many machines are re-proven in a tick, not the
/// cost of one; `level_tick_pre` refills it. A machine the budget cannot reach is
/// reported as not proven for that tick — a pause, never a stale shape.
const SCANS_PER_TICK: u32 = 4;

/// What a machine the tick budget could not re-prove reports.
const UNPROVEN: &str = "the shape is waiting to be re-checked";

/// How far from a controller an unformed basic reactor may still reach: the largest
/// box is 5 on a side, so a group one block short of it can still grow into one.
const REACTOR_REACH: i32 = 4;
/// The same reach for a reinforced reactor: the config-gated largest box is
/// 32×48×32, so an unformed group can reach 47 blocks from its controller
/// (over-approximating X/Z, exact on Y).
const REINFORCED_REACTOR_REACH: i32 = 47;

/// The unformed reach for a scan asked from `pos`: reinforced controllers
/// prove (and lose) a much larger box than basic ones.
fn reactor_reach(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> i32 {
    match block_at(host, level, pos).and_then(|name| variant_of(&name)) {
        Some(ReactorVariant::Reinforced) => REINFORCED_REACTOR_REACH,
        _ => REACTOR_REACH,
    }
}

/// What a caller expects a fresh scan to cost.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Budget {
    /// A block entity's tick: bounded work, shared with every other machine.
    Tick,
    /// One player action (a click or a command) or a capability call. Outside a tick
    /// it is one scan for one action; the tick's share does not bound it.
    Action,
}

/// The fresh scans this tick has left, and whether a tick is running.
struct ScanBudget {
    left: u32,
    /// Whether a level tick is open. A capability call made while one is running is the
    /// tick's work, whichever machine asked, so it is charged to the same share.
    tick_open: bool,
    /// Fresh scans the open tick has run so far.
    tick_scans: u32,
    /// The busiest tick's [`ScanBudget::tick_scans`] since the last status read. Every
    /// in-tick scan is charged, so this can never pass [`SCANS_PER_TICK`]; the readout
    /// exists so a game run can assert that, because a machine the budget paused and a
    /// machine that is simply broken answer the same to a capability call.
    peak_scans: u32,
}

static SCAN_BUDGET: Mutex<ScanBudget> = Mutex::new(ScanBudget::new(SCANS_PER_TICK));

impl ScanBudget {
    const fn new(left: u32) -> Self {
        Self {
            left,
            tick_open: false,
            tick_scans: 0,
            peak_scans: 0,
        }
    }

    /// Pay for one fresh scan, or refuse it when the tick has spent its share.
    ///
    /// Work that belongs to a tick always pays. A player action or a capability call pays
    /// only while a tick is running: outside one it is one scan for one action, not
    /// per-tick work.
    fn charge(&mut self, intent: Budget) -> bool {
        if intent == Budget::Action && !self.tick_open {
            return true;
        }
        let Some(left) = self.left.checked_sub(1) else {
            return false;
        };
        self.left = left;
        true
    }

    /// Whether one fresh scan may run, counted when it does. The count is separate from
    /// [`Self::charge`] on purpose: it must report the work a tick really did, so that a
    /// scan the budget let through unbilled would still show up.
    fn allow_scan(&mut self, intent: Budget) -> bool {
        if !self.charge(intent) {
            return false;
        }
        if self.tick_open {
            self.tick_scans += 1;
        }
        true
    }

    /// A level tick opened: it starts with the full share.
    fn begin_tick(&mut self) {
        self.left = SCANS_PER_TICK;
        self.tick_open = true;
        self.tick_scans = 0;
    }

    /// The level tick ended, including its `level_tick_post` work: from here a capability
    /// call is a one-off again, and the next tick starts with the full share.
    fn end_tick(&mut self) {
        self.peak_scans = self.peak_scans.max(self.tick_scans);
        self.tick_scans = 0;
        self.tick_open = false;
        self.left = SCANS_PER_TICK;
    }

    /// A new world: no tick is running, the share is whole and no tick has been counted.
    fn reset(&mut self) {
        *self = Self::new(SCANS_PER_TICK);
    }

    /// The busiest tick since the last read, cleared by it.
    fn take_peak(&mut self) -> u32 {
        std::mem::take(&mut self.peak_scans)
    }
}

/// Whether one fresh scan may run, counted against the tick when one is open.
fn allow_scan(intent: Budget) -> bool {
    SCAN_BUDGET
        .lock()
        .expect("the scan budget lock is held for one scan")
        .allow_scan(intent)
}

/// The busiest level tick's fresh-scan count since the last read, cleared by it. A
/// diagnostic like `t=`: a paused machine and a broken one answer a capability call the
/// same way, so this is how a game run proves the per-tick bound.
fn take_scan_peak() -> u32 {
    SCAN_BUDGET
        .lock()
        .expect("the scan budget lock is held for one read")
        .take_peak()
}

/// The machines whose ports this level tick has already visited, by master controller.
///
/// One machine may have many controllers (its shell is made of them as readily as of
/// casing), and each of them gets a block entity tick. Without this, N controllers
/// walked the machine's P ports: N × P visits per tick, over 8 million on a 32³ shell.
/// The machine's first controller to tick claims it, so the cost is P.
struct MachineTicks {
    done: Vec<(LevelKey, [i32; 3])>,
}

impl MachineTicks {
    const fn new() -> Self {
        Self { done: Vec::new() }
    }

    /// A level tick opened: no machine has been served in it yet.
    fn begin(&mut self) {
        self.done.clear();
    }

    /// Take this tick's work for the machine whose master is `machine`.
    fn claim(&mut self, level: LevelKey, machine: [i32; 3]) -> bool {
        if self.done.contains(&(level, machine)) {
            return false;
        }
        self.done.push((level, machine));
        true
    }
}

static MACHINE_TICKS: Mutex<MachineTicks> = Mutex::new(MachineTicks::new());

/// The port visits each machine ran in the last level tick, by master controller. The
/// unit of the reviewer's finding is a (controller, port) visit, so the readout reports
/// the ports one machine served in a tick: `ports` when it is on, `0` when it is off.
struct MachineVisits {
    counts: Vec<((LevelKey, [i32; 3]), u32)>,
}

impl MachineVisits {
    const fn new() -> Self {
        Self { counts: Vec::new() }
    }

    fn record(&mut self, level: LevelKey, machine: [i32; 3], visits: u32) {
        let key = (level, machine);
        match self.counts.iter_mut().find(|(slot, _)| *slot == key) {
            Some((_, count)) => *count = visits,
            None => self.counts.push((key, visits)),
        }
    }

    fn of(&self, level: LevelKey, machine: [i32; 3]) -> u32 {
        self.counts
            .iter()
            .find(|(slot, _)| *slot == (level, machine))
            .map_or(0, |(_, count)| *count)
    }
}

static MACHINE_VISITS: Mutex<MachineVisits> = Mutex::new(MachineVisits::new());

/// Record the ports one machine served in this tick (a diagnostic the status line prints).
fn record_visits(level: LevelKey, machine: [i32; 3], visits: u32) {
    MACHINE_VISITS
        .lock()
        .expect("the machine visit lock is held for one write")
        .record(level, machine, visits);
}

/// The ports `machine` served in the last tick since the last read.
fn visits_of(level: LevelKey, machine: [i32; 3]) -> u32 {
    MACHINE_VISITS
        .lock()
        .expect("the machine visit lock is held for one read")
        .of(level, machine)
}

/// The per-port work one machine tick does, once for each of its ports.
trait PortVisitor {
    fn visit(&mut self, port: [i32; 3]);
}

/// One formed machine's port work for this tick.
///
/// The first controller of the machine to tick claims it, so N controllers cost
/// `ports.len()` visits and not `N × ports.len()`. A switched-off machine visits
/// nothing at all. Returns the ports visited.
fn visit_machine_ports<V: PortVisitor>(
    ticks: &mut MachineTicks,
    level: LevelKey,
    master: [i32; 3],
    active: bool,
    ports: &[[i32; 3]],
    visitor: &mut V,
) -> u32 {
    if !active || !ticks.claim(level, master) {
        return 0;
    }
    for port in ports {
        visitor.visit(*port);
    }
    u32::try_from(ports.len()).unwrap_or(u32::MAX)
}

/// A proven formation and the region the proof depends on.
struct Proven<T> {
    answer: Answer<T>,
    /// The level the scan ran in, as `block_changed` names it.
    level: LevelKey,
    /// The block box the answer depends on, inclusive: the machine's own box when it
    /// formed, or the largest box a machine at that controller could occupy.
    min: [i32; 3],
    max: [i32; 3],
}

/// Cloning a proof copies two `Arc`s and a small box: never the machine's coordinates,
/// whatever `T` is. (A derive would require `T: Clone` and deep-copy the record.)
impl<T> Clone for Proven<T> {
    fn clone(&self) -> Self {
        Self {
            answer: self.answer.clone(),
            level: self.level,
            min: self.min,
            max: self.max,
        }
    }
}

impl<T> Proven<T> {
    /// Whether a change at `pos` in `level` can make this answer wrong.
    fn depends_on(&self, level: LevelKey, pos: [i32; 3], part_change: bool) -> bool {
        self.level == level && change_affects(self.min, self.max, pos, part_change)
    }
}

/// The proven formations of the current topology, by controller position.
struct Formations<K, T> {
    entries: HashMap<K, Proven<T>>,
}

impl<K, T> Formations<K, T> {
    fn new() -> Self {
        Self {
            entries: HashMap::new(),
        }
    }
}

impl<K: std::hash::Hash + Eq, T> Formations<K, T> {
    /// The answer a controller (or a port) already has, shared rather than copied.
    fn get(&self, key: &K) -> Option<Answer<T>> {
        self.entries.get(key).map(|proven| proven.answer.clone())
    }

    /// Record `proven` for every controller of the component it was scanned from.
    /// Cloning the *proof* copies two `Arc`s, not the machine's coordinates.
    fn insert(&mut self, keys: impl IntoIterator<Item = K>, proven: &Proven<T>) {
        for key in keys {
            self.entries.insert(key, proven.clone());
        }
    }

    /// Drop the proofs a change at `pos` in `level` can make wrong.
    fn invalidate(&mut self, level: LevelKey, pos: [i32; 3], part_change: bool) {
        self.entries
            .retain(|_, proven| !proven.depends_on(level, pos, part_change));
    }
}

/// Whether a committed block change at `pos` can alter a machine whose proof covers
/// the box `min..=max`. Inside the box it can break or fill the shell or the
/// interior; in the one-block ring only a machine part matters, because that is what
/// can join the connected component and grow the box. Further out cannot touch it.
fn change_affects(min: [i32; 3], max: [i32; 3], pos: [i32; 3], part_change: bool) -> bool {
    let inside = |axis: usize| min[axis] <= pos[axis] && pos[axis] <= max[axis];
    if (0..3).all(inside) {
        return true;
    }
    part_change && (0..3).all(|axis| min[axis] - 1 <= pos[axis] && pos[axis] <= max[axis] + 1)
}

/// A scanned answer with the box it depends on and every block it speaks for: every
/// controller of the machine plus every port that answers through it.
type Scanned<T> = (T, [i32; 3], [i32; 3], Vec<[i32; 3]>);

/// The reactor formation at this controller, from the cache when the topology is
/// unchanged. A fresh scan is charged to this tick's budget.
fn cached_scan(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Answer<Formed> {
    let reach = reactor_reach(host, level, pos);
    cached(&FORMED, host, level, pos, Budget::Tick, reach, scan)
}

/// The same for a player's click, a command or a capability call: one scan, because
/// it is a single user action rather than per-tick work.
fn read_scan(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Answer<Formed> {
    let reach = reactor_reach(host, level, pos);
    cached(&FORMED, host, level, pos, Budget::Action, reach, scan)
}

/// The energizer formation at this controller, charged to the tick's budget.
fn energizer_cached_scan(
    host: &dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
) -> Answer<EnergizerFormed> {
    cached(
        &ENERGIZER_FORMED,
        host,
        level,
        pos,
        Budget::Tick,
        ENERGIZER_MAX_SIDE - 1,
        scan_energizer,
    )
}

/// The energizer formation for a click, a command or a capability call.
fn energizer_read_scan(
    host: &dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
) -> Answer<EnergizerFormed> {
    cached(
        &ENERGIZER_FORMED,
        host,
        level,
        pos,
        Budget::Action,
        ENERGIZER_MAX_SIDE - 1,
        scan_energizer,
    )
}

/// The cached answer for one controller, or a fresh scan that every controller of the
/// same component then shares.
///
/// `unformed_reach` is how far from the controller an unformed group may still reach:
/// a failed scan has no box, so that region is what can make it form.
fn cached<T>(
    cache: &Proofs<T>,
    host: &dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    budget: Budget,
    unformed_reach: i32,
    scan: impl FnOnce(&dyn ServerHost, LevelRef, [i32; 3]) -> Result<Scanned<T>, String>,
) -> Answer<T> {
    let key = (level, pos);
    {
        let guard = cache
            .lock()
            .expect("the formation cache lock is held for one read");
        if let Some(hit) = guard.as_ref().and_then(|cache| cache.get(&key)) {
            return hit;
        }
    }
    if !allow_scan(budget) {
        return Err(Arc::from(UNPROVEN));
    }
    let (answer, min, max, mut keys) = match scan(host, level, pos) {
        Ok((record, min, max, keys)) => (Ok(Arc::new(record)), min, max, keys),
        Err(reason) => {
            let low = [
                pos[0] - unformed_reach,
                pos[1] - unformed_reach,
                pos[2] - unformed_reach,
            ];
            let high = [
                pos[0] + unformed_reach,
                pos[1] + unformed_reach,
                pos[2] + unformed_reach,
            ];
            (Err(Arc::from(reason)), low, high, vec![pos])
        }
    };
    if let Some(level_key) = level_key(host, level) {
        // The block the scan was asked from answers for itself too: a port's
        // capability call walks the machine once and is then a cache hit, like a
        // controller's tick.
        if !keys.contains(&pos) {
            keys.push(pos);
        }
        let proven = Proven {
            answer: answer.clone(),
            level: level_key,
            min,
            max,
        };
        cache
            .lock()
            .expect("the formation cache lock is held for one write")
            .get_or_insert_with(Formations::new)
            .insert(keys.into_iter().map(|key| (level, key)), &proven);
    }
    // A level the game cannot name cannot be invalidated precisely; it is not cached,
    // so the next tick asks again rather than trusting a proof nothing drops.
    answer
}

/// The level's key, as `block_changed` names it.
fn level_key(host: &dyn ServerHost, level: LevelRef) -> Option<LevelKey> {
    level
        .dimension()
        .id(host)
        .and_then(|id| LevelKey::parse(&id).ok())
}

/// Drop the proofs one level's committed block change can make wrong.
fn drop_proofs<T: Clone>(cache: &Proofs<T>, level: LevelKey, pos: [i32; 3], part_change: bool) {
    let mut guard = cache
        .lock()
        .expect("the formation cache lock is held for one invalidation");
    if let Some(cache) = guard.as_mut() {
        cache.invalidate(level, pos, part_change);
    }
}

/// Whether a block state is one of this mod's machine parts.
fn machine_part(level: &dyn LevelHost, state: BlockState) -> bool {
    level.state_block(state).is_some_and(|name| {
        part_of(name).is_some()
            || energizer_part_of(name).is_some()
            || reprocessor_part_of(name).is_some()
            || fluidizer_part_of(name).is_some()
            || turbine_part_of(name).is_some()
    })
}

/// Upstream's `isMachineWhole` for the energizer over the world: the pure checker walks the
/// blocks this reads, and the design comes from what it found. Every controller of the box
/// is named, so one scan answers all of them.
fn scan_energizer(
    host: &dyn ServerHost,
    level: LevelRef,
    origin: [i32; 3],
) -> Result<Scanned<EnergizerFormed>, String> {
    let shape = check_energizer_shape(|pos| energizer_part_at(host, level, pos), origin)
        .map_err(|error| error.to_string())?;
    let size = [
        (shape.max[0] - shape.min[0] + 1) as u32,
        (shape.max[1] - shape.min[1] + 1) as u32,
        (shape.max[2] - shape.min[2] + 1) as u32,
    ];
    let design = EnergizerDesign::try_new(size, shape.parts, shape.cells)
        .map_err(|error| error.to_string())?;
    let (min, max) = (shape.min, shape.max);
    // Every controller of the box and every port it answers through: one scan is the
    // whole machine, so a port's capability call is a cache hit, not a scan.
    let mut speaks_for = shape.controllers.clone();
    speaks_for.extend_from_slice(&shape.ports);
    speaks_for.extend_from_slice(&shape.charging_ports);
    speaks_for.extend_from_slice(&shape.status_displays);
    Ok((EnergizerFormed { design, shape }, min, max, speaks_for))
}

/// The reprocessor formation at this part, charged to the tick's budget.
fn reprocessor_cached_scan(
    host: &dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
) -> Answer<ReprocessorFormed> {
    cached(
        &REPROCESSOR_FORMED,
        host,
        level,
        pos,
        Budget::Tick,
        REPROCESSOR_REACH,
        scan_reprocessor,
    )
}

/// The reprocessor formation for a click, a command or a capability call.
fn reprocessor_read_scan(
    host: &dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
) -> Answer<ReprocessorFormed> {
    cached(
        &REPROCESSOR_FORMED,
        host,
        level,
        pos,
        Budget::Action,
        REPROCESSOR_REACH,
        scan_reprocessor,
    )
}

/// Upstream's `isMachineWhole` for the reprocessor over the world: the pure checker
/// walks the blocks this reads. Every functional part of the box is named, so one
/// scan answers all of them.
fn scan_reprocessor(
    host: &dyn ServerHost,
    level: LevelRef,
    origin: [i32; 3],
) -> Result<Scanned<ReprocessorFormed>, String> {
    let shape = check_reprocessor_shape(|pos| reprocessor_part_at(host, level, pos), origin)
        .map_err(|error| error.to_string())?;
    let (min, max) = (shape.min, shape.max);
    let speaks_for = vec![
        shape.controller,
        shape.waste_injector,
        shape.fluid_injector,
        shape.output_port,
        shape.power_port,
        shape.collector,
    ];
    Ok((ReprocessorFormed { shape }, min, max, speaks_for))
}

fn reprocessor_part_at(
    host: &dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
) -> Option<ReprocessorPart> {
    reprocessor_part_of(&block_at(host, level, pos)?)
}

fn reprocessor_part_of(name: &str) -> Option<ReprocessorPart> {
    match name {
        REPROCESSOR_CASING => Some(ReprocessorPart::Casing),
        REPROCESSOR_GLASS => Some(ReprocessorPart::Glass),
        REPROCESSOR_CONTROLLER => Some(ReprocessorPart::Controller),
        REPROCESSOR_WASTE => Some(ReprocessorPart::WasteInjector),
        REPROCESSOR_FLUID => Some(ReprocessorPart::FluidInjector),
        REPROCESSOR_OUTPUT => Some(ReprocessorPart::OutputPort),
        REPROCESSOR_POWER => Some(ReprocessorPart::PowerPort),
        REPROCESSOR_COLLECTOR => Some(ReprocessorPart::Collector),
        _ => None,
    }
}

/// The machine a reprocessor part belongs to *now*, from the cached-or-fresh scan
/// of the box around it. `Err` when the part is not in a current formation.
struct ReprocessorMachine {
    master: [i32; 3],
    formed: ReprocessorFormed,
}

fn reprocessor_at(
    host: &dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
) -> Result<ReprocessorMachine, Arc<str>> {
    let formed = reprocessor_read_scan(host, level, pos)?;
    if !formed.shape.in_formation(pos) {
        return Err(Arc::from("this block is not part of the reprocessor"));
    }
    Ok(ReprocessorMachine {
        master: formed.shape.master_controller(),
        formed: (*formed).clone(),
    })
}

/// The fluidizer formation at this part, charged to the tick's budget.
fn fluidizer_cached_scan(
    host: &dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
) -> Answer<FluidizerFormed> {
    cached(
        &FLUIDIZER_FORMED,
        host,
        level,
        pos,
        Budget::Tick,
        FLUIDIZER_REACH,
        scan_fluidizer,
    )
}

/// The fluidizer formation for a click, a command or a capability call.
fn fluidizer_read_scan(
    host: &dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
) -> Answer<FluidizerFormed> {
    cached(
        &FLUIDIZER_FORMED,
        host,
        level,
        pos,
        Budget::Action,
        FLUIDIZER_REACH,
        scan_fluidizer,
    )
}

/// Upstream's `isMachineWhole` for the fluidizer over the world: the pure checker
/// walks the blocks this reads. Every functional part of the box is named, so one
/// scan answers all of them.
fn scan_fluidizer(
    host: &dyn ServerHost,
    level: LevelRef,
    origin: [i32; 3],
) -> Result<Scanned<FluidizerFormed>, String> {
    let shape = check_fluidizer_shape(|pos| fluidizer_part_at(host, level, pos), origin)
        .map_err(|error| error.to_string())?;
    let (min, max) = (shape.min, shape.max);
    let mut speaks_for = shape.controllers.clone();
    speaks_for.extend_from_slice(&shape.solid_injectors);
    speaks_for.extend_from_slice(&shape.fluid_injectors);
    speaks_for.extend_from_slice(&shape.output_ports);
    speaks_for.extend_from_slice(&shape.power_ports);
    Ok((FluidizerFormed { shape }, min, max, speaks_for))
}

fn fluidizer_part_at(
    host: &dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
) -> Option<FluidizerPart> {
    fluidizer_part_of(&block_at(host, level, pos)?)
}

fn fluidizer_part_of(name: &str) -> Option<FluidizerPart> {
    match name {
        FLUIDIZER_CASING => Some(FluidizerPart::Casing),
        FLUIDIZER_GLASS => Some(FluidizerPart::Glass),
        FLUIDIZER_CONTROLLER => Some(FluidizerPart::Controller),
        FLUIDIZER_SOLID => Some(FluidizerPart::SolidInjector),
        FLUIDIZER_FLUID => Some(FluidizerPart::FluidInjector),
        FLUIDIZER_OUTPUT => Some(FluidizerPart::OutputPort),
        FLUIDIZER_POWER => Some(FluidizerPart::PowerPort),
        _ => None,
    }
}

/// The machine a fluidizer part belongs to *now*, from the cached-or-fresh scan
/// of the box around it. `Err` when the part is not in a current formation.
struct FluidizerMachine {
    master: [i32; 3],
    formed: FluidizerFormed,
}

fn fluidizer_at(
    host: &dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
) -> Result<FluidizerMachine, Arc<str>> {
    let formed = fluidizer_read_scan(host, level, pos)?;
    if !formed.shape.in_formation(pos) {
        return Err(Arc::from("this block is not part of the fluidizer"));
    }
    let Some(master) = formed.shape.master_controller() else {
        return Err(Arc::from("the fluidizer has no controller"));
    };
    Ok(FluidizerMachine {
        master,
        formed: (*formed).clone(),
    })
}

// ---------------------------------------------------------------------------
// The turbine (0.2.26): its formation, its machine and its state
// ---------------------------------------------------------------------------

/// The turbine formation at this part, charged to the tick's budget.
fn turbine_cached_scan(
    host: &dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
) -> Answer<TurbineFormed> {
    let reach = turbine_reach(host, level, pos);
    cached(
        &TURBINE_FORMED,
        host,
        level,
        pos,
        Budget::Tick,
        reach,
        scan_turbine,
    )
}

/// The turbine formation for a click, a command or a capability call.
fn turbine_read_scan(
    host: &dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
) -> Answer<TurbineFormed> {
    let reach = turbine_reach(host, level, pos);
    cached(
        &TURBINE_FORMED,
        host,
        level,
        pos,
        Budget::Action,
        reach,
        scan_turbine,
    )
}

/// How far an unformed turbine group may reach from `pos`: the basic variant's
/// box is 10 tall, the reinforced one 32 at the config defaults.
fn turbine_reach(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> i32 {
    match block_at(host, level, pos)
        .as_deref()
        .and_then(turbine_variant_of)
    {
        Some(TurbineVariant::Reinforced) => RT_REACH,
        _ => TURBINE_REACH,
    }
}

/// The turbine around `origin`, by upstream's `isMachineWhole`: the pure checker
/// walks the blocks this reads, and the rotor/coil parameters come from what it
/// found. Every controller and port of the box is named, so one scan answers all.
/// The variant is the origin block's: upstream `isPartCompatible` refuses the
/// other variant's parts, and [`turbine_cell_at`] does the same.
fn scan_turbine(
    host: &dyn ServerHost,
    level: LevelRef,
    origin: [i32; 3],
) -> Result<Scanned<TurbineFormed>, String> {
    let variant = block_at(host, level, origin)
        .as_deref()
        .and_then(turbine_variant_of)
        .unwrap_or(TurbineVariant::Basic);
    let shape = check_turbine_shape_variant(
        |pos| turbine_cell_at(host, level, pos, variant),
        origin,
        variant,
    )
    .map_err(|error| error.to_string())?;
    let design = TurbineDesign::from_shape(&shape);
    let (min, max) = (shape.min, shape.max);
    let mut speaks_for = shape.controllers.clone();
    speaks_for.extend_from_slice(&shape.fluid_ports);
    speaks_for.extend_from_slice(&shape.power_ports);
    speaks_for.extend_from_slice(&shape.charging_ports);
    speaks_for.extend_from_slice(&shape.redstone_ports);
    speaks_for.extend_from_slice(&shape.creative_steam_generators);
    Ok((TurbineFormed { shape, design }, min, max, speaks_for))
}

/// What one cell of the turbine box is, from the world. Only the origin
/// variant's parts count; the other variant's block is a foreign block.
fn turbine_cell_at(
    host: &dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    variant: TurbineVariant,
) -> TurbineCell {
    let Some(name) = block_at(host, level, pos) else {
        return TurbineCell::Air;
    };
    if let Some(part) = turbine_part_of_variant(&name, variant) {
        TurbineCell::Part(part)
    } else if let Some(material) = coil_material_of(&name) {
        TurbineCell::Coil(material)
    } else if name == "minecraft:air"
        || name == "minecraft:cave_air"
        || name == "minecraft:void_air"
    {
        TurbineCell::Air
    } else {
        TurbineCell::Other
    }
}

/// The turbine part a block id is, across both variants: the union the cache
/// invalidation and the unformed-reach check need.
fn turbine_part_of(name: &str) -> Option<TurbinePart> {
    Some(match name {
        TURBINE_CASING | RT_CASING => TurbinePart::Casing,
        TURBINE_GLASS | RT_GLASS => TurbinePart::Glass,
        TURBINE_CONTROLLER | RT_CONTROLLER => TurbinePart::Controller,
        TURBINE_BEARING | RT_BEARING => TurbinePart::RotorBearing,
        TURBINE_SHAFT | RT_SHAFT => TurbinePart::RotorShaft,
        TURBINE_BLADE | RT_BLADE => TurbinePart::RotorBlade,
        TURBINE_FLUID_PORT | RT_FLUID_PORT => TurbinePart::FluidPort,
        TURBINE_POWER_PORT | RT_POWER_PORT => TurbinePart::PowerPort,
        T_CHARGING_PORT | RT_CHARGING_PORT => TurbinePart::ChargingPort,
        T_REDSTONE_PORT | RT_REDSTONE_PORT => TurbinePart::RedstonePort,
        T_CREATIVE_STEAM | RT_CREATIVE_STEAM => TurbinePart::CreativeSteamGenerator,
        _ => return None,
    })
}

/// The variant a turbine block id belongs to, if it is a turbine part.
fn turbine_variant_of(name: &str) -> Option<TurbineVariant> {
    turbine_part_of(name)?;
    if name.starts_with("bigreactors:reinforced_turbine") {
        Some(TurbineVariant::Reinforced)
    } else {
        Some(TurbineVariant::Basic)
    }
}

/// The part a block id is *of the given variant*: upstream's `isPartCompatible`
/// refuses the other variant's parts, so a basic casing in a reinforced shell
/// reads as no part (a hole).
fn turbine_part_of_variant(name: &str, variant: TurbineVariant) -> Option<TurbinePart> {
    if turbine_variant_of(name) != Some(variant) {
        return None;
    }
    turbine_part_of(name)
}

/// The coil material a block id is (`TurbineGameData.registerCoils` registers
/// `c:storage_blocks/*` tags; this port maps the vanilla members by direct id,
/// as it does the reactor moderators).
fn coil_material_of(name: &str) -> Option<CoilMaterial> {
    Some(match name {
        "minecraft:iron_block" => COIL_IRON,
        "minecraft:gold_block" => COIL_GOLD,
        "minecraft:copper_block" => COIL_COPPER,
        "minecraft:netherite_block" => COIL_NETHERITE,
        _ => return None,
    })
}

/// The machine a turbine part belongs to *now*, from the cached-or-fresh scan of
/// the box around it. `Err` when the part is not in a current formation.
struct TurbineMachine {
    master: [i32; 3],
    formed: TurbineFormed,
}

fn turbine_at(
    host: &dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
) -> Result<TurbineMachine, Arc<str>> {
    let formed = turbine_read_scan(host, level, pos)?;
    if !formed.shape.in_formation(pos) {
        return Err(Arc::from("this block is not part of the turbine"));
    }
    let Some(master) = formed.shape.master_controller() else {
        return Err(Arc::from("the turbine has no controller"));
    };
    Ok(TurbineMachine {
        master,
        formed: (*formed).clone(),
    })
}

/// The turbine's saved state from the master controller's compound.
fn turbine_state(nbt: &Compound) -> Turbine {
    let mut turbine = Turbine::new();
    turbine.active = read_bool(nbt, "active");
    turbine.inductor = read_bool(nbt, "inductor");
    turbine.rotor_energy = read_f64(nbt, "rotor_energy").unwrap_or(0.0) as f32;
    let whole = f64::from(read_int(nbt, "energy").max(0));
    turbine.energy = whole + read_f64(nbt, "energy_fraction").unwrap_or(0.0);
    turbine.steam = read_int(nbt, "steam").max(0);
    turbine.water = read_int(nbt, "water").max(0);
    turbine.max_intake_rate = read_optional_int(nbt, "maxintake");
    turbine.energy_last = read_f64(nbt, "energylast").unwrap_or(0.0);
    turbine.fluid_last = read_int(nbt, "fluidlast");
    turbine.rotor_efficiency_last = read_f64(nbt, "rotorlast").unwrap_or(1.0) as f32;
    turbine
}

fn store_turbine(nbt: &mut Compound, turbine: &Turbine) {
    write_bool(nbt, "active", turbine.active);
    write_bool(nbt, "inductor", turbine.inductor);
    write_f64(nbt, "rotor_energy", f64::from(turbine.rotor_energy));
    write_int(nbt, "energy", turbine.energy as i32);
    write_f64(
        nbt,
        "energy_fraction",
        turbine.energy - f64::from(turbine.energy as i32),
    );
    write_int(nbt, "steam", turbine.steam);
    write_int(nbt, "water", turbine.water);
    if let Some(rate) = turbine.max_intake_rate {
        write_int(nbt, "maxintake", rate);
    }
    write_f64(nbt, "energylast", turbine.energy_last);
    write_int(nbt, "fluidlast", turbine.fluid_last);
    write_f64(nbt, "rotorlast", f64::from(turbine.rotor_efficiency_last));
}

/// One server tick of a formed turbine: the master controller runs the rotor
/// physics, then the taps take their share of the buffer.
fn turbine_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let Some(level) = in_place_level(host) else {
        return;
    };
    let pos = event.pos;
    let Ok(formed) = turbine_cached_scan(host, level, pos) else {
        return;
    };
    let shape = formed.shape.clone();
    if !shape.owns_tick(pos) {
        return;
    }
    let mut turbine = turbine_state(&event.entity.nbt);
    turbine.tick(&formed.design);
    let capacity = f64::from(formed.design.energy_capacity);
    if turbine.energy > capacity {
        turbine.energy = capacity;
    }
    fill_creative_steam(&formed, &mut turbine);
    charge_turbine_ports(host, level, &formed, &mut turbine);
    fill_turbine_taps(host, level, &formed, &mut turbine);
    for port in &shape.fluid_ports {
        if port_direction(host, level, *port) == IoDirection::Output {
            queue_fluid(level, *port);
        }
    }
    for tap in &shape.power_ports {
        queue_tap(level, *tap);
    }
    store_turbine(&mut event.entity.nbt, &turbine);
}

/// The creative steam generator fills the input tank every tick
/// (`TurbineCreativeSteamGenerator.onMultiblockServerTick`: the input fluid
/// handler is filled with the hard intake limit, capped by the tank's room).
/// Upstream does not check the machine's active state for this fill.
fn fill_creative_steam(formed: &TurbineFormed, turbine: &mut Turbine) {
    let amount = formed.design.max_intake_rate;
    for _ in &formed.shape.creative_steam_generators {
        turbine.insert_steam(&formed.design, amount);
    }
}

/// One tick of the turbine's charging ports (`ChargingPortHandlerForgeEnergy`):
/// each port offers its input item the variant's charger rate, capped by the
/// buffer, and only what the item took leaves the buffer.
fn charge_turbine_ports(
    host: &mut dyn ServerHost,
    level: LevelRef,
    formed: &TurbineFormed,
    turbine: &mut Turbine,
) {
    let rate = u32::try_from(formed.shape.variant.charger_rate()).unwrap_or(0);
    for port in &formed.shape.charging_ports {
        let held = turbine.energy.max(0.0) as u32;
        let offer = rate.min(held);
        if offer == 0 {
            continue;
        }
        let moved = charge_one(host, level, *port, offer);
        turbine.energy -= f64::from(moved);
    }
}

/// Hands each power tap up to its own buffer from the machine's buffer (the
/// reactor tap's rule: the tap holds one tick of the variant's extraction rate).
fn fill_turbine_taps(
    host: &mut dyn ServerHost,
    level: LevelRef,
    formed: &TurbineFormed,
    turbine: &mut Turbine,
) {
    let tap_capacity = formed.shape.variant.max_extraction_rate();
    for tap in &formed.shape.power_ports {
        let Some(entity) = host.block_entity(level, *tap) else {
            continue;
        };
        let data = entity.data(host).unwrap_or_default();
        let stored = read_int(&data, "energy").max(0);
        let room = tap_capacity.saturating_sub(stored);
        let moved = f64::from(room).min(turbine.energy).max(0.0);
        if moved < 1.0 {
            continue;
        }
        let moved = moved as i32;
        let mut patch = Compound::new();
        write_int(&mut patch, "energy", stored + moved);
        if matches!(entity.merge_data(host, patch), Ok(true)) {
            turbine.energy -= f64::from(moved);
        }
    }
}

// ---------------------------------------------------------------------------
// The redstone port's sensor setting (0.2.28)
// ---------------------------------------------------------------------------

/// The redstone port's saved setting, upstream's `setting` compound keys
/// (`TurbineSensorSetting.syncDataTo`: sensor, behavior, v1, v2) and the last
/// sampled signal for the input behaviours' edge detection.
const RS_SENSOR: &str = "redstone_sensor";
const RS_BEHAVIOR: &str = "redstone_behavior";
const RS_V1: &str = "redstone_v1";
const RS_V2: &str = "redstone_v2";
const RS_LAST_POWER: &str = "redstone_last_power";

/// The redstone port's setting from its saved compound (`TurbineSensorSetting`).
fn redstone_setting(nbt: &Compound) -> RedstoneSetting {
    let sensor = read_str(nbt, RS_SENSOR)
        .as_deref()
        .and_then(RedstoneSensor::parse)
        .unwrap_or(RedstoneSensor::Disabled);
    let behavior = read_str(nbt, RS_BEHAVIOR)
        .as_deref()
        .and_then(RedstoneBehavior::parse)
        .unwrap_or(RedstoneBehavior::Disabled);
    RedstoneSetting::new(sensor, behavior, read_int(nbt, RS_V1), read_int(nbt, RS_V2))
}

/// Writes the redstone port's setting into its saved compound.
fn store_redstone_setting(nbt: &mut Compound, setting: RedstoneSetting) {
    write_str(nbt, RS_SENSOR, setting.sensor.name());
    write_str(nbt, RS_BEHAVIOR, setting.behavior.name());
    write_int(nbt, RS_V1, setting.v1);
    write_int(nbt, RS_V2, setting.v2);
}

/// A redstone port's setting as one readable phrase (the GUI's own labels).
fn redstone_text(setting: RedstoneSetting) -> String {
    if setting.sensor == RedstoneSensor::Disabled {
        return "sensor disabled".to_owned();
    }
    let sensor = setting.sensor.name();
    let behavior = setting.behavior.name();
    if setting.behavior == RedstoneBehavior::ActiveWhileBetween {
        return format!("sensor {sensor}, {behavior} {}..{}", setting.v1, setting.v2);
    }
    format!("sensor {sensor}, {behavior} {}", setting.v1)
}

/// One redstone port's published answer: its level and position, and whether it emits.
type RedstoneOutput = ((LevelKey, [i32; 3]), bool);

/// One queued input action and the machine whose master it acts on.
type QueuedRedstoneInput = (LevelRef, [i32; 3], InputAction);

/// What each redstone port last published to `block_signal`, by level and position.
/// The hook is handed only a `&dyn LevelHost` - no block entity by position - so the
/// port's own server tick computes the answer and this shares it with the hook.
static REDSTONE_OUTPUT: Mutex<Vec<RedstoneOutput>> = Mutex::new(Vec::new());

/// The input actions ports sampled this tick, applied at `level_tick_post` after
/// every block entity has ticked: a port's write during its own tick could be
/// overwritten by the controller's own save of the same compound.
static REDSTONE_INPUTS: Mutex<Vec<QueuedRedstoneInput>> = Mutex::new(Vec::new());

/// One port's published redstone answer, false for a port that never ticked.
fn redstone_output(level: LevelKey, pos: [i32; 3]) -> bool {
    let map = REDSTONE_OUTPUT
        .lock()
        .expect("the redstone output lock is held for one read");
    map.iter()
        .find(|(slot, _)| *slot == (level, pos))
        .is_some_and(|(_, active)| *active)
}

fn record_redstone_output(level: LevelKey, pos: [i32; 3], active: bool) {
    let mut map = REDSTONE_OUTPUT
        .lock()
        .expect("the redstone output lock is held for one write");
    match map.iter_mut().find(|(slot, _)| *slot == (level, pos)) {
        Some((_, value)) => *value = active,
        None => map.push(((level, pos), active)),
    }
}

fn clear_redstone_output(level: LevelKey, pos: [i32; 3]) {
    REDSTONE_OUTPUT
        .lock()
        .expect("the redstone output lock is held for one clear")
        .retain(|(slot, _)| *slot != (level, pos));
}

/// Queues an input action for this level's `level_tick_post`.
fn queue_redstone_input(level: LevelRef, master: [i32; 3], action: InputAction) {
    REDSTONE_INPUTS
        .lock()
        .expect("the redstone input lock is held for one push")
        .push((level, master, action));
}

/// One server tick of a turbine redstone port (`TurbineRedstonePortEntity
/// .onMultiblockServerTick` + `onNeighborBlockChanged`): an output sensor publishes
/// the block's redstone answer for `block_signal`; an input sensor samples the power
/// reaching the port and queues its action for `level_tick_post`.
fn turbine_redstone_port_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let Some(level) = in_place_level(host) else {
        return;
    };
    let pos = event.pos;
    let Some(level_key) = level_key(host, level) else {
        return;
    };
    let setting = redstone_setting(&event.entity.nbt);
    let formed = turbine_cached_scan(host, level, pos).ok();
    let formed = formed.filter(|formed| formed.shape.in_formation(pos));
    // The port's answer for `block_signal` (upstream `getOutputSignalPower`):
    // 15 while an output sensor's test passes, 0 for everything else.
    let answer = match &formed {
        Some(formed) if setting.sensor.is_output() => {
            turbine_output_answer(host, level, formed, setting)
        }
        _ => false,
    };
    if setting.sensor.is_input()
        && let Some(formed) = &formed
    {
        let power = level
            .best_neighbor_signal(host, pos)
            .unwrap_or(0)
            .clamp(0, 15);
        let last = read_int(&event.entity.nbt, RS_LAST_POWER);
        if power != last {
            let action = setting.input_action(power);
            let queued = formed
                .shape
                .master_controller()
                .filter(|_| action != InputAction::None);
            if let Some(master) = queued {
                queue_redstone_input(level, master, action);
            }
            write_int(&mut event.entity.nbt, RS_LAST_POWER, power);
        }
    }
    publish_redstone_output(host, level, level_key, pos, answer);
}

/// Whether an output sensor's test passes on the turbine's current value
/// (`TurbineSensorType.applyAsInt` then `SensorBehavior.outputTest`).
fn turbine_output_answer(
    host: &mut dyn ServerHost,
    level: LevelRef,
    formed: &TurbineFormed,
    setting: RedstoneSetting,
) -> bool {
    let Some(master) = formed.shape.master_controller() else {
        return false;
    };
    let Some(entity) = host.block_entity(level, master) else {
        return false;
    };
    let data = entity.data(host).unwrap_or_default();
    let turbine = turbine_state(&data);
    let value = setting.output_value(&turbine, &formed.design);
    setting.output_test(value)
}

/// One server tick of a reactor redstone port (`ReactorRedstonePortEntity`):
/// the same shape as the turbine's, over the reactor's master compound and
/// `ReactorSensorType`.
fn reactor_redstone_port_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let Some(level) = in_place_level(host) else {
        return;
    };
    let pos = event.pos;
    let Some(level_key) = level_key(host, level) else {
        return;
    };
    let setting = redstone_setting(&event.entity.nbt);
    let formed = cached_scan(host, level, pos).ok();
    let formed = formed.filter(|formed| formed.shape.in_formation(pos));
    // The port's answer for `block_signal` (upstream `getOutputSignalPower`):
    // 15 while an output sensor's test passes, 0 for everything else.
    let answer = match &formed {
        Some(formed) if setting.sensor.is_output() => {
            reactor_output_answer(host, level, formed, setting)
        }
        _ => false,
    };
    if setting.sensor.is_input()
        && let Some(formed) = &formed
    {
        let power = level
            .best_neighbor_signal(host, pos)
            .unwrap_or(0)
            .clamp(0, 15);
        let last = read_int(&event.entity.nbt, RS_LAST_POWER);
        if power != last {
            let action = setting.input_action(power);
            let queued = formed
                .shape
                .master_controller()
                .filter(|_| action != InputAction::None);
            if let Some(master) = queued {
                queue_redstone_input(level, master, action);
            }
            write_int(&mut event.entity.nbt, RS_LAST_POWER, power);
        }
    }
    publish_redstone_output(host, level, level_key, pos, answer);
}

/// Whether a reactor output sensor's test passes on the master's current state
/// (`ReactorSensorType.applyAsInt` then `SensorBehavior.outputTest`).
fn reactor_output_answer(
    host: &mut dyn ServerHost,
    level: LevelRef,
    formed: &Formed,
    setting: RedstoneSetting,
) -> bool {
    let Some(master) = formed.shape.master_controller() else {
        return false;
    };
    let Some(entity) = host.block_entity(level, master) else {
        return false;
    };
    let data = entity.data(host).unwrap_or_default();
    let reactor = reactor_state(&data);
    let value = setting.reactor_output_value(&reactor, &formed.design);
    setting.output_test(value)
}

/// Records one port's answer for `block_signal`, and when it changed wakes the
/// blocks beside it so the comparator or wire reading it asks again (upstream
/// `TurbineRedstonePortBlock.updateLitState` writes the lit state, whose neighbour
/// update is this).
fn publish_redstone_output(
    host: &mut dyn ServerHost,
    level: LevelRef,
    level_key: LevelKey,
    pos: [i32; 3],
    active: bool,
) {
    let changed = redstone_output(level_key, pos) != active;
    record_redstone_output(level_key, pos, active);
    if changed && let Some(state) = level.block_state(&*host, pos) {
        let _ = level.update_neighbors(host, pos, state, NeighbourUpdate::Neighbours);
    }
}

/// Offer a block capability handler only when the queried block really has its block
/// entity: the pin's provider closure receives the offer, and the handler is built from
/// the side the capability is queried on.
fn offer_when_present<T: ?Sized + 'static>(
    entity: Option<BlockEntityRef>,
    offer: &mut CapabilityOffer<'_, T>,
    handler: impl FnOnce(BlockSide) -> Box<T> + 'static,
) {
    if entity.is_some() {
        offer.offer(move |_, side| handler(side));
    }
}

/// The mod has no settings; the only state is the pending tap queue, which is per world.
#[derive(Default)]
struct Mod;
#[mod_api::horizon_mod]
impl Hooks for Mod {
    /// Attach a block entity to the three blocks that own one, with the capability each block
    /// exposes: the access port's slot and the tap's FE buffer.
    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        let port = r.block_key(ACCESS_PORT);
        let tap = r.block_key(POWER_TAP);
        let r_port = r.block_key(R_ACCESS_PORT);
        let r_tap = r.block_key(R_POWER_TAP);
        let access_container = || ModContainer {
            slots: PORT_SLOTS,
            faces: std::array::from_fn(|_| (0..PORT_SLOTS).collect()),
            inputs: vec![PORT_INPUT_SLOT],
            outputs: vec![PORT_OUTPUT_SLOT],
            menu: None,
            facing: None,
        };
        r.block_container(&port, access_container());
        r.block_container(&r_port, access_container());
        // The charging port: one input slot the master tick charges in, one
        // output slot a finished (or ejected) item moves to (upstream's
        // 1 + 1 handler inventories). Every face reaches both slots, as the
        // access port's single slot is reached.
        let charge_port = r.block_key(CHARGE_PORT);
        let r_charge_port = r.block_key(R_CHARGE_PORT);
        let charging_container = || ModContainer {
            slots: CHARGE_SLOTS,
            faces: std::array::from_fn(|_| (0..CHARGE_SLOTS).collect()),
            inputs: vec![CHARGE_INPUT_SLOT],
            outputs: vec![CHARGE_OUTPUT_SLOT],
            menu: None,
            facing: None,
        };
        r.block_container(&charge_port, charging_container());
        r.block_container(&r_charge_port, charging_container());
        // The energizer's charging port carries the same 1in/1out handler
        // inventories (`IChargingPortHandler.create(system, this, 1, 1)`).
        let energizer_charge_port = r.block_key(ENERGIZER_CHARGE_PORT);
        r.block_container(&energizer_charge_port, charging_container());
        // Upstream's active tap only gives; every face may drain it. Each
        // variant's tap buffers one tick of its own extraction rate
        // (basic 50,000 FE/t, reinforced 50,000,000 FE/t).
        let tap_buffer = |capacity: i32| ModEnergyBuffer {
            capacity,
            max_insert: 0,
            max_extract: capacity,
            insert_faces: [false; 6],
            extract_faces: [true; 6],
            facing: None,
        };
        r.block_energy(&tap, tap_buffer(TAP_CAPACITY));
        r.block_energy(&r_tap, tap_buffer(R_TAP_CAPACITY));
        // The energizer: the controller owns the buffer, and the power port answers the energy
        // capability with that buffer, as upstream's passive port does. A custom handler rather
        // than `block_energy` because the amount is a u64 in the controller, the direction is
        // per-port, and an unformed port must expose nothing.
        let energizer_port = r.block_key(ENERGIZER_PORT);
        let energizer_controller = r
            .block_entity_type(ENERGIZER_CONTROLLER)
            .blocks(&[ENERGIZER_CONTROLLER])
            .build();
        let energizer_port_kind = r
            .block_entity_type(ENERGIZER_PORT)
            .blocks(&[ENERGIZER_PORT])
            .build();
        r.block_entity_part(&energizer_controller, EnergizerControllerPart)
            .expect("a block entity type this mod declares takes its own part");
        r.block_entity_part(&energizer_port_kind, EnergizerPortPart)
            .expect("a block entity type this mod declares takes its own part");
        // The energizer charging port's block entity holds its two slots; the
        // master controller charges them, as the reactor's master does.
        let energizer_charging_kind = r
            .block_entity_type(ENERGIZER_CHARGE_PORT)
            .blocks(&[ENERGIZER_CHARGE_PORT])
            .build();
        r.block_entity_part(&energizer_charging_kind, ChargingPortPart)
            .expect("a block entity type this mod declares takes its own part");
        // The status display's block entity is a plain part (`EnergizerStatusDisplayEntity`):
        // no slots, no capability and no tick - the status command reads the master.
        let energizer_status_kind = r
            .block_entity_type(ENERGIZER_STATUS)
            .blocks(&[ENERGIZER_STATUS])
            .build();
        r.block_entity_part(&energizer_status_kind, EnergizerStatusPart)
            .expect("a block entity type this mod declares takes its own part");
        r.block_capability(&ENERGY, &energizer_port, |_, _, _, _, entity, offer| {
            offer_when_present(entity, offer, |at| Box::new(PortEnergy { at }));
        });
        // The controller also answers the energy capability as a receive face, as upstream
        // exposes the reactor's buffer on every part: another machine's port can push FE in.
        let controller_block = r.block_key(CONTROLLER);
        let reinforced_controller_block = r.block_key(R_CONTROLLER);
        let controller = r
            .block_entity_type(CONTROLLER)
            .blocks(&[CONTROLLER])
            .build();
        let reinforced_controller = r
            .block_entity_type(R_CONTROLLER)
            .blocks(&[R_CONTROLLER])
            .build();
        let port_kind = r
            .block_entity_type(ACCESS_PORT)
            .blocks(&[ACCESS_PORT])
            .build();
        let reinforced_port_kind = r
            .block_entity_type(R_ACCESS_PORT)
            .blocks(&[R_ACCESS_PORT])
            .build();
        let tap_kind = r.block_entity_type(POWER_TAP).blocks(&[POWER_TAP]).build();
        let reinforced_tap_kind = r
            .block_entity_type(R_POWER_TAP)
            .blocks(&[R_POWER_TAP])
            .build();
        let charging_kind = r
            .block_entity_type(CHARGE_PORT)
            .blocks(&[CHARGE_PORT])
            .build();
        let reinforced_charging_kind = r
            .block_entity_type(R_CHARGE_PORT)
            .blocks(&[R_CHARGE_PORT])
            .build();
        r.block_entity_part(&controller, ControllerPart)
            .expect("a block entity type this mod declares takes its own part");
        r.block_entity_part(&reinforced_controller, ControllerPart)
            .expect("a block entity type this mod declares takes its own part");
        r.block_entity_part(&port_kind, PortPart)
            .expect("a block entity type this mod declares takes its own part");
        r.block_entity_part(&reinforced_port_kind, PortPart)
            .expect("a block entity type this mod declares takes its own part");
        r.block_entity_part(&tap_kind, TapPart)
            .expect("a block entity type this mod declares takes its own part");
        r.block_entity_part(&reinforced_tap_kind, TapPart)
            .expect("a block entity type this mod declares takes its own part");
        r.block_entity_part(&charging_kind, ChargingPortPart)
            .expect("a block entity type this mod declares takes its own part");
        r.block_entity_part(&reinforced_charging_kind, ChargingPortPart)
            .expect("a block entity type this mod declares takes its own part");
        r.block_capability(&ENERGY, &controller_block, |_, _, _, _, entity, offer| {
            offer_when_present(entity, offer, |at| Box::new(ReactorInput { at }));
        });
        r.block_capability(
            &ENERGY,
            &reinforced_controller_block,
            |_, _, _, _, entity, offer| {
                offer_when_present(entity, offer, |at| Box::new(ReactorInput { at }));
            },
        );
        // The reprocessor (0.2.24): its four state-bearing parts. The controller
        // owns the machine's state; the waste injector and output port hold one
        // slot each; the fluid injector answers the tank; the power port answers
        // the energy buffer. Both capability faces are input-only, as upstream's
        // `FluidHandlerPolicyWrapper.inputOnly` and `WideEnergyStoragePolicyWrapper.inputOnly`.
        let repro_waste = r.block_key(REPROCESSOR_WASTE);
        let repro_output = r.block_key(REPROCESSOR_OUTPUT);
        let repro_fluid = r.block_key(REPROCESSOR_FLUID);
        let repro_power = r.block_key(REPROCESSOR_POWER);
        let one_slot = |input: bool| ModContainer {
            slots: REPROCESSOR_SLOTS,
            faces: std::array::from_fn(|_| (0..REPROCESSOR_SLOTS).collect()),
            inputs: if input { vec![0] } else { Vec::new() },
            outputs: if input { Vec::new() } else { vec![0] },
            menu: None,
            facing: None,
        };
        r.block_container(&repro_waste, one_slot(true));
        r.block_container(&repro_output, one_slot(false));
        let repro_controller_kind = r
            .block_entity_type(REPROCESSOR_CONTROLLER)
            .blocks(&[REPROCESSOR_CONTROLLER])
            .build();
        let repro_waste_kind = r
            .block_entity_type(REPROCESSOR_WASTE)
            .blocks(&[REPROCESSOR_WASTE])
            .build();
        let repro_output_kind = r
            .block_entity_type(REPROCESSOR_OUTPUT)
            .blocks(&[REPROCESSOR_OUTPUT])
            .build();
        let repro_fluid_kind = r
            .block_entity_type(REPROCESSOR_FLUID)
            .blocks(&[REPROCESSOR_FLUID])
            .build();
        let repro_power_kind = r
            .block_entity_type(REPROCESSOR_POWER)
            .blocks(&[REPROCESSOR_POWER])
            .build();
        r.block_entity_part(&repro_controller_kind, ReprocessorControllerPart)
            .expect("a block entity type this mod declares takes its own part");
        r.block_entity_part(&repro_waste_kind, ReprocessorWastePart)
            .expect("a block entity type this mod declares takes its own part");
        r.block_entity_part(&repro_output_kind, ReprocessorOutputPart)
            .expect("a block entity type this mod declares takes its own part");
        r.block_entity_part(&repro_fluid_kind, ReprocessorFluidPart)
            .expect("a block entity type this mod declares takes its own part");
        r.block_entity_part(&repro_power_kind, ReprocessorPowerPart)
            .expect("a block entity type this mod declares takes its own part");
        r.block_capability(&ENERGY, &repro_power, |_, _, _, _, entity, offer| {
            offer_when_present(entity, offer, |at| Box::new(ReprocessorPower { at }));
        });
        r.block_capability(&FLUIDS, &repro_fluid, |_, _, _, _, entity, offer| {
            offer_when_present(entity, offer, |at| Box::new(ReprocessorFluids { at }));
        });
        // The fluidizer (0.2.25): its fluids are the mod's own, declared here so a
        // tank can hold them (the jar's 1000/9000 mB solid rows); the solid
        // injector holds one input slot; the fluid injector answers its own
        // 8,000 mB tank; the output port answers the controller's output tank
        // (output only, `FluidHandlerPolicyWrapper.outputOnly`); the power port
        // answers the 50,000 FE buffer (input only).
        // The mod's ten world fluids (0.2.33): each is a fluid block, its
        // bucket and its flow, so a tank, a pipe and a player's bucket all
        // speak the same fluid. `WorldFluid::default()` is water's flow
        // (tick delay 5, one lost per block, slope search 4, no source
        // conversion) and registers the bucket; the jar's tints are in the
        // content's `data/bigreactors/horizon/fluid/<name>.json` look files.
        for family in FLUID_FAMILY {
            r.declare_world_fluid(family.name, WorldFluid::default());
        }
        let fluidizer_solid = r.block_key(FLUIDIZER_SOLID);
        let fluidizer_fluid = r.block_key(FLUIDIZER_FLUID);
        let fluidizer_output = r.block_key(FLUIDIZER_OUTPUT);
        let fluidizer_power = r.block_key(FLUIDIZER_POWER);
        r.block_container(
            &fluidizer_solid,
            ModContainer {
                slots: FLUIDIZER_SLOTS,
                faces: std::array::from_fn(|_| (0..FLUIDIZER_SLOTS).collect()),
                inputs: vec![0],
                outputs: Vec::new(),
                menu: None,
                facing: None,
            },
        );
        let fluidizer_tanks = {
            let mut tanks = ModFluidTanks::default();
            tanks.tanks = vec![i32::try_from(FLUIDIZER_INJECTOR_CAPACITY).unwrap_or(i32::MAX)];
            tanks.faces = std::array::from_fn(|_| vec![0]);
            tanks.inputs = vec![0];
            tanks
        };
        r.block_fluids(&fluidizer_fluid, fluidizer_tanks);
        let fluidizer_controller_kind = r
            .block_entity_type(FLUIDIZER_CONTROLLER)
            .blocks(&[FLUIDIZER_CONTROLLER])
            .build();
        let fluidizer_solid_kind = r
            .block_entity_type(FLUIDIZER_SOLID)
            .blocks(&[FLUIDIZER_SOLID])
            .build();
        let fluidizer_fluid_kind = r
            .block_entity_type(FLUIDIZER_FLUID)
            .blocks(&[FLUIDIZER_FLUID])
            .build();
        let fluidizer_output_kind = r
            .block_entity_type(FLUIDIZER_OUTPUT)
            .blocks(&[FLUIDIZER_OUTPUT])
            .build();
        let fluidizer_power_kind = r
            .block_entity_type(FLUIDIZER_POWER)
            .blocks(&[FLUIDIZER_POWER])
            .build();
        r.block_entity_part(&fluidizer_controller_kind, FluidizerControllerPart)
            .expect("a block entity type this mod declares takes its own part");
        r.block_entity_part(&fluidizer_solid_kind, FluidizerSolidPart)
            .expect("a block entity type this mod declares takes its own part");
        r.block_entity_part(&fluidizer_fluid_kind, FluidizerFluidPart)
            .expect("a block entity type this mod declares takes its own part");
        r.block_entity_part(&fluidizer_output_kind, FluidizerOutputPart)
            .expect("a block entity type this mod declares takes its own part");
        r.block_entity_part(&fluidizer_power_kind, FluidizerPowerPart)
            .expect("a block entity type this mod declares takes its own part");
        r.block_capability(&ENERGY, &fluidizer_power, |_, _, _, _, entity, offer| {
            offer_when_present(entity, offer, |at| Box::new(FluidizerPower { at }));
        });
        r.block_capability(&FLUIDS, &fluidizer_output, |_, _, _, _, entity, offer| {
            offer_when_present(entity, offer, |at| Box::new(FluidizerOutputFluids { at }));
        });
        // The turbine (0.2.26; the reinforced set and the remaining parts in
        // 0.2.27) and the reactor's active fluid port: the controller owns the
        // machine state, the fluid ports answer the water/steam tanks, the power
        // taps are the FE faces and the charging ports the item chargers. The
        // steam fluid is the port's own, declared so a tank can hold it (the
        // reactor's vapor and the turbine's input).
        // The steam fluid is declared with the world fluids above (0.2.33).
        let turbine_fluid = r.block_key(TURBINE_FLUID_PORT);
        let rturbine_fluid = r.block_key(RT_FLUID_PORT);
        let turbine_power = r.block_key(TURBINE_POWER_PORT);
        let rturbine_power = r.block_key(RT_POWER_PORT);
        let t_charge = r.block_key(T_CHARGING_PORT);
        let rt_charge = r.block_key(RT_CHARGING_PORT);
        let reactor_fluid = r.block_key(R_FLUID_PORT);
        let reactor_access = r.block_key(R_FLUID_ACCESS_PORT);
        // One block entity type per block, as the reactor registers its two
        // glass and charging-port blocks: a type's own block is its first.
        let turbine_controller_kind = r
            .block_entity_type(TURBINE_CONTROLLER)
            .blocks(&[TURBINE_CONTROLLER])
            .build();
        let rturbine_controller_kind = r
            .block_entity_type(RT_CONTROLLER)
            .blocks(&[RT_CONTROLLER])
            .build();
        let turbine_fluid_kind = r
            .block_entity_type(TURBINE_FLUID_PORT)
            .blocks(&[TURBINE_FLUID_PORT])
            .build();
        let rturbine_fluid_kind = r
            .block_entity_type(RT_FLUID_PORT)
            .blocks(&[RT_FLUID_PORT])
            .build();
        let turbine_power_kind = r
            .block_entity_type(TURBINE_POWER_PORT)
            .blocks(&[TURBINE_POWER_PORT])
            .build();
        let rturbine_power_kind = r
            .block_entity_type(RT_POWER_PORT)
            .blocks(&[RT_POWER_PORT])
            .build();
        let reactor_fluid_kind = r
            .block_entity_type(R_FLUID_PORT)
            .blocks(&[R_FLUID_PORT])
            .build();
        let reactor_access_kind = r
            .block_entity_type(R_FLUID_ACCESS_PORT)
            .blocks(&[R_FLUID_ACCESS_PORT])
            .build();
        let turbine_bearing_kind = r
            .block_entity_type(TURBINE_BEARING)
            .blocks(&[TURBINE_BEARING])
            .build();
        let rturbine_bearing_kind = r
            .block_entity_type(RT_BEARING)
            .blocks(&[RT_BEARING])
            .build();
        let turbine_charge_kind = r
            .block_entity_type(T_CHARGING_PORT)
            .blocks(&[T_CHARGING_PORT])
            .build();
        let rturbine_charge_kind = r
            .block_entity_type(RT_CHARGING_PORT)
            .blocks(&[RT_CHARGING_PORT])
            .build();
        let turbine_creative_kind = r
            .block_entity_type(T_CREATIVE_STEAM)
            .blocks(&[T_CREATIVE_STEAM])
            .build();
        let rturbine_creative_kind = r
            .block_entity_type(RT_CREATIVE_STEAM)
            .blocks(&[RT_CREATIVE_STEAM])
            .build();
        r.block_container(&t_charge, charging_container());
        r.block_container(&rt_charge, charging_container());
        for kind in [turbine_controller_kind, rturbine_controller_kind] {
            r.block_entity_part(&kind, TurbineControllerPart)
                .expect("a block entity type this mod declares takes its own part");
        }
        for kind in [turbine_fluid_kind, rturbine_fluid_kind] {
            r.block_entity_part(&kind, TurbineFluidPortPart)
                .expect("a block entity type this mod declares takes its own part");
        }
        for kind in [turbine_power_kind, rturbine_power_kind] {
            r.block_entity_part(&kind, TurbinePowerPortPart)
                .expect("a block entity type this mod declares takes its own part");
        }
        for kind in [turbine_bearing_kind, rturbine_bearing_kind] {
            r.block_entity_part(&kind, TurbineBearingPart)
                .expect("a block entity type this mod declares takes its own part");
        }
        for kind in [turbine_charge_kind, rturbine_charge_kind] {
            r.block_entity_part(&kind, TurbineChargingPortPart)
                .expect("a block entity type this mod declares takes its own part");
        }
        for kind in [turbine_creative_kind, rturbine_creative_kind] {
            r.block_entity_part(&kind, TurbineCreativeSteamPart)
                .expect("a block entity type this mod declares takes its own part");
        }
        // The redstone port answers the block's redstone hooks and keeps its own
        // sensor setting in its block entity (0.2.28). One registration covers
        // both halves: a part attached to a block entity type is attached to its
        // blocks' hooks too (the fluid port's use_item_on is the precedent), and
        // attaching it again with block_part is refused as a duplicate.
        let turbine_redstone_kind = r
            .block_entity_type(T_REDSTONE_PORT)
            .blocks(&[T_REDSTONE_PORT])
            .build();
        let rturbine_redstone_kind = r
            .block_entity_type(RT_REDSTONE_PORT)
            .blocks(&[RT_REDSTONE_PORT])
            .build();
        for kind in [turbine_redstone_kind, rturbine_redstone_kind] {
            r.block_entity_part(&kind, TurbineRedstonePortPart)
                .expect("a block entity type this mod declares takes its own part");
        }
        // The reactor's redstone port (0.2.30), the same part shape on both variants.
        let reactor_redstone_kind = r
            .block_entity_type(REDSTONE_PORT)
            .blocks(&[REDSTONE_PORT])
            .build();
        let r_reactor_redstone_kind = r
            .block_entity_type(R_REDSTONE_PORT)
            .blocks(&[R_REDSTONE_PORT])
            .build();
        for kind in [reactor_redstone_kind, r_reactor_redstone_kind] {
            r.block_entity_part(&kind, ReactorRedstonePortPart)
                .expect("a block entity type this mod declares takes its own part");
        }
        r.block_entity_part(&reactor_fluid_kind, ReactorFluidPortPart)
            .expect("a block entity type this mod declares takes its own part");
        r.block_entity_part(&reactor_access_kind, ReactorFluidAccessPortPart)
            .expect("a block entity type this mod declares takes its own part");
        r.block_capability(&FLUIDS, &turbine_fluid, |_, _, _, _, entity, offer| {
            offer_when_present(entity, offer, |at| Box::new(TurbineFluids { at }));
        });
        r.block_capability(&FLUIDS, &rturbine_fluid, |_, _, _, _, entity, offer| {
            offer_when_present(entity, offer, |at| Box::new(TurbineFluids { at }));
        });
        r.block_capability(&FLUIDS, &reactor_fluid, |_, _, _, _, entity, offer| {
            offer_when_present(entity, offer, |at| Box::new(ReactorFluid { at }));
        });
        r.block_capability(&FLUIDS, &reactor_access, |_, _, _, _, entity, offer| {
            offer_when_present(entity, offer, |at| Box::new(ReactorAccessFluid { at }));
        });
        r.block_energy(&turbine_power, tap_buffer(TURBINE_TAP_CAPACITY));
        r.block_energy(&rturbine_power, tap_buffer(RT_TAP_CAPACITY));
    }

    /// `/bigreactors status <pos>`: a read-only view of a reactor, for players and the harness
    /// (upstream has no command), and `/bigreactors insertion <pos> <0-100>`: set every
    /// assembly's control-rod insertion (upstream's GUI slider / set-all setter).
    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event.commands.push(Command::op(STATUS_USAGE, STATUS_LEVEL));
        event
            .commands
            .push(Command::op(INSERTION_USAGE, STATUS_LEVEL));
        event.commands.push(Command::op(WASTE_USAGE, STATUS_LEVEL));
        event
            .commands
            .push(Command::op(REDSTONE_USAGE, STATUS_LEVEL));
    }

    /// The `/bigreactors` command body: read a reactor's state, or set its insertion.
    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        if event.command.literals.first().map(String::as_str) != Some("bigreactors") {
            return Flow::Continue;
        }
        match event.command.literals.get(1).map(String::as_str) {
            Some("status") => {
                let Some(pos) = position_argument(event.command.argument("pos")) else {
                    feedback(host, "Usage: /bigreactors status <x> <y> <z>");
                    return Flow::Cancel;
                };
                let line = status_text(host, pos);
                feedback(host, &line);
                Flow::Cancel
            }
            Some("insertion") => {
                let pos = position_argument(event.command.argument("pos"));
                let percent = integer_argument(event.command.argument("percent"));
                let (Some(pos), Some(percent)) = (pos, percent) else {
                    feedback(host, "Usage: /bigreactors insertion <x> <y> <z> <0-100>");
                    return Flow::Cancel;
                };
                let line = set_insertion_text(host, pos, percent);
                feedback(host, &line);
                Flow::Cancel
            }
            Some("waste") => {
                let pos = position_argument(event.command.argument("pos"));
                let mode = word_argument(event.command.argument("mode"));
                let (Some(pos), Some(mode)) = (pos, mode) else {
                    feedback(
                        host,
                        "Usage: /bigreactors waste <x> <y> <z> <automatic|manual>",
                    );
                    return Flow::Cancel;
                };
                let line = set_waste_text(host, pos, mode);
                feedback(host, &line);
                Flow::Cancel
            }
            Some("redstone") => {
                let pos = position_argument(event.command.argument("pos"));
                let sensor = word_argument(event.command.argument("sensor"));
                let behavior = word_argument(event.command.argument("behavior"));
                let value = integer_argument(event.command.argument("value"));
                let second = integer_argument(event.command.argument("value2"));
                let (Some(pos), Some(value)) = (pos, value) else {
                    feedback(host, REDSTONE_HINT);
                    return Flow::Cancel;
                };
                let (Some(sensor), Some(behavior)) = (sensor, behavior) else {
                    feedback(host, REDSTONE_HINT);
                    return Flow::Cancel;
                };
                let line = set_redstone_text(host, pos, sensor, behavior, value, second);
                feedback(host, &line);
                Flow::Cancel
            }
            _ => Flow::Continue,
        }
    }

    /// A committed block change drops only the formations it can touch: one inside a
    /// machine's box can break the shell or fill the interior, and a machine part in the
    /// one-block ring can join the component and grow the box. An unrelated break leaves
    /// every proof standing, so the controllers do not all scan again on the next tick.
    fn block_changed(&self, level: &dyn LevelHost, event: &mut BlockChangedEvent) {
        let part_change = machine_part(level, event.old) || machine_part(level, event.new);
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let key = event.dimension.key();
        drop_proofs(&FORMED, key, pos, part_change);
        drop_proofs(&ENERGIZER_FORMED, key, pos, part_change);
        drop_proofs(&REPROCESSOR_FORMED, key, pos, part_change);
        drop_proofs(&FLUIDIZER_FORMED, key, pos, part_change);
        drop_proofs(&TURBINE_FORMED, key, pos, part_change);
        // A replaced block's published redstone answer dies with it; a new port
        // publishes its own on its next tick.
        clear_redstone_output(key, pos);
    }

    /// Right-clicking the Controller switches the reactor on or off; upstream's button for that
    /// is in the controller's GUI, which this slice does not have.
    fn right_click_block(&self, host: HostSide, event: &mut RightClickBlockEvent<'_>) -> Flow {
        let HostSide::Server(host) = host else {
            return Flow::Continue;
        };
        let pos = event.click.pos;
        let Some(level) = in_place_level(host) else {
            return Flow::Continue;
        };
        let Some(block) = block_at(host, level, pos) else {
            return Flow::Continue;
        };
        let message = match block.as_str() {
            CONTROLLER | R_CONTROLLER => match read_scan(host, level, pos) {
                Ok(formed) => {
                    // Every controller of a machine is the same control surface:
                    // the state lives in the master, so a click on a second
                    // controller switches the one machine (as the energizer does).
                    let Some(master) = formed.shape.master_controller() else {
                        return Flow::Continue;
                    };
                    let Some(entity) = host.block_entity(level, master) else {
                        return Flow::Continue;
                    };
                    let mut reactor = reactor_state(&entity.data(host).unwrap_or_default());
                    let active = reactor.toggle();
                    let mut patch = Compound::new();
                    store_reactor(&mut patch, &reactor);
                    if entity.merge_data(host, patch).is_err() {
                        return Flow::Continue;
                    }
                    if active {
                        "Reactor is on".to_owned()
                    } else {
                        "Reactor is off".to_owned()
                    }
                }
                Err(reason) => format!("The reactor did not form: {reason}"),
            },
            ENERGIZER_CONTROLLER => match machine_at(host, level, pos) {
                Ok(machine) => {
                    // Every controller of a machine is the same control surface: the
                    // state lives in the master, so a click on a second controller
                    // switches the one machine.
                    let Some(entity) = host.block_entity(level, machine.master) else {
                        return Flow::Continue;
                    };
                    let mut energizer = energizer_state(&entity.data(host).unwrap_or_default());
                    let active = energizer.toggle();
                    let mut patch = Compound::new();
                    store_energizer(&mut patch, &energizer);
                    if entity.merge_data(host, patch).is_err() {
                        return Flow::Continue;
                    }
                    if active {
                        "Energizer is on".to_owned()
                    } else {
                        "Energizer is off".to_owned()
                    }
                }
                Err(reason) => format!("The energizer did not form: {reason}"),
            },
            ENERGIZER_PORT => {
                let Some(entity) = host.block_entity(level, pos) else {
                    return Flow::Continue;
                };
                let direction = read_direction(&entity.data(host).unwrap_or_default()).toggled();
                let mut patch = Compound::new();
                write_direction(&mut patch, direction);
                if entity.merge_data(host, patch).is_err() {
                    return Flow::Continue;
                }
                format!("Power port is {direction}")
            }
            CHARGE_PORT
            | R_CHARGE_PORT
            | ENERGIZER_CHARGE_PORT
            | T_CHARGING_PORT
            | RT_CHARGING_PORT => {
                // Upstream's GUI eject button: the input item moves to the
                // output slot (or stays if that slot is taken).
                if eject_charged(host, level, pos) {
                    "Charging Port: item ejected".to_owned()
                } else {
                    "Charging Port: nothing ejected".to_owned()
                }
            }
            REPROCESSOR_CONTROLLER => match reprocessor_at(host, level, pos) {
                Ok(machine) => {
                    let Some(entity) = host.block_entity(level, machine.master) else {
                        return Flow::Continue;
                    };
                    let mut reprocessor = reprocessor_state(&entity.data(host).unwrap_or_default());
                    let active = reprocessor.toggle();
                    let mut patch = Compound::new();
                    store_reprocessor(&mut patch, &reprocessor);
                    if entity.merge_data(host, patch).is_err() {
                        return Flow::Continue;
                    }
                    if active {
                        "Reprocessor is on".to_owned()
                    } else {
                        "Reprocessor is off".to_owned()
                    }
                }
                Err(reason) => format!("The reprocessor did not form: {reason}"),
            },
            FLUIDIZER_CONTROLLER => match fluidizer_at(host, level, pos) {
                Ok(machine) => {
                    let Some(entity) = host.block_entity(level, machine.master) else {
                        return Flow::Continue;
                    };
                    let mut fluidizer = fluidizer_state(&entity.data(host).unwrap_or_default());
                    let active = fluidizer.toggle();
                    let mut patch = Compound::new();
                    store_fluidizer(&mut patch, &fluidizer);
                    if entity.merge_data(host, patch).is_err() {
                        return Flow::Continue;
                    }
                    if active {
                        "Fluidizer is on".to_owned()
                    } else {
                        "Fluidizer is off".to_owned()
                    }
                }
                Err(reason) => format!("The fluidizer did not form: {reason}"),
            },
            TURBINE_CONTROLLER | RT_CONTROLLER => {
                let now = level.game_time(host).unwrap_or(0);
                if !act_once_per_click(event.click.player, pos, now) {
                    return Flow::Continue;
                }
                match turbine_at(host, level, pos) {
                    Ok(machine) => {
                        let Some(entity) = host.block_entity(level, machine.master) else {
                            return Flow::Continue;
                        };
                        let mut turbine = turbine_state(&entity.data(host).unwrap_or_default());
                        let active = turbine.toggle();
                        let mut patch = Compound::new();
                        store_turbine(&mut patch, &turbine);
                        if entity.merge_data(host, patch).is_err() {
                            return Flow::Continue;
                        }
                        if active {
                            "Turbine is on".to_owned()
                        } else {
                            "Turbine is off".to_owned()
                        }
                    }
                    Err(reason) => format!("The turbine did not form: {reason}"),
                }
            }
            TURBINE_BEARING | RT_BEARING => {
                let now = level.game_time(host).unwrap_or(0);
                if !act_once_per_click(event.click.player, pos, now) {
                    return Flow::Continue;
                }
                match turbine_read_scan(host, level, pos) {
                    Ok(formed) => match formed.shape.master_controller() {
                        Some(master) => match host.block_entity(level, master) {
                            Some(entity) => {
                                let mut turbine =
                                    turbine_state(&entity.data(host).unwrap_or_default());
                                let engaged = turbine.toggle_inductor();
                                let mut patch = Compound::new();
                                store_turbine(&mut patch, &turbine);
                                match entity.merge_data(host, patch) {
                                    Ok(_) if engaged => "Turbine inductor engaged".to_owned(),
                                    Ok(_) => "Turbine inductor disengaged".to_owned(),
                                    Err(error) => format!("Turbine inductor not saved: {error:?}"),
                                }
                            }
                            None => "The turbine controller has no block entity".to_owned(),
                        },
                        None => "The turbine has no controller".to_owned(),
                    },
                    Err(reason) => format!("The turbine did not form: {reason}"),
                }
            }
            TURBINE_FLUID_PORT | RT_FLUID_PORT | R_FLUID_PORT | R_FLUID_ACCESS_PORT => {
                // A held fluid container is the port's own use_item_on (a bucket
                // fills or empties its tank); only an empty hand toggles the port.
                if event.click.stack.is_some() {
                    return Flow::Continue;
                }
                let now = level.game_time(host).unwrap_or(0);
                if !act_once_per_click(event.click.player, pos, now) {
                    return Flow::Continue;
                }
                let Some(entity) = host.block_entity(level, pos) else {
                    return Flow::Continue;
                };
                let direction = read_direction(&entity.data(host).unwrap_or_default()).toggled();
                let mut patch = Compound::new();
                write_direction(&mut patch, direction);
                if entity.merge_data(host, patch).is_err() {
                    return Flow::Continue;
                }
                if block.as_str() == R_FLUID_ACCESS_PORT {
                    format!("Fluid access port is {direction}")
                } else {
                    format!("Fluid port is {direction}")
                }
            }
            _ => return Flow::Continue,
        };
        match host.player(event.click.player) {
            Some(player) => {
                let _ = player.action_bar(host, Text::literal(message));
            }
            None => feedback(host, &message),
        }
        *event.cancellation_result = InteractionResult::Fail;
        Flow::Cancel
    }

    /// A world opened or closed: the queued tap positions belong to that world, and so
    /// does every proven formation (its key names a level of the old one).
    fn world_lifecycle(&self, _host: &mut dyn ServerHost, _event: &mut WorldLifecycleEvent<'_>) {
        TAP_QUEUE
            .lock()
            .expect("the tap queue lock is held for one clear")
            .clear();
        FLUID_QUEUE
            .lock()
            .expect("the fluid queue lock is held for one clear")
            .clear();
        REDSTONE_INPUTS
            .lock()
            .expect("the redstone input lock is held for one clear")
            .clear();
        REDSTONE_OUTPUT
            .lock()
            .expect("the redstone output lock is held for one clear")
            .clear();
        TURBINE_FORMED
            .lock()
            .expect("the formation cache lock is held for one clear")
            .take();
        CLICKS_ACTED
            .lock()
            .expect("the click guard lock is held for one clear")
            .clear();
        FORMED
            .lock()
            .expect("the formation cache lock is held for one clear")
            .take();
        ENERGIZER_FORMED
            .lock()
            .expect("the formation cache lock is held for one clear")
            .take();
        FLUIDIZER_FORMED
            .lock()
            .expect("the formation cache lock is held for one clear")
            .take();
        MACHINE_TICKS
            .lock()
            .expect("the machine tick lock is held for one clear")
            .begin();
        SCAN_BUDGET
            .lock()
            .expect("the scan budget lock is held for one reset")
            .reset();
    }

    /// Before a level's tick: a new tick starts with the full scan share, and no machine
    /// has had its ports visited yet.
    fn level_tick_pre(&self, host: HostSide, _event: &mut LevelTickPreEvent) {
        let HostSide::Server(_host) = host else {
            return;
        };
        SCAN_BUDGET
            .lock()
            .expect("the scan budget lock is held for one refill")
            .begin_tick();
        MACHINE_TICKS
            .lock()
            .expect("the machine tick lock is held for one tick")
            .begin();
    }

    /// After a level's tick: every queued tap pushes its FE into the blocks beside it. A tap is
    /// out of the world in its own tick, which is why this happens here. This is still the
    /// tick's work (a push asks the neighbour for its `capacity`), so the share stays open
    /// until the pushes are done.
    fn level_tick_post(&self, host: HostSide, event: &mut LevelTickPostEvent) {
        let HostSide::Server(host) = host else {
            return;
        };
        let level = event.level;
        push_queued_taps(host, level);
        push_queued_fluids(host, level);
        apply_queued_redstone(host, level);
        SCAN_BUDGET
            .lock()
            .expect("the scan budget lock is held for one tick close")
            .end_tick();
    }
}

/// Push every queued tap of `level` into its neighbours, and keep the taps of other
/// levels for their own `level_tick_post`.
fn push_queued_taps(host: &mut dyn ServerHost, level: LevelRef) {
    let queued = {
        let mut queue = TAP_QUEUE
            .lock()
            .expect("the tap queue lock is held for one take");
        std::mem::take(&mut *queue)
    };
    if queued.is_empty() {
        return;
    }
    let mut later = Vec::new();
    for (tap_level, pos) in queued {
        if tap_level != level {
            later.push((tap_level, pos));
            continue;
        }
        if matches!(
            block_at(host, level, pos).as_deref(),
            Some(POWER_TAP) | Some(R_POWER_TAP) | Some(TURBINE_POWER_PORT) | Some(RT_POWER_PORT)
        ) {
            push_out(host, level, pos);
        }
    }
    if !later.is_empty() {
        TAP_QUEUE
            .lock()
            .expect("the tap queue lock is held for one append")
            .extend(later);
    }
}

/// Push every queued fluid port of `level` into its neighbours, and keep the
/// ports of other levels for their own `level_tick_post`.
fn push_queued_fluids(host: &mut dyn ServerHost, level: LevelRef) {
    let queued = {
        let mut queue = FLUID_QUEUE
            .lock()
            .expect("the fluid queue lock is held for one take");
        std::mem::take(&mut *queue)
    };
    if queued.is_empty() {
        return;
    }
    let mut later = Vec::new();
    for (queued_level, pos) in queued {
        if queued_level != level {
            later.push((queued_level, pos));
            continue;
        }
        let direction = port_direction(host, level, pos);
        if direction == IoDirection::Output {
            push_fluid_out(host, level, pos);
        }
    }
    if !later.is_empty() {
        FLUID_QUEUE
            .lock()
            .expect("the fluid queue lock is held for one append")
            .extend(later);
    }
}

/// Apply the redstone-port input actions sampled this tick to their machines'
/// master controllers, after every block entity has ticked, and keep the actions
/// of other levels for their own `level_tick_post`. Only the keys an action
/// touches are written, so the controller's own saved state is not clobbered.
fn apply_queued_redstone(host: &mut dyn ServerHost, level: LevelRef) {
    let queued = {
        let mut queue = REDSTONE_INPUTS
            .lock()
            .expect("the redstone input lock is held for one take");
        std::mem::take(&mut *queue)
    };
    if queued.is_empty() {
        return;
    }
    let mut later = Vec::new();
    for (queued_level, master, action) in queued {
        if queued_level != level {
            later.push((queued_level, master, action));
            continue;
        }
        let Some(entity) = host.block_entity(level, master) else {
            continue;
        };
        let data = entity.data(host).unwrap_or_default();
        let mut patch = Compound::new();
        match action {
            InputAction::None => continue,
            InputAction::SetActive(on) => write_bool(&mut patch, "active", on),
            InputAction::ToggleActive => {
                write_bool(&mut patch, "active", !read_bool(&data, "active"));
            }
            InputAction::SetInductor(on) => write_bool(&mut patch, "inductor", on),
            InputAction::ToggleInductor => {
                write_bool(&mut patch, "inductor", !read_bool(&data, "inductor"));
            }
            InputAction::SetInsertion(value) => {
                let Ok(formed) = cached_scan(host, level, master) else {
                    continue;
                };
                if !formed.shape.owns_tick(master) {
                    continue;
                }
                let mut reactor = reactor_state(&data);
                let clamped = reactor.set_insertion(value);
                write_int(&mut patch, "insertion", clamped);
            }
            InputAction::ChangeInsertion(delta) => {
                let Ok(formed) = cached_scan(host, level, master) else {
                    continue;
                };
                if !formed.shape.owns_tick(master) {
                    continue;
                }
                let mut reactor = reactor_state(&data);
                let clamped = reactor.set_insertion(reactor.insertion + delta);
                write_int(&mut patch, "insertion", clamped);
            }
            InputAction::EjectWaste => {
                // Upstream's ejectWaste(false) forces the ejection regardless of
                // the Automatic/Manual setting, into every solid access port.
                let Ok(formed) = cached_scan(host, level, master) else {
                    continue;
                };
                if !formed.shape.owns_tick(master) {
                    continue;
                }
                let mut reactor = reactor_state(&data);
                for port in &formed.shape.fluid_access_ports {
                    eject_waste_fluid_port(host, level, *port, &mut reactor);
                }
                for port in &formed.shape.ports {
                    eject_waste_port(host, level, *port, &mut reactor);
                }
                write_int(&mut patch, "waste", reactor.waste);
            }
            rate => {
                // The rate actions clamp against the machine's hard limit: the
                // current formation's design (a hit of this tick's own scan).
                let Ok(formed) = turbine_cached_scan(host, level, master) else {
                    continue;
                };
                if !formed.shape.in_formation(master) {
                    continue;
                }
                let mut turbine = turbine_state(&data);
                match rate {
                    InputAction::SetIntakeRate(value) => {
                        turbine.set_max_intake_rate(&formed.design, value);
                    }
                    InputAction::SetIntakeRatePercent(value) => {
                        turbine.set_max_intake_rate_percentage(&formed.design, value);
                    }
                    InputAction::ChangeIntakeRate(delta) => {
                        turbine.change_max_intake_rate(&formed.design, delta);
                    }
                    _ => continue,
                }
                write_int(&mut patch, "maxintake", turbine.intake_rate(&formed.design));
            }
        }
        let _ = entity.merge_data(host, patch);
    }
    if !later.is_empty() {
        REDSTONE_INPUTS
            .lock()
            .expect("the redstone input lock is held for one append")
            .extend(later);
    }
}

/// The direction a fluid port is set to; an absent key is input, as upstream's
/// default port mode is.
fn port_direction(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> IoDirection {
    host.block_entity(level, pos)
        .and_then(|entity| entity.data(host))
        .map(|data| read_direction(&data))
        .unwrap_or(IoDirection::Input)
}

/// Moves an output fluid port's content into every neighbour that takes it, one
/// transaction per neighbour (insert into the neighbour, then extract exactly
/// what it took, as the energy tap's push does).
fn push_fluid_out(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    for side in Direction::ALL {
        let [dx, dy, dz] = side.normal();
        let neighbour = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
        let Some(own) = level.capability(host, &FLUIDS, pos, Some(side)) else {
            continue;
        };
        let Some(resource) = own.resource(host, 0) else {
            continue;
        };
        let available = own.amount(host, 0);
        if available == 0 {
            return;
        }
        let Some(target) = level.capability(host, &FLUIDS, neighbour, Some(side.opposite())) else {
            continue;
        };
        if !target.is_valid(host, 0, &resource) {
            continue;
        }
        let room = target
            .capacity(host, 0, &resource)
            .saturating_sub(target.amount(host, 0));
        let amount = available.min(room);
        if amount == 0 {
            continue;
        }
        let moved = resource.clone();
        let _ = host.transaction(|host, tx| -> Result<u32, ()> {
            let Some(own) = level.capability(&mut *host, &FLUIDS, pos, Some(side)) else {
                return Ok(0);
            };
            let Some(target) =
                level.capability(&mut *host, &FLUIDS, neighbour, Some(side.opposite()))
            else {
                return Ok(0);
            };
            let inserted = target.insert(&mut *host, tx, 0, &moved, amount);
            if inserted == 0 {
                return Ok(0);
            }
            let extracted = own.extract(&mut *host, tx, 0, &moved, inserted);
            if extracted != inserted {
                return Err(());
            }
            Ok(inserted)
        });
    }
}

// ---------------------------------------------------------------------------
// The three block entities: the controller, the access port and the power tap
// ---------------------------------------------------------------------------

/// The machine (`MultiblockReactorControllerEntity`).
struct ControllerPart;
/// The inventory fuel goes in through (`MultiblockReactorSolidAccessPortEntity`).
struct PortPart;
/// The FE face (`MultiblockReactorPowerTapEntity`).
struct TapPart;
/// The item charger in the shell (`ReactorChargingPortEntity`): its slots
/// hold the item being charged and the finished one; the master controller
/// does the charging, as it reaches into the access port's slot.
struct ChargingPortPart;

#[mod_api::horizon_part]
impl BlockPart for ControllerPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for ControllerPart {
    /// A fresh controller starts empty; its compound holds the reactor (see [`Reactor`]).
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick of the reactor: formation scan, fuel intake, one simulation tick, FE to
    /// the taps.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(level) = in_place_level(host) else {
            return;
        };
        let pos = event.pos;
        let Ok(formed) = cached_scan(host, level, pos) else {
            return;
        };
        if !formed.shape.owns_tick(pos) {
            // Another controller of the same machine owns the tick: upstream
            // simulates the assembled reactor once (on its master), so this
            // controller runs no second simulation in its own compound.
            return;
        }
        let mut reactor = reactor_state(&event.entity.nbt);
        let capacity = formed.design.energy_capacity();
        if reactor.energy > f64::from(capacity) {
            reactor.energy = f64::from(capacity);
        }
        // Upstream's refuel cycle ejects waste before taking fuel
        // (`performRefuelingCycle`, Automatic by default; Manual only ejects
        // when the redstone port's pulse forces it). Fluid access ports are
        // tried before solid ones, as upstream's ejectReactant tries the fluid
        // sources first.
        if reactor.waste_ejection.is_automatic() {
            for port in &formed.shape.fluid_access_ports {
                eject_waste_fluid_port(host, level, *port, &mut reactor);
            }
            for port in &formed.shape.ports {
                eject_waste_port(host, level, *port, &mut reactor);
            }
        }
        for port in &formed.shape.ports {
            // Take only the ingots the tank has room for; the rest stays in the port's
            // slot (upstream's own defect: it cleared the whole stack).
            let room = reactor.ingots_that_fit(&formed.design);
            if room <= 0 {
                break;
            }
            let ingots = take_fuel(host, level, *port, room);
            if ingots > 0 {
                reactor.insert_ingots(&formed.design, ingots);
            }
        }
        // ReactantHelper.refuelFluid: a fluid access port in input mode is a
        // fuel source too, 1 mB of fluid fuel being 1 mB of fuel.
        for port in &formed.shape.fluid_access_ports {
            take_fuel_fluid(host, level, *port, &mut reactor, &formed.design);
        }
        reactor.tick(&formed.design);
        // Upstream's reactor logic runs first, then its tickable parts
        // (`MultiblockReactor.updateServer`): every creative water generator
        // tops the coolant tank up after the simulation.
        let creative_water_generators = formed.shape.creative_water_generators.len();
        reactor.creative_water_tick(&formed.design, creative_water_generators);
        for port in &formed.shape.fluid_ports {
            if port_direction(host, level, *port) == IoDirection::Output {
                queue_fluid(level, *port);
            }
        }
        for port in &formed.shape.fluid_access_ports {
            if port_direction(host, level, *port) == IoDirection::Output {
                queue_fluid(level, *port);
            }
        }
        fill_taps(host, level, &formed, &mut reactor);
        charge_ports(host, level, &formed, &mut reactor);
        store_reactor(&mut event.entity.nbt, &reactor);
    }
}

#[mod_api::horizon_part]
impl BlockPart for PortPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for PortPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// The port itself does nothing on its tick: the controller reaches into its slot.
    fn block_entity_tick(&self, _host: &mut dyn ServerHost, _event: &mut BlockEntityTickEvent<'_>) {
    }
}

#[mod_api::horizon_part]
impl BlockPart for TapPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for TapPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// The tap cannot reach its neighbours during its own tick, so it queues itself.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(level) = in_place_level(host) else {
            return;
        };
        queue_tap(level, event.pos);
    }
}

#[mod_api::horizon_part]
impl BlockPart for ChargingPortPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for ChargingPortPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// The port itself does nothing on its tick: the controller charges its slot.
    fn block_entity_tick(&self, _host: &mut dyn ServerHost, _event: &mut BlockEntityTickEvent<'_>) {
    }
}

// ---------------------------------------------------------------------------
// The energizer: the controller and its power port
// ---------------------------------------------------------------------------

/// The energizer's machine (`EnergizerControllerEntity`).
struct EnergizerControllerPart;
/// The energizer's FE face (`EnergizerPowerPortEntity`).
struct EnergizerPortPart;
/// The energizer's readout face (`EnergizerStatusDisplayEntity`): a plain
/// shell part; the status command reads the master through it.
struct EnergizerStatusPart;

#[mod_api::horizon_part]
impl BlockPart for EnergizerControllerPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for EnergizerControllerPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: formation scan, capacity, the ports' controller reference, and the
    /// output push.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        energizer_tick(host, event);
    }
}

#[mod_api::horizon_part]
impl BlockPart for EnergizerPortPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for EnergizerPortPart {
    /// The port only holds its direction and the controller it belongs to; the controller
    /// reads and writes the machine's buffer through the capability.
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }
}

#[mod_api::horizon_part]
impl BlockPart for EnergizerStatusPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for EnergizerStatusPart {
    /// The display holds no state of its own; the machine's buffer lives in
    /// its master controller, as upstream's one assembled multiblock does.
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }
}

// ---------------------------------------------------------------------------
// The reprocessor (0.2.24): eight blocks, one fixed 3x7x3 machine
// ---------------------------------------------------------------------------

/// The machine (`ReprocessorControllerEntity`): owns on/off, the FE buffer,
/// the input tank and the operation in progress.
struct ReprocessorControllerPart;
/// The waste input (`ReprocessorAccessPortEntity`, input mode): one slot.
struct ReprocessorWastePart;
/// The product output (`ReprocessorAccessPortEntity`, output mode): one slot.
struct ReprocessorOutputPart;
/// The fluid input face (`ReprocessorFluidPortEntity`).
struct ReprocessorFluidPart;
/// The FE input face (`ReprocessorPowerPortEntity`).
struct ReprocessorPowerPart;

#[mod_api::horizon_part]
impl BlockPart for ReprocessorControllerPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for ReprocessorControllerPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        reprocessor_tick(host, event);
    }
}

/// The three plain ports hold the machine's item slots or answer its tanks;
/// none of them ticks: the master controller reaches into them.
macro_rules! plain_part {
    ($part:ty) => {
        #[mod_api::horizon_part]
        impl BlockPart for $part {}

        #[mod_api::horizon_part]
        impl BlockEntityPart for $part {
            fn block_entity(
                &self,
                _level: LevelSide,
                _event: &mut BlockEntityEvent<'_>,
            ) -> Option<Compound> {
                Some(Compound::new())
            }
        }
    };
}
plain_part!(ReprocessorWastePart);
plain_part!(ReprocessorOutputPart);
plain_part!(ReprocessorPowerPart);

#[mod_api::horizon_part]
impl BlockPart for ReprocessorFluidPart {
    /// A bucket (or any fluid container) right-clicked on the fluid injector
    /// moves its fluid into or out of the machine's tank
    /// (`FluidUtil.interactWithFluidHandler`).
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let player = host.player(click.player)?;
        let level = player.level(host)?;
        let side = Direction::ALL
            .into_iter()
            .find(|d| d.normal() == click.hit.face);
        fluid_util::interact_with_fluid_handler(host, player, click.hand, level, click.pos, side)
            .then_some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for ReprocessorFluidPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }
}

/// One server tick of a formed reprocessor: the master controller advances the
/// matched operation, spends 25 FE a tick and, on the fortieth, moves the
/// ingredients and the product through the ports.
fn reprocessor_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let Some(level) = in_place_level(host) else {
        return;
    };
    let pos = event.pos;
    let Ok(formed) = reprocessor_cached_scan(host, level, pos) else {
        return;
    };
    let shape = formed.shape.clone();
    if shape.master_controller() != pos {
        return;
    }
    let mut machine = reprocessor_state(&event.entity.nbt);
    let waste = slot_stack(host, level, shape.waste_injector);
    let waste_pair = waste
        .as_ref()
        .map(|stack| (stack.item().id(host), stack.count()));
    let matched = waste_pair
        .as_ref()
        .and_then(|(id, count)| machine.matching_recipe(id, *count))
        .copied();
    let room = matched.is_some_and(|recipe| {
        output_has_room(
            host,
            level,
            shape.output_port,
            recipe.result,
            recipe.result_count,
        )
    });
    let step = machine.tick(
        waste_pair.as_ref().map(|(id, count)| (id.as_str(), *count)),
        room,
    );
    if let ReprocessorStep::Done(recipe) = step {
        take_from_slot(host, level, shape.waste_injector, recipe.waste_count);
        add_output(
            host,
            level,
            shape.output_port,
            recipe.result,
            recipe.result_count,
        );
    }
    store_reprocessor(&mut event.entity.nbt, &machine);
}

/// The stack in slot 0 of a container block, if any.
fn slot_stack(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<ItemStack> {
    let entity = host.block_entity(level, pos)?;
    entity.item_slot(host, 0).ok().flatten()
}

/// Whether the output port can take `count` of `item` (empty, or the same item
/// below the stack limit).
fn output_has_room(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    item: &str,
    count: u32,
) -> bool {
    let Some(stack) = slot_stack(host, level, pos) else {
        return true;
    };
    let key = stack.item();
    key.id(host) == item && stack.count() + count <= host.max_stack_size(key).unwrap_or(64)
}

/// Takes `count` of slot 0's stack out of the waste injector, only when the slot
/// really lost them.
fn take_from_slot(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], count: u32) {
    let _ = host.transaction(|host, tx| -> Result<(), ()> {
        let Some(entity) = host.block_entity(level, pos) else {
            return Ok(());
        };
        let Ok(Some(stack)) = entity.item_slot(host, 0) else {
            return Ok(());
        };
        if stack.count() < count {
            return Ok(());
        }
        let split = stack.split(count);
        if matches!(entity.set_item_slot(host, tx, 0, split.remainder), Ok(true)) {
            let _ = entity.set_changed(host);
        }
        Ok(())
    });
}

/// Adds `count` of `item` to the output port's slot 0.
fn add_output(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], item: &str, count: u32) {
    let Ok(identifier) = Identifier::parse(item) else {
        return;
    };
    let Some(key) = host.item_key(&identifier) else {
        return;
    };
    let _ = host.transaction(|host, tx| -> Result<(), ()> {
        let Some(entity) = host.block_entity(level, pos) else {
            return Ok(());
        };
        let held = entity
            .item_slot(host, 0)
            .ok()
            .flatten()
            .map_or(0, |stack| stack.count());
        let Some(stack) = ItemStack::new(key, held + count) else {
            return Ok(());
        };
        if matches!(entity.set_item_slot(host, tx, 0, Some(stack)), Ok(true)) {
            let _ = entity.set_changed(host);
        }
        Ok(())
    });
}

fn reprocessor_state(nbt: &Compound) -> Reprocessor {
    let mut machine = Reprocessor::new();
    machine.active = read_bool(nbt, "active");
    machine.energy = read_int(nbt, "energy").max(0);
    machine.progress = u32::try_from(read_int(nbt, "progress").max(0)).unwrap_or(0);
    machine.fluid_amount = u32::try_from(read_int(nbt, "fluid_amount").max(0)).unwrap_or(0);
    machine.fluid_id = match nbt.get(&"fluid".into()) {
        Some(Tag::String(id)) => Some(id.to_string_lossy()),
        _ => None,
    };
    machine
}

fn store_reprocessor(nbt: &mut Compound, machine: &Reprocessor) {
    write_bool(nbt, "active", machine.active);
    write_int(nbt, "energy", machine.energy);
    write_int(
        nbt,
        "progress",
        i32::try_from(machine.progress).unwrap_or(i32::MAX),
    );
    write_int(
        nbt,
        "fluid_amount",
        i32::try_from(machine.fluid_amount).unwrap_or(i32::MAX),
    );
    match &machine.fluid_id {
        Some(id) => {
            nbt.insert("fluid".into(), Tag::String(id.as_str().into()));
        }
        None => {
            nbt.remove(&"fluid".into());
        }
    }
}

/// The FE input face: answers the machine's buffer, takes FE in, gives none
/// out (upstream's `inputOnly` energy handler on the power port).
struct ReprocessorPower {
    at: BlockSide,
}

impl ReprocessorPower {
    /// The master controller's saved compound, when this port is in a current
    /// formation; `None` otherwise (the port then answers 0).
    fn machine(&self, host: &mut dyn ServerHost) -> Option<(ReprocessorMachine, Compound)> {
        let machine = reprocessor_at(host, self.at.level, self.at.pos).ok()?;
        let entity = host.block_entity(self.at.level, machine.master)?;
        let data = entity.data(host)?;
        Some((machine, data))
    }
}

impl EnergyHandler for ReprocessorPower {
    fn amount(&self, host: &mut dyn ServerHost) -> u32 {
        self.machine(host)
            .map_or(0, |(_, data)| reprocessor_state(&data).energy.max(0) as u32)
    }

    fn capacity(&self, host: &mut dyn ServerHost) -> u32 {
        if self.machine(host).is_none() {
            return 0;
        }
        REPROCESSOR_ENERGY_CAPACITY as u32
    }

    fn insert(&self, host: &mut dyn ServerHost, _tx: &Transaction, amount: u32) -> u32 {
        let Some((machine, data)) = self.machine(host) else {
            return 0;
        };
        let mut reprocessor = reprocessor_state(&data);
        let taken = reprocessor.insert_energy(amount);
        if taken == 0 {
            return 0;
        }
        let Some(controller) = host.block_entity(self.at.level, machine.master) else {
            return 0;
        };
        let mut patch = Compound::new();
        write_int(&mut patch, "energy", reprocessor.energy);
        if controller.merge_data(host, patch).is_err() {
            return 0;
        }
        taken
    }

    fn extract(&self, _host: &mut dyn ServerHost, _tx: &Transaction, _amount: u32) -> u32 {
        0
    }
}

/// The fluid input face: answers the machine's tank, takes fluid in, drains
/// none (upstream's `inputOnly` fluid handler on the fluid injector).
struct ReprocessorFluids {
    at: BlockSide,
}

impl ReprocessorFluids {
    fn machine(&self, host: &mut dyn ServerHost) -> Option<(ReprocessorMachine, Compound)> {
        let machine = reprocessor_at(host, self.at.level, self.at.pos).ok()?;
        let entity = host.block_entity(self.at.level, machine.master)?;
        let data = entity.data(host)?;
        Some((machine, data))
    }
}

impl ResourceHandler<FluidResource> for ReprocessorFluids {
    fn size(&self, _host: &mut dyn ServerHost) -> usize {
        1
    }

    fn resource(&self, host: &mut dyn ServerHost, index: usize) -> Option<FluidResource> {
        if index != 0 {
            return None;
        }
        let (_, data) = self.machine(host)?;
        let machine = reprocessor_state(&data);
        let id = machine.fluid_id?;
        let key = host.fluid_key(&id)?;
        Some(FluidResource::of(&FluidStack::new(
            key,
            machine.fluid_amount,
        )))
    }

    fn amount(&self, host: &mut dyn ServerHost, index: usize) -> u32 {
        if index != 0 {
            return 0;
        }
        self.machine(host)
            .map_or(0, |(_, data)| reprocessor_state(&data).fluid_amount)
    }

    fn capacity(&self, host: &mut dyn ServerHost, index: usize, _resource: &FluidResource) -> u32 {
        if index != 0 || self.machine(host).is_none() {
            return 0;
        }
        REPROCESSOR_FLUID_CAPACITY
    }

    fn is_valid(&self, host: &mut dyn ServerHost, index: usize, resource: &FluidResource) -> bool {
        index == 0
            && resource
                .fluid()
                .key()
                .is_some_and(|key| Reprocessor::accepts_fluid(&key.id(host)))
    }

    fn insert(
        &self,
        host: &mut dyn ServerHost,
        _tx: &Transaction,
        index: usize,
        resource: &FluidResource,
        amount: u32,
    ) -> u32 {
        if index != 0 {
            return 0;
        }
        let Some(key) = resource.fluid().key() else {
            return 0;
        };
        let id = key.id(host);
        let Some((machine, data)) = self.machine(host) else {
            return 0;
        };
        let mut reprocessor = reprocessor_state(&data);
        let taken = reprocessor.insert_fluid(&id, amount);
        if taken == 0 {
            return 0;
        }
        let Some(controller) = host.block_entity(self.at.level, machine.master) else {
            return 0;
        };
        let mut patch = Compound::new();
        store_reprocessor(&mut patch, &reprocessor);
        if controller.merge_data(host, patch).is_err() {
            return 0;
        }
        taken
    }

    fn extract(
        &self,
        _host: &mut dyn ServerHost,
        _tx: &Transaction,
        _index: usize,
        _resource: &FluidResource,
        _amount: u32,
    ) -> u32 {
        0
    }
}

/// One server tick of a formed fluidizer: the master controller selects the
/// recipe holder its injectors imply, advances the matched operation, spends
/// `25 x multiplier` FE a tick and, on the last, consumes the inputs and stores
/// the fluid in the output tank.
fn fluidizer_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let Some(level) = in_place_level(host) else {
        return;
    };
    let pos = event.pos;
    let Ok(formed) = fluidizer_cached_scan(host, level, pos) else {
        return;
    };
    let shape = formed.shape.clone();
    if !shape.owns_tick(pos) {
        return;
    }
    let capacity = shape.tank_capacity();
    let mut machine = fluidizer_state(&event.entity.nbt);
    let recipe = fluidizer_matched(host, level, &shape, &machine);
    if let FluidizerStep::Done(recipe) = machine.tick(recipe, capacity) {
        take_from_slot(
            host,
            level,
            shape.solid_injectors[0],
            recipe.input_one_amount,
        );
        if let Some((_, count)) = recipe.input_two
            && let Some(&second) = shape.solid_injectors.get(1)
        {
            take_from_slot(host, level, second, count);
        }
    }
    store_fluidizer(&mut event.entity.nbt, &machine);
}

/// The recipe the shell's injectors select and the machine can run: the solid
/// row for one solid injector, the mixing row for two, nothing for the fluid
/// mixing holder (its rows are not carried).
fn fluidizer_matched(
    host: &mut dyn ServerHost,
    level: LevelRef,
    shape: &FluidizerShape,
    machine: &Fluidizer,
) -> Option<&'static runtime::FluidizerRecipe> {
    let capacity = shape.tank_capacity();
    match shape.injectors() {
        FluidizerInjectors::Solid => slot_pair(host, level, shape.solid_injectors[0])
            .and_then(|(id, count)| machine.matching_solid(&id, count, capacity)),
        FluidizerInjectors::SolidMixing => match (
            slot_pair(host, level, shape.solid_injectors[0]),
            slot_pair(host, level, shape.solid_injectors[1]),
        ) {
            (Some(one), Some(two)) => {
                machine.matching_mixing((&one.0, one.1), (&two.0, two.1), capacity)
            }
            _ => None,
        },
        // The fluid mixing rows are not carried (no fluid container item for
        // the mod's fluids exists in this port), so the holder runs nothing.
        FluidizerInjectors::FluidMixing | FluidizerInjectors::None => None,
    }
}

/// The item in slot 0 of a container block and its count, as owned strings.
fn slot_pair(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<(String, u32)> {
    let stack = slot_stack(host, level, pos)?;
    let id = stack.item().id(host).to_owned();
    Some((id, stack.count()))
}

fn fluidizer_state(nbt: &Compound) -> Fluidizer {
    let mut machine = Fluidizer::new();
    machine.active = read_bool(nbt, "active");
    machine.energy = read_int(nbt, "energy").max(0);
    machine.progress = u32::try_from(read_int(nbt, "progress").max(0)).unwrap_or(0);
    machine.fluid_amount = u32::try_from(read_int(nbt, "fluid_amount").max(0)).unwrap_or(0);
    machine.fluid_id = match nbt.get(&"fluid".into()) {
        Some(Tag::String(id)) => Some(id.to_string_lossy()),
        _ => None,
    };
    machine
}

fn store_fluidizer(nbt: &mut Compound, machine: &Fluidizer) {
    write_bool(nbt, "active", machine.active);
    write_int(nbt, "energy", machine.energy);
    write_int(
        nbt,
        "progress",
        i32::try_from(machine.progress).unwrap_or(i32::MAX),
    );
    write_int(
        nbt,
        "fluid_amount",
        i32::try_from(machine.fluid_amount).unwrap_or(i32::MAX),
    );
    match &machine.fluid_id {
        Some(id) => {
            nbt.insert("fluid".into(), Tag::String(id.as_str().into()));
        }
        None => {
            nbt.remove(&"fluid".into());
        }
    }
}

/// The fluidizer's machine (`FluidizerControllerEntity`): owns on/off, the FE
/// buffer, the output tank and the operation in progress.
struct FluidizerControllerPart;
/// The solid input (`FluidizerSolidInjectorEntity`): one slot.
struct FluidizerSolidPart;
/// The fluid input (`FluidizerFluidInjectorEntity`): its own 8,000 mB tank.
struct FluidizerFluidPart;
/// The fluid output (`FluidizerOutputPortEntity`): answers the machine's tank.
struct FluidizerOutputPart;
/// The FE input face (`FluidizerPowerPortEntity`).
struct FluidizerPowerPart;

#[mod_api::horizon_part]
impl BlockPart for FluidizerControllerPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for FluidizerControllerPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        fluidizer_tick(host, event);
    }
}

plain_part!(FluidizerSolidPart);
plain_part!(FluidizerOutputPart);
plain_part!(FluidizerPowerPart);

#[mod_api::horizon_part]
impl BlockPart for FluidizerFluidPart {
    /// A bucket (or any fluid container) right-clicked on the fluid injector
    /// moves its fluid into or out of the injector's tank.
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let player = host.player(click.player)?;
        let level = player.level(host)?;
        let side = Direction::ALL
            .into_iter()
            .find(|d| d.normal() == click.hit.face);
        fluid_util::interact_with_fluid_handler(host, player, click.hand, level, click.pos, side)
            .then_some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for FluidizerFluidPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }
}

/// The fluidizer's FE input face: answers the machine's buffer, takes FE in,
/// gives none out (upstream's `inputOnly` energy handler on the power port).
struct FluidizerPower {
    at: BlockSide,
}

impl FluidizerPower {
    /// The master controller's saved compound, when this port is in a current
    /// formation; `None` otherwise (the port then answers 0).
    fn machine(&self, host: &mut dyn ServerHost) -> Option<(FluidizerMachine, Compound)> {
        let machine = fluidizer_at(host, self.at.level, self.at.pos).ok()?;
        let entity = host.block_entity(self.at.level, machine.master)?;
        let data = entity.data(host)?;
        Some((machine, data))
    }
}

impl EnergyHandler for FluidizerPower {
    fn amount(&self, host: &mut dyn ServerHost) -> u32 {
        self.machine(host)
            .map_or(0, |(_, data)| fluidizer_state(&data).energy.max(0) as u32)
    }

    fn capacity(&self, host: &mut dyn ServerHost) -> u32 {
        if self.machine(host).is_none() {
            return 0;
        }
        FLUIDIZER_ENERGY_CAPACITY as u32
    }

    fn insert(&self, host: &mut dyn ServerHost, _tx: &Transaction, amount: u32) -> u32 {
        let Some((machine, data)) = self.machine(host) else {
            return 0;
        };
        let mut fluidizer = fluidizer_state(&data);
        let taken = fluidizer.insert_energy(amount);
        if taken == 0 {
            return 0;
        }
        let Some(controller) = host.block_entity(self.at.level, machine.master) else {
            return 0;
        };
        let mut patch = Compound::new();
        write_int(&mut patch, "energy", fluidizer.energy);
        if controller.merge_data(host, patch).is_err() {
            return 0;
        }
        taken
    }

    fn extract(&self, _host: &mut dyn ServerHost, _tx: &Transaction, _amount: u32) -> u32 {
        0
    }
}

/// The fluidizer's output face: answers the machine's output tank, gives fluid
/// out, takes none in (upstream's `outputOnly` fluid handler on the output port).
struct FluidizerOutputFluids {
    at: BlockSide,
}

impl FluidizerOutputFluids {
    fn machine(&self, host: &mut dyn ServerHost) -> Option<(FluidizerMachine, Compound)> {
        let machine = fluidizer_at(host, self.at.level, self.at.pos).ok()?;
        let entity = host.block_entity(self.at.level, machine.master)?;
        let data = entity.data(host)?;
        Some((machine, data))
    }
}

impl ResourceHandler<FluidResource> for FluidizerOutputFluids {
    fn size(&self, _host: &mut dyn ServerHost) -> usize {
        1
    }

    fn resource(&self, host: &mut dyn ServerHost, index: usize) -> Option<FluidResource> {
        if index != 0 {
            return None;
        }
        let (_, data) = self.machine(host)?;
        let machine = fluidizer_state(&data);
        let id = machine.fluid_id?;
        let key = host.fluid_key(&id)?;
        Some(FluidResource::of(&FluidStack::new(
            key,
            machine.fluid_amount,
        )))
    }

    fn amount(&self, host: &mut dyn ServerHost, index: usize) -> u32 {
        if index != 0 {
            return 0;
        }
        self.machine(host)
            .map_or(0, |(_, data)| fluidizer_state(&data).fluid_amount)
    }

    fn capacity(&self, host: &mut dyn ServerHost, index: usize, _resource: &FluidResource) -> u32 {
        if index != 0 {
            return 0;
        }
        self.machine(host)
            .map_or(0, |(machine, _)| machine.formed.shape.tank_capacity())
    }

    fn insert(
        &self,
        _host: &mut dyn ServerHost,
        _tx: &Transaction,
        _index: usize,
        _resource: &FluidResource,
        _amount: u32,
    ) -> u32 {
        0
    }

    fn extract(
        &self,
        host: &mut dyn ServerHost,
        _tx: &Transaction,
        index: usize,
        resource: &FluidResource,
        amount: u32,
    ) -> u32 {
        if index != 0 {
            return 0;
        }
        let Some(key) = resource.fluid().key() else {
            return 0;
        };
        let id = key.id(host);
        let Some((machine, data)) = self.machine(host) else {
            return 0;
        };
        let mut fluidizer = fluidizer_state(&data);
        if fluidizer.fluid_id.as_deref() != Some(id.as_str()) {
            return 0;
        }
        let taken = amount.min(fluidizer.fluid_amount);
        if taken == 0 {
            return 0;
        }
        fluidizer.fluid_amount -= taken;
        if fluidizer.fluid_amount == 0 {
            fluidizer.fluid_id = None;
        }
        let Some(controller) = host.block_entity(self.at.level, machine.master) else {
            return 0;
        };
        let mut patch = Compound::new();
        store_fluidizer(&mut patch, &fluidizer);
        if controller.merge_data(host, patch).is_err() {
            return 0;
        }
        taken
    }
}

/// One server tick of a formed energizer.
///
/// The machine's state (on/off and the buffer) lives in its master controller; a shell
/// made of several controllers therefore costs one tick's work, not one per controller,
/// and its ports are visited once for the machine — never while it is off.
fn energizer_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let Some(level) = in_place_level(host) else {
        return;
    };
    let pos = event.pos;
    let Ok(formed) = energizer_cached_scan(host, level, pos) else {
        return;
    };
    let Some(master) = formed.shape.master_controller() else {
        return;
    };
    let Some(key) = level_key(host, level) else {
        return;
    };
    if pos != master {
        // Another controller of the same machine owns the tick; this one is not a
        // second machine, so it runs nothing.
        return;
    }
    let capacity = formed.design.capacity();
    let mut energizer = energizer_state(&event.entity.nbt);
    if energizer.energy > capacity {
        energizer.energy = capacity;
    }
    store_energizer(&mut event.entity.nbt, &energizer);
    let active = energizer.active;
    let visits = {
        let mut ticks = MACHINE_TICKS
            .lock()
            .expect("the machine tick lock is held for one machine");
        let mut push = PushToNeighbours {
            host,
            level,
            energizer: &mut energizer,
        };
        visit_machine_ports(
            &mut ticks,
            key,
            master,
            active,
            &formed.shape.ports,
            &mut push,
        )
    };
    record_visits(key, master, visits);
    // The charging ports are output ports: after the power-port pushes,
    // upstream's `distributeEnergyEqually` offers the stored buffer to them
    // (only while active — `updateServer` gates on it, and `charge_offer`
    // is 0 while off, so an off machine neither charges nor ejects).
    charge_energizer_ports(host, level, &formed.shape.charging_ports, &mut energizer);
    store_energizer(&mut event.entity.nbt, &energizer);
}

/// The machine's own per-port work: an output port pushes the buffer into the first
/// neighbour that takes it.
struct PushToNeighbours<'a> {
    host: &'a mut dyn ServerHost,
    level: LevelRef,
    energizer: &'a mut Energizer,
}

impl PortVisitor for PushToNeighbours<'_> {
    fn visit(&mut self, port: [i32; 3]) {
        push_from_port(self.host, self.level, port, self.energizer);
    }
}

/// An output port pushes the machine's FE into the first neighbour that takes it. Upstream
/// 2.4.9's passive port only lets a neighbour pull; this is the same energy in the same
/// direction, and the push 2.4.27 later ships as its active port (see `notes.md`).
fn push_from_port(
    host: &mut dyn ServerHost,
    level: LevelRef,
    port: [i32; 3],
    energizer: &mut Energizer,
) {
    if !energizer.active || energizer.energy == 0 {
        return;
    }
    let Some(entity) = host.block_entity(level, port) else {
        return;
    };
    let data = entity.data(host).unwrap_or_default();
    if read_direction(&data) != IoDirection::Output {
        return;
    }
    for side in Direction::ALL {
        let available = u32::try_from(energizer.energy).unwrap_or(u32::MAX);
        if available == 0 {
            return;
        }
        let [dx, dy, dz] = side.normal();
        let neighbour = [port[0] + dx, port[1] + dy, port[2] + dz];
        // Never push into this machine's own parts: that would only move the buffer into
        // itself (and the controller's own write would race the insert).
        if energizer_part_at(host, level, neighbour).is_some() {
            continue;
        }
        let Some(target) = level.capability(host, &ENERGY, neighbour, Some(side.opposite())) else {
            continue;
        };
        let room = target.capacity(host).saturating_sub(target.amount(host));
        let amount = available.min(room);
        if amount == 0 {
            continue;
        }
        // One transaction: the neighbour's insert is the only write; a refused insert moves
        // nothing out of the machine.
        let moved = host
            .transaction(|host, tx| -> Result<u32, ()> {
                let Some(target) =
                    level.capability(host, &ENERGY, neighbour, Some(side.opposite()))
                else {
                    return Ok(0);
                };
                Ok(target.insert(host, tx, amount))
            })
            .unwrap_or(0);
        if moved > 0 {
            energizer.energy = energizer.energy.saturating_sub(u64::from(moved));
            return;
        }
    }
}

/// The energizer's energy face: a view of the machine's buffer, as upstream's passive
/// power port is. `iodir` gates it (input accepts, output gives) and the machine's own
/// `active` flag gates it too, so a switched-off machine refuses both ways.
struct PortEnergy {
    at: BlockSide,
}

impl PortEnergy {
    fn direction(&self, host: &mut dyn ServerHost) -> IoDirection {
        host.block_entity(self.at.level, self.at.pos)
            .and_then(|entity| entity.data(host))
            .map_or(IoDirection::Input, |data| read_direction(&data))
    }

    /// The machine this port is part of *now*, with its master controller's saved
    /// compound. `None` when the port is not in a current formation.
    fn machine(&self, host: &mut dyn ServerHost) -> Option<(Machine, Compound)> {
        let machine = machine_at(host, self.at.level, self.at.pos).ok()?;
        let entity = host.block_entity(self.at.level, machine.master)?;
        let data = entity.data(host)?;
        Some((machine, data))
    }
}

impl EnergyHandler for PortEnergy {
    fn amount(&self, host: &mut dyn ServerHost) -> u32 {
        let Some((_, data)) = self.machine(host) else {
            return 0;
        };
        let energizer = energizer_state(&data);
        if !energizer.active {
            return 0;
        }
        u32::try_from(energizer.energy).unwrap_or(u32::MAX)
    }

    fn capacity(&self, host: &mut dyn ServerHost) -> u32 {
        let Some((machine, data)) = self.machine(host) else {
            return 0;
        };
        if !energizer_state(&data).active {
            return 0;
        }
        u32::try_from(machine.formed.design.capacity()).unwrap_or(u32::MAX)
    }

    fn insert(&self, host: &mut dyn ServerHost, _tx: &Transaction, amount: u32) -> u32 {
        if amount == 0 || self.direction(host) != IoDirection::Input {
            return 0;
        }
        let Some((machine, data)) = self.machine(host) else {
            return 0;
        };
        let mut energizer = energizer_state(&data);
        if !energizer.active {
            return 0;
        }
        let taken = energizer.insert_within(machine.formed.design.capacity(), u64::from(amount));
        if taken == 0 {
            return 0;
        }
        let controller = host.block_entity(self.at.level, machine.master);
        let Some(controller) = controller else {
            return 0;
        };
        let mut patch = Compound::new();
        write_u64(&mut patch, "energy", energizer.energy);
        if controller.merge_data(host, patch).is_err() {
            return 0;
        }
        u32::try_from(taken).unwrap_or(u32::MAX)
    }

    fn extract(&self, host: &mut dyn ServerHost, _tx: &Transaction, amount: u32) -> u32 {
        if amount == 0 || self.direction(host) != IoDirection::Output {
            return 0;
        }
        let Some((machine, data)) = self.machine(host) else {
            return 0;
        };
        let mut energizer = energizer_state(&data);
        if !energizer.active {
            return 0;
        }
        let given = energizer.extract_within(u64::from(amount));
        if given == 0 {
            return 0;
        }
        let controller = host.block_entity(self.at.level, machine.master);
        let Some(controller) = controller else {
            return 0;
        };
        let mut patch = Compound::new();
        write_u64(&mut patch, "energy", energizer.energy);
        if controller.merge_data(host, patch).is_err() {
            return 0;
        }
        u32::try_from(given).unwrap_or(u32::MAX)
    }
}

/// The reactor's controller as a receive face: another machine's port can push FE into the
/// reactor's buffer, as upstream exposes the buffer on every part. Extraction stays on the
/// active tap, so the machine's FE face is unchanged.
struct ReactorInput {
    at: BlockSide,
}

impl ReactorInput {
    /// The machine this controller belongs to *now*: its master controller's
    /// saved compound, which is where the one reactor state lives. A second
    /// controller's own compound is not a second buffer.
    fn machine_state(&self, host: &mut dyn ServerHost) -> Option<(BlockEntityRef, Compound)> {
        let formed = read_scan(host, self.at.level, self.at.pos).ok()?;
        let master = formed.shape.master_controller()?;
        let entity = host.block_entity(self.at.level, master)?;
        let data = entity.data(host)?;
        Some((entity, data))
    }
}

impl EnergyHandler for ReactorInput {
    fn amount(&self, host: &mut dyn ServerHost) -> u32 {
        let Some((_, data)) = self.machine_state(host) else {
            return 0;
        };
        u32::try_from(reactor_state(&data).energy.max(0.0).round() as u64).unwrap_or(u32::MAX)
    }

    fn capacity(&self, host: &mut dyn ServerHost) -> u32 {
        let Ok(formed) = read_scan(host, self.at.level, self.at.pos) else {
            return 0;
        };
        u32::try_from(formed.design.energy_capacity()).unwrap_or(u32::MAX)
    }

    fn insert(&self, host: &mut dyn ServerHost, _tx: &Transaction, amount: u32) -> u32 {
        if amount == 0 {
            return 0;
        }
        let Ok(formed) = read_scan(host, self.at.level, self.at.pos) else {
            return 0;
        };
        let Some((entity, data)) = self.machine_state(host) else {
            return 0;
        };
        let mut reactor = reactor_state(&data);
        if !reactor.active {
            return 0;
        }
        let room = f64::from(formed.design.energy_capacity()) - reactor.energy;
        let taken = f64::from(amount).min(room).max(0.0);
        if taken < 1.0 {
            return 0;
        }
        reactor.energy += taken;
        let mut patch = Compound::new();
        store_reactor(&mut patch, &reactor);
        if entity.merge_data(host, patch).is_err() {
            return 0;
        }
        taken as u32
    }

    fn extract(&self, _host: &mut dyn ServerHost, _tx: &Transaction, _amount: u32) -> u32 {
        0
    }
}

/// A machine, as the current formation proves it: the shared record and the master
/// controller whose saved compound holds its state.
struct Machine {
    formed: Arc<EnergizerFormed>,
    master: [i32; 3],
}

/// The machine whose *current* formation contains `pos`.
///
/// This is the reviewer's finding (3): a port used to answer from the controller
/// coordinates it remembered plus the controller's `formed` bit, so after a machine was
/// rebuilt smaller around that same controller a detached port still reached the energy
/// buffer. Membership is the formation the world is in now: a port the current shape
/// does not list belongs to no machine and answers 0 capacity and 0 accepted.
fn machine_at(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Result<Machine, Arc<str>> {
    let formed = energizer_read_scan(host, level, pos)?;
    if !in_formation(&formed.shape, pos) {
        return Err(Arc::from("this block is not part of a formed energizer"));
    }
    let master = formed
        .shape
        .master_controller()
        .ok_or_else(|| Arc::from("the machine has no controller"))?;
    Ok(Machine { formed, master })
}

/// Whether the current formation speaks for `pos`: it is one of the machine's
/// controllers, power ports, charging ports or status displays. Nothing a port
/// remembers about a controller it used to belong to is evidence.
fn in_formation(shape: &EnergizerShape, pos: [i32; 3]) -> bool {
    shape.controllers.contains(&pos)
        || shape.contains_port(pos)
        || shape.contains_charging_port(pos)
        || shape.contains_status_display(pos)
}

// ---------------------------------------------------------------------------
// Formation and the reactor's saved state
// ---------------------------------------------------------------------------

/// A formed reactor: its simulated design and where its parts are.
#[derive(Clone)]
struct Formed {
    design: Design,
    shape: Shape,
}

/// Upstream's `isMachineWhole` over the world: the pure checker walks the blocks this reads, and
/// the design comes from what it found. Every controller of the box is named, so one scan
/// answers all of them.
fn scan(
    host: &dyn ServerHost,
    level: LevelRef,
    origin: [i32; 3],
) -> Result<Scanned<Formed>, String> {
    // The variant is the origin block's: upstream refuses a shell holding the
    // other variant's parts (`isPartCompatible`), and the part reader below
    // enforces it cell by cell, so a mixed shell reads as a hole.
    let variant = block_at(host, level, origin)
        .and_then(|name| variant_of(&name))
        .unwrap_or(ReactorVariant::Basic);
    let shape = check_shape_variant(
        |pos| part_at_variant(host, level, pos, variant),
        |pos| moderator_at(host, level, pos),
        origin,
        variant,
    )
    .map_err(|error| error.to_string())?;
    let size = [
        (shape.max[0] - shape.min[0] + 1) as u32,
        (shape.max[1] - shape.min[1] + 1) as u32,
        (shape.max[2] - shape.min[2] + 1) as u32,
    ];
    let design = Design::try_new_cooled(
        size,
        shape.parts,
        shape.fuel_rods,
        shape.control_rods,
        shape.moderation,
        shape.variant,
        !shape.fluid_ports.is_empty(),
    )
    .map_err(|error| error.to_string())?;
    let (min, max) = (shape.min, shape.max);
    // Every controller of the box and every port it answers through: one scan is
    // the whole machine, so the master's tick and each port's own access are
    // cache hits, not scans.
    let mut speaks_for = shape.controllers.clone();
    speaks_for.extend_from_slice(&shape.ports);
    speaks_for.extend_from_slice(&shape.taps);
    speaks_for.extend_from_slice(&shape.charging_ports);
    speaks_for.extend_from_slice(&shape.fluid_ports);
    speaks_for.extend_from_slice(&shape.fluid_access_ports);
    speaks_for.extend_from_slice(&shape.redstone_ports);
    Ok((Formed { design, shape }, min, max, speaks_for))
}

/// The part a block id is, if it is one of the reactor's (either variant).
fn part_of(name: &str) -> Option<Part> {
    Some(match name {
        CASING | R_CASING => Part::Casing,
        GLASS | R_GLASS => Part::Glass,
        CONTROLLER | R_CONTROLLER => Part::Controller,
        FUEL_ROD | R_FUEL_ROD => Part::FuelRod,
        CONTROL_ROD | R_CONTROL_ROD => Part::ControlRod,
        ACCESS_PORT | R_ACCESS_PORT => Part::AccessPort,
        POWER_TAP | R_POWER_TAP => Part::PowerTap,
        CHARGE_PORT | R_CHARGE_PORT => Part::ChargingPortFE,
        R_FLUID_PORT => Part::FluidPort,
        R_FLUID_ACCESS_PORT => Part::FluidAccessPort,
        REDSTONE_PORT | R_REDSTONE_PORT => Part::RedstonePort,
        R_CREATIVE_WATER_GENERATOR => Part::CreativeWaterGenerator,
        _ => return None,
    })
}

/// The variant a reactor block id belongs to, if it is a reactor part.
fn variant_of(name: &str) -> Option<ReactorVariant> {
    Some(match name {
        CASING | GLASS | CONTROLLER | FUEL_ROD | CONTROL_ROD | ACCESS_PORT | POWER_TAP
        | CHARGE_PORT | REDSTONE_PORT => ReactorVariant::Basic,
        R_CASING
        | R_GLASS
        | R_CONTROLLER
        | R_FUEL_ROD
        | R_CONTROL_ROD
        | R_ACCESS_PORT
        | R_POWER_TAP
        | R_CHARGE_PORT
        | R_FLUID_PORT
        | R_FLUID_ACCESS_PORT
        | R_REDSTONE_PORT
        | R_CREATIVE_WATER_GENERATOR => ReactorVariant::Reinforced,
        _ => return None,
    })
}

/// The part a block id is *of the given variant*: upstream's
/// `isPartCompatible` refuses the other variant's parts, so a basic casing
/// inside a reinforced shell is not a part of that machine.
fn part_of_variant(name: &str, variant: ReactorVariant) -> Option<Part> {
    (variant_of(name) == Some(variant))
        .then(|| part_of(name))
        .flatten()
}

fn part_at(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<Part> {
    part_of(&block_at(host, level, pos)?)
}

fn turbine_part_at(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<TurbinePart> {
    turbine_part_of(&block_at(host, level, pos)?)
}

fn part_at_variant(
    host: &dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    variant: ReactorVariant,
) -> Option<Part> {
    part_of_variant(&block_at(host, level, pos)?, variant)
}

/// The solid moderator a block id is, if it is one of the registered vanilla
/// storage blocks (`ReactorGameData.registerModerators` registers these by
/// their `c:storage_blocks/*` tags; this port maps the vanilla members by
/// direct id — other mods' blocks in those tags are not wired, by design).
fn moderator_of(name: &str) -> Option<Moderator> {
    Some(match name {
        "minecraft:iron_block" => MODERATOR_IRON_BLOCK,
        "minecraft:gold_block" => MODERATOR_GOLD_BLOCK,
        "minecraft:diamond_block" => MODERATOR_DIAMOND_BLOCK,
        "minecraft:emerald_block" => MODERATOR_EMERALD_BLOCK,
        "minecraft:copper_block" => MODERATOR_COPPER_BLOCK,
        "minecraft:netherite_block" => MODERATOR_NETHERITE_BLOCK,
        "minecraft:ice" => MODERATOR_ICE,
        "minecraft:glass" => MODERATOR_GLASS_BLOCK,
        _ => return None,
    })
}

fn moderator_at(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<Moderator> {
    moderator_of(&block_at(host, level, pos)?)
}

/// The energizer part a block id is, if it is one of the energizer's.
fn energizer_part_of(name: &str) -> Option<EnergizerPart> {
    Some(match name {
        ENERGIZER_CASING => EnergizerPart::Casing,
        ENERGIZER_CELL => EnergizerPart::Cell,
        ENERGIZER_CONTROLLER => EnergizerPart::Controller,
        ENERGIZER_PORT => EnergizerPart::PowerPort,
        ENERGIZER_CHARGE_PORT => EnergizerPart::ChargingPort,
        ENERGIZER_STATUS => EnergizerPart::StatusDisplay,
        _ => return None,
    })
}

fn energizer_part_at(
    host: &dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
) -> Option<EnergizerPart> {
    energizer_part_of(&block_at(host, level, pos)?)
}

fn reactor_state(nbt: &Compound) -> Reactor {
    let mut reactor = Reactor::new();
    reactor.active = read_bool(nbt, "active");
    reactor.fuel = read_int(nbt, "fuel").max(0);
    reactor.waste = read_int(nbt, "waste").max(0);
    reactor.fuel_heat = read_f64(nbt, "fuel_heat").unwrap_or(0.0);
    reactor.reactor_heat = read_f64(nbt, "reactor_heat").unwrap_or(Reactor::new().reactor_heat);
    let whole = f64::from(read_int(nbt, "energy").max(0));
    reactor.energy = whole + read_f64(nbt, "energy_fraction").unwrap_or(0.0);
    reactor.fertility = read_f64(nbt, "fertility").unwrap_or(1.0);
    reactor.accumulator = read_f64(nbt, "fuel_accumulator").unwrap_or(0.0);
    // Saves from before insertion existed carry no key: retracted, as upstream.
    reactor.insertion = read_int(nbt, "insertion").clamp(0, 100);
    reactor.liquid = read_int(nbt, "liquid").max(0);
    reactor.gas = read_int(nbt, "gas").max(0);
    // Upstream saves the ejection setting (`wasteeject`); a save without it is
    // Automatic, the default.
    reactor.waste_ejection = read_str(nbt, "wasteeject")
        .as_deref()
        .and_then(WasteEjection::parse)
        .unwrap_or_default();
    reactor
}

fn energizer_state(nbt: &Compound) -> Energizer {
    let mut energizer = Energizer::new();
    energizer.active = read_bool(nbt, "active");
    energizer.energy = read_u64(nbt, "energy");
    energizer
}

fn store_energizer(nbt: &mut Compound, energizer: &Energizer) {
    write_bool(nbt, "active", energizer.active);
    write_u64(nbt, "energy", energizer.energy);
}

fn read_direction(nbt: &Compound) -> IoDirection {
    match nbt.get(&"iodir".into()) {
        Some(Tag::Byte(1)) => IoDirection::Output,
        _ => IoDirection::Input,
    }
}

fn write_direction(nbt: &mut Compound, direction: IoDirection) {
    nbt.insert(
        "iodir".into(),
        Tag::Byte(i8::from(direction == IoDirection::Output)),
    );
}

fn store_reactor(nbt: &mut Compound, reactor: &Reactor) {
    write_bool(nbt, "active", reactor.active);
    write_int(nbt, "fuel", reactor.fuel);
    write_int(nbt, "waste", reactor.waste);
    write_f64(nbt, "fuel_heat", reactor.fuel_heat);
    write_f64(nbt, "reactor_heat", reactor.reactor_heat);
    // The capability's amount is the whole `energy` int; the fraction is ours.
    write_int(nbt, "energy", reactor.energy as i32);
    write_f64(
        nbt,
        "energy_fraction",
        reactor.energy - f64::from(reactor.energy as i32),
    );
    write_f64(nbt, "fertility", reactor.fertility);
    write_f64(nbt, "fuel_accumulator", reactor.accumulator);
    write_int(nbt, "insertion", reactor.insertion.clamp(0, 100));
    write_int(nbt, "liquid", reactor.liquid.max(0));
    write_int(nbt, "gas", reactor.gas.max(0));
    write_str(nbt, "wasteeject", reactor.waste_ejection.name());
}

// ---------------------------------------------------------------------------
// Fuel, FE and the world reads
// ---------------------------------------------------------------------------

/// `SolidAccessPort` + reactant mapping: one yellorium ingot is 1000 mB.
///
/// Takes at most `max_ingots` from the slot and leaves the rest there, so a stack larger
/// than the tank's remaining room is not destroyed by the part that does not fit
/// (upstream clears the whole stack). Returns the ingots taken, which the reactor turns
/// into fuel.
fn take_fuel(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], max_ingots: i32) -> i32 {
    host.transaction(|host, tx| -> Result<i32, ()> {
        let Some(entity) = host.block_entity(level, pos) else {
            return Ok(0);
        };
        let Ok(Some(stack)) = entity.item_slot(host, 0) else {
            return Ok(0);
        };
        if stack.item().id(host) != YELLORIUM_INGOT {
            return Ok(0);
        }
        let held = i32::try_from(stack.count()).unwrap_or(i32::MAX);
        let take = held.min(max_ingots);
        if take <= 0 {
            return Ok(0);
        }
        let split = stack.split(u32::try_from(take).unwrap_or(u32::MAX));
        // The fuel is only consumed when the slot really lost it; an unchanged slot hands
        // the reactor no fuel rather than making it from a failed write.
        if !matches!(entity.set_item_slot(host, tx, 0, split.remainder), Ok(true)) {
            return Ok(0);
        }
        let _ = entity.set_changed(host);
        Ok(take)
    })
    .unwrap_or(0)
}

/// Ejects whole cyanite ingots from the waste tank into one access port's
/// output slot (upstream `emitReactant`): an empty slot or a cyanite stack
/// accepts, a full slot or any other item emits nothing and the waste stays
/// in the tank. The tank is charged only for ingots the slot really took.
fn eject_waste_port(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    reactor: &mut Reactor,
) {
    let written = host
        .transaction(|host, tx| -> Result<i32, ()> {
            let Some(entity) = host.block_entity(level, pos) else {
                return Ok(0);
            };
            let existing = entity
                .item_slot(host, PORT_OUTPUT_SLOT as u32)
                .ok()
                .flatten();
            let held = match &existing {
                None => 0,
                Some(stack) if stack.item().id(host) == CYANITE_INGOT => {
                    i32::try_from(stack.count()).unwrap_or(0)
                }
                Some(_) => return Ok(0),
            };
            let Ok(identifier) = Identifier::parse(CYANITE_INGOT) else {
                return Ok(0);
            };
            let Some(key) = host.item_key(&identifier) else {
                return Ok(0);
            };
            let limit = i32::try_from(host.max_stack_size(key).unwrap_or(64)).unwrap_or(64);
            let room = limit - held;
            let ingots = reactor.waste_ingots(room, true);
            if ingots <= 0 {
                return Ok(0);
            }
            let total = u32::try_from(held + ingots).unwrap_or(u32::MAX);
            let Some(stack) = ItemStack::new(key, total) else {
                return Ok(0);
            };
            if !matches!(
                entity.set_item_slot(host, tx, PORT_OUTPUT_SLOT as u32, Some(stack)),
                Ok(true)
            ) {
                return Ok(0);
            }
            let _ = entity.set_changed(host);
            Ok(ingots)
        })
        .unwrap_or(0);
    if written > 0 {
        reactor.eject_waste(written);
    }
}

/// Reads one of a port's tanks: the `fluid` id and `amount` of the `invin`/
/// `invout` compound (the two tanks upstream's `ReactorFluidAccessPortEntity`
/// saves). An absent or other-shaped key reads as empty.
fn read_tank(nbt: &Compound, key: &str) -> (String, i32) {
    let Some(Tag::Compound(tank)) = nbt.get(&key.into()) else {
        return (String::new(), 0);
    };
    let fluid = read_str(tank, "fluid").unwrap_or_default();
    (fluid, read_int(tank, "amount").max(0))
}

fn write_tank(nbt: &mut Compound, key: &str, fluid: &str, amount: i32) {
    let mut tank = Compound::new();
    write_str(&mut tank, "fluid", fluid);
    write_int(&mut tank, "amount", amount.max(0));
    nbt.insert(key.into(), Tag::Compound(tank));
}

/// A tank for the status line: `empty` or `<id> <n> mB`.
fn tank_text(fluid: &str, amount: i32) -> String {
    if amount <= 0 || fluid.is_empty() {
        "empty".to_owned()
    } else {
        format!("{fluid} {amount} mB")
    }
}

/// Takes fuel fluid from a fluid access port in input mode into the reactor
/// (`ReactantHelper.refuelFluid`): reads the port's fuel tank, moves what the
/// reactor tank has room for, and writes the tank back (rolling the reactor
/// back if the port cannot be saved).
fn take_fuel_fluid(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    reactor: &mut Reactor,
    design: &Design,
) -> i32 {
    if port_direction(host, level, pos) != IoDirection::Input {
        return 0;
    }
    let Some(entity) = host.block_entity(level, pos) else {
        return 0;
    };
    let data = entity.data(host).unwrap_or_default();
    let (fluid, amount) = read_tank(&data, "invin");
    if fluid != YELLORIUM || amount <= 0 {
        return 0;
    }
    let before = reactor.fuel;
    let taken = reactor.pull_fuel_fluid(design, amount);
    if taken <= 0 {
        return 0;
    }
    let mut patch = Compound::new();
    write_tank(&mut patch, "invin", YELLORIUM, amount - taken);
    if !matches!(entity.merge_data(host, patch), Ok(true)) {
        reactor.fuel = before;
        return 0;
    }
    taken
}

/// Ejects the reactor's waste into a fluid access port in output mode, bounded
/// by the port tank's room (`ReactantHelper.ejectReactant` on the waste tank).
fn eject_waste_fluid_port(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    reactor: &mut Reactor,
) -> i32 {
    if port_direction(host, level, pos) != IoDirection::Output || reactor.waste <= 0 {
        return 0;
    }
    let Some(entity) = host.block_entity(level, pos) else {
        return 0;
    };
    let data = entity.data(host).unwrap_or_default();
    let (fluid, amount) = read_tank(&data, "invout");
    if amount > 0 && fluid != CYANITE_FLUID {
        // One tank, one fluid: a tank holding something else takes no waste.
        return 0;
    }
    let room = (runtime::FLUID_ACCESS_TANK_CAPACITY - amount).max(0);
    if room <= 0 {
        return 0;
    }
    let moved = reactor.waste.min(room);
    let mut patch = Compound::new();
    write_tank(&mut patch, "invout", CYANITE_FLUID, amount + moved);
    if !matches!(entity.merge_data(host, patch), Ok(true)) {
        return 0;
    }
    reactor.emit_waste_fluid(moved)
}

/// Upstream exposes the reactor's buffer on every part: the tap's own buffer takes what fits of
/// the reactor's FE, so the buffer is conserved.
fn fill_taps(host: &mut dyn ServerHost, level: LevelRef, formed: &Formed, reactor: &mut Reactor) {
    for tap in &formed.shape.taps {
        let Some(entity) = host.block_entity(level, *tap) else {
            continue;
        };
        let data = entity.data(host).unwrap_or_default();
        let stored = read_int(&data, "energy").max(0);
        // The tap's buffer is one tick of its variant's extraction rate
        // (basic 50,000; reinforced 50,000,000).
        let room = formed.design.max_extraction_rate().saturating_sub(stored);
        let moved = f64::from(room).min(reactor.energy).max(0.0);
        if moved < 1.0 {
            continue;
        }
        let moved = moved as i32;
        let mut patch = Compound::new();
        write_int(&mut patch, "energy", stored + moved);
        if matches!(entity.merge_data(host, patch), Ok(true)) {
            reactor.energy -= f64::from(moved);
        }
    }
}

/// One tick of the charging ports (`ChargingPortHandlerForgeEnergy.outputEnergy`):
/// each port offers its input item the variant's charger rate, capped by what
/// the buffer holds, through the item's `horizon:item_energy` handler. Only
/// what the item actually took leaves the buffer (upstream adds the offered
/// transfer, not the accepted one — the gate log's defect fix), and an item
/// that takes nothing more — full, or refusing — is ejected to the output
/// slot, as upstream ejects on a zero receive. An item with no energy
/// handler is left alone and the buffer is untouched. Ports are served in
/// scan order after the taps are filled; upstream splits the buffer equally
/// among every connected port instead (recorded deviation — with one port
/// the offer is the same).
fn charge_ports(
    host: &mut dyn ServerHost,
    level: LevelRef,
    formed: &Formed,
    reactor: &mut Reactor,
) {
    for port in &formed.shape.charging_ports {
        let offer = formed.design.variant.charge_offer(reactor.energy);
        if offer == 0 {
            continue;
        }
        let moved = charge_one(host, level, *port, offer);
        reactor.energy -= f64::from(moved);
    }
}

/// One tick of the energizer's charging ports: each offers its input item
/// the gate rate ([`Energizer::charge_offer`]: `WideAmount.MAX_VALUE`
/// saturated, so the buffer and the item's own receive limit bound it),
/// spending only what the item took. An inactive machine offers 0 and does
/// nothing — upstream distributes only while active.
fn charge_energizer_ports(
    host: &mut dyn ServerHost,
    level: LevelRef,
    ports: &[[i32; 3]],
    energizer: &mut Energizer,
) {
    for port in ports {
        let offer = energizer.charge_offer();
        if offer == 0 {
            continue;
        }
        let moved = charge_one(host, level, *port, offer);
        energizer.energy = energizer.energy.saturating_sub(u64::from(moved));
    }
}

/// Charge one port's input item by up to `offer` FE through its item energy
/// handler, ejecting a full (or refusing) item to the output slot. Returns
/// what the item actually took — the only amount the caller spends upstream's
/// offered-transfer defect (gate log) aside. An item with no energy handler
/// is left alone.
fn charge_one(host: &mut dyn ServerHost, level: LevelRef, port: [i32; 3], offer: u32) -> u32 {
    let place = ItemPlace::BlockEntity {
        level,
        pos: port,
        side: None,
        slot: CHARGE_INPUT_SLOT,
    };
    let Some(handler) = place.capability(host, &ITEM_ENERGY) else {
        return 0;
    };
    if handler.amount(host) >= handler.capacity(host) {
        eject_charged(host, level, port);
        return 0;
    }
    let moved = host
        .transaction(|host, tx| -> Result<u32, ()> { Ok(handler.insert(host, tx, offer)) })
        .unwrap_or(0);
    if moved == 0 {
        eject_charged(host, level, port);
        return 0;
    }
    let full = place
        .capability(host, &ITEM_ENERGY)
        .is_some_and(|handler| handler.amount(host) >= handler.capacity(host));
    if full {
        eject_charged(host, level, port);
    }
    moved
}

/// Upstream's `eject`: the input slot's stack moves to the first empty output
/// slot (there is one), or stays where it is. Answers whether anything moved.
fn eject_charged(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    let Some(entity) = host.block_entity(level, pos) else {
        return false;
    };
    if !matches!(
        entity.item_slot(host, CHARGE_INPUT_SLOT as u32),
        Ok(Some(_))
    ) {
        return false;
    }
    if matches!(
        entity.item_slot(host, CHARGE_OUTPUT_SLOT as u32),
        Ok(Some(_))
    ) {
        return false;
    }
    host.transaction(|host, tx| -> Result<bool, ()> {
        let Some(entity) = host.block_entity(level, pos) else {
            return Ok(false);
        };
        let Ok(Some(stack)) = entity.item_slot(host, CHARGE_INPUT_SLOT as u32) else {
            return Ok(false);
        };
        if matches!(
            entity.item_slot(host, CHARGE_OUTPUT_SLOT as u32),
            Ok(Some(_))
        ) {
            return Ok(false);
        }
        let moved = matches!(
            entity.set_item_slot(host, tx, CHARGE_INPUT_SLOT as u32, None),
            Ok(true)
        ) && matches!(
            entity.set_item_slot(host, tx, CHARGE_OUTPUT_SLOT as u32, Some(stack)),
            Ok(true)
        );
        if moved {
            let _ = entity.set_changed(host);
        }
        Ok(moved)
    })
    .unwrap_or(false)
}

/// `IPowerPortHandler.extractFromSides` at the extraction rate, into every side whose neighbour
/// takes FE. The move is one transaction: put into the neighbour first, then take the same
/// amount out of the tap, so a refused insert creates no energy.
fn push_out(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    for side in Direction::ALL {
        let [dx, dy, dz] = side.normal();
        let neighbour = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
        // Never push into this machine's own parts: the controller is a receive face too,
        // and a tap beside it would otherwise hand its buffer straight back.
        if part_at(host, level, neighbour).is_some()
            || turbine_part_at(host, level, neighbour).is_some()
        {
            continue;
        }
        let Some(own) = level.capability(host, &ENERGY, pos, Some(side)) else {
            continue;
        };
        let available = own.amount(host);
        if available == 0 {
            return;
        }
        let Some(target) = level.capability(host, &ENERGY, neighbour, Some(side.opposite())) else {
            continue;
        };
        let room = target.capacity(host).saturating_sub(target.amount(host));
        let tap_limit = match block_at(host, level, pos).as_deref() {
            Some(R_POWER_TAP) => R_TAP_CAPACITY,
            Some(RT_POWER_PORT) => RT_TAP_CAPACITY,
            _ => TAP_CAPACITY,
        };
        let amount = available.min(room).min(tap_limit.unsigned_abs());
        if amount == 0 {
            continue;
        }
        let _ = host.transaction(|host, tx| -> Result<u32, ()> {
            let Some(own) = level.capability(&mut *host, &ENERGY, pos, Some(side)) else {
                return Ok(0);
            };
            let Some(target) =
                level.capability(&mut *host, &ENERGY, neighbour, Some(side.opposite()))
            else {
                return Ok(0);
            };
            let inserted = target.insert(&mut *host, tx, amount);
            if inserted == 0 {
                return Ok(0);
            }
            let extracted = own.extract(&mut *host, tx, inserted);
            if extracted != inserted {
                return Err(());
            }
            Ok(inserted)
        });
    }
}

/// The block at `pos` in `level`, as its id.
fn block_at(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<String> {
    Some(level.block(host, pos)?.id(host))
}

/// The level the server ticks now; its block entities and capabilities are the ones a tick may
/// read.
fn in_place_level(host: &dyn ServerHost) -> Option<LevelRef> {
    host.levels()
        .list_levels()
        .into_iter()
        .find(|level| level.in_place(host))
}

// ---------------------------------------------------------------------------
// `/bigreactors status`
// ---------------------------------------------------------------------------

/// Sets a formed reactor's insertion (every assembly, as upstream's set-all
/// setter), in its master's saved compound; the line `/bigreactors insertion`
/// prints back. An unformed reactor is refused unchanged.
fn set_insertion_text(host: &mut dyn ServerHost, pos: [i32; 3], percent: i32) -> String {
    let Some(level) = in_place_level(host) else {
        return format!("No reactor block at {}, {}, {}.", pos[0], pos[1], pos[2]);
    };
    match block_at(host, level, pos).as_deref() {
        Some(CONTROLLER) | Some(R_CONTROLLER) => {}
        Some(_) => {
            return format!(
                "No reactor controller at {}, {}, {}.",
                pos[0], pos[1], pos[2]
            );
        }
        None => {
            return format!("No reactor block at {}, {}, {}.", pos[0], pos[1], pos[2]);
        }
    }
    match read_scan(host, level, pos) {
        Ok(formed) => {
            let Some(master) = formed.shape.master_controller() else {
                return format!(
                    "Reactor at {},{},{}: not formed, insertion unchanged",
                    pos[0], pos[1], pos[2]
                );
            };
            let Some(entity) = host.block_entity(level, master) else {
                return format!(
                    "Reactor at {},{},{}: not formed, insertion unchanged",
                    pos[0], pos[1], pos[2]
                );
            };
            let mut reactor = reactor_state(&entity.data(host).unwrap_or_default());
            let clamped = reactor.set_insertion(percent);
            let mut patch = Compound::new();
            store_reactor(&mut patch, &reactor);
            if entity.merge_data(host, patch).is_err() {
                return format!(
                    "Reactor at {},{},{}: insertion {}% could not be saved",
                    pos[0], pos[1], pos[2], clamped
                );
            }
            format!(
                "Reactor at {},{},{}: insertion {}%",
                pos[0], pos[1], pos[2], clamped
            )
        }
        Err(reason) => format!(
            "Reactor at {},{},{}: not formed ({reason}), insertion unchanged",
            pos[0], pos[1], pos[2]
        ),
    }
}

/// Sets a reactor's waste-ejection mode (upstream's controller GUI button,
/// `COMMAND_WASTE_AUTOMATIC`/`COMMAND_WASTE_MANUAL`), in the master's saved
/// compound; the line `/bigreactors waste` prints back.
fn set_waste_text(host: &mut dyn ServerHost, pos: [i32; 3], mode: &str) -> String {
    let Some(level) = in_place_level(host) else {
        return format!("No reactor block at {}, {}, {}.", pos[0], pos[1], pos[2]);
    };
    match block_at(host, level, pos).as_deref() {
        Some(CONTROLLER) | Some(R_CONTROLLER) => {}
        Some(_) => {
            return format!(
                "No reactor controller at {}, {}, {}.",
                pos[0], pos[1], pos[2]
            );
        }
        None => {
            return format!("No reactor block at {}, {}, {}.", pos[0], pos[1], pos[2]);
        }
    }
    let Some(setting) = WasteEjection::parse(mode) else {
        return format!("Unknown waste ejection mode '{mode}': automatic, manual.");
    };
    match read_scan(host, level, pos) {
        Ok(formed) => {
            let Some(master) = formed.shape.master_controller() else {
                return format!(
                    "Reactor at {},{},{}: not formed, waste ejection unchanged",
                    pos[0], pos[1], pos[2]
                );
            };
            let Some(entity) = host.block_entity(level, master) else {
                return format!(
                    "Reactor at {},{},{}: not formed, waste ejection unchanged",
                    pos[0], pos[1], pos[2]
                );
            };
            let mut patch = Compound::new();
            write_str(&mut patch, "wasteeject", setting.name());
            if entity.merge_data(host, patch).is_err() {
                return format!(
                    "Reactor at {},{},{}: waste ejection could not be saved",
                    pos[0], pos[1], pos[2]
                );
            }
            format!(
                "Reactor at {},{},{}: waste ejection {}",
                pos[0],
                pos[1],
                pos[2],
                setting.name().to_ascii_lowercase()
            )
        }
        Err(reason) => format!(
            "Reactor at {},{},{}: not formed ({reason}), waste ejection unchanged",
            pos[0], pos[1], pos[2]
        ),
    }
}

/// Sets a redstone port's sensor, behaviour and value (upstream's redstone-port GUI:
/// `setNewSensorFromGUI`), in the port's own saved compound; the line
/// `/bigreactors redstone` prints back. The port keeps the setting; the port's tick
/// runs it.
fn set_redstone_text(
    host: &mut dyn ServerHost,
    pos: [i32; 3],
    sensor: &str,
    behavior: &str,
    value: i32,
    second: Option<i32>,
) -> String {
    let Some(level) = in_place_level(host) else {
        return format!("No redstone port at {}, {}, {}.", pos[0], pos[1], pos[2]);
    };
    let machine = match block_at(host, level, pos).as_deref() {
        Some(T_REDSTONE_PORT) | Some(RT_REDSTONE_PORT) => RedstoneMachine::Turbine,
        Some(REDSTONE_PORT) | Some(R_REDSTONE_PORT) => RedstoneMachine::Reactor,
        Some(_) | None => {
            return format!("No redstone port at {}, {}, {}.", pos[0], pos[1], pos[2]);
        }
    };
    let Some(sensor) = RedstoneSensor::parse(sensor) else {
        let names: Vec<&str> = RedstoneSensor::ALL.iter().map(|s| s.name()).collect();
        return format!("Unknown sensor '{sensor}': {}.", names.join(", "));
    };
    if !sensor.fits(machine) {
        // Upstream's GUI lists only that machine's sensors.
        return format!("{} is not a sensor of this port.", sensor.name());
    }
    let Some(behavior) = RedstoneBehavior::parse(behavior) else {
        return format!("Unknown behavior '{behavior}'.");
    };
    // Both values are saved for every behaviour (upstream's SensorSetting has
    // Value1 and Value2; SetFromSignal uses one per signal state); a between
    // band is ordered low..high.
    let mut v1 = value;
    let mut v2 = second.unwrap_or(value);
    if behavior == RedstoneBehavior::ActiveWhileBetween && v1 > v2 {
        std::mem::swap(&mut v1, &mut v2);
    }
    let setting = RedstoneSetting::new(sensor, behavior, v1, v2);
    if !setting.is_valid() {
        return format!("{} does not run with {}.", behavior.name(), sensor.name());
    }
    let Some(entity) = host.block_entity(level, pos) else {
        return format!(
            "No redstone port entity at {}, {}, {}.",
            pos[0], pos[1], pos[2]
        );
    };
    let mut patch = Compound::new();
    store_redstone_setting(&mut patch, setting);
    if entity.merge_data(host, patch).is_err() {
        return format!(
            "Port at {},{},{}: could not be saved",
            pos[0], pos[1], pos[2]
        );
    }
    let text = redstone_text(setting);
    format!("Redstone port at {},{},{}: {text}", pos[0], pos[1], pos[2])
}

/// The block's state, as `/bigreactors status` prints it: one line the harness parses.
/// One charging-port slot as the status readout names it: the item and count,
/// and its held FE through the item energy capability when it answers one.
/// The machine tank as one line: the fluid and its amount, or empty.
fn fluid_text(machine: &Reprocessor) -> String {
    match (&machine.fluid_id, machine.fluid_amount) {
        (Some(id), amount) => format!("{id} {amount} mB"),
        _ => "empty".to_owned(),
    }
}

fn fluidizer_text(machine: &Fluidizer) -> String {
    match (&machine.fluid_id, machine.fluid_amount) {
        (Some(id), amount) => format!("{id} {amount} mB"),
        _ => "empty".to_owned(),
    }
}

fn injectors_text(injectors: FluidizerInjectors) -> &'static str {
    match injectors {
        FluidizerInjectors::None => "none",
        FluidizerInjectors::Solid => "solid",
        FluidizerInjectors::SolidMixing => "solid mixing",
        FluidizerInjectors::FluidMixing => "fluid mixing",
    }
}

/// The stack in one slot of a container block, or empty.
fn slot_text(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], slot: u32) -> String {
    host.block_entity(level, pos)
        .and_then(|entity| entity.item_slot(host, slot).ok().flatten())
        .map_or_else(
            || "empty".to_owned(),
            |stack| format!("{} x{}", stack.item().id(host), stack.count()),
        )
}

fn charge_slot_text(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    slot: usize,
) -> String {
    let Some(entity) = host.block_entity(level, pos) else {
        return "empty".to_owned();
    };
    let Ok(Some(stack)) = entity.item_slot(host, slot as u32) else {
        return "empty".to_owned();
    };
    let id = stack.item().id(host);
    let count = stack.count();
    let place = ItemPlace::BlockEntity {
        level,
        pos,
        side: None,
        slot,
    };
    match place.capability(host, &ITEM_ENERGY) {
        Some(handler) => format!(
            "{id} x{count}, {}/{} FE",
            handler.amount(host),
            handler.capacity(host)
        ),
        None => format!("{id} x{count}, no energy buffer"),
    }
}

fn status_text(host: &mut dyn ServerHost, pos: [i32; 3]) -> String {
    let Some(level) = in_place_level(host) else {
        return format!("No reactor block at {}, {}, {}.", pos[0], pos[1], pos[2]);
    };
    let Some(block) = block_at(host, level, pos) else {
        return format!("No reactor block at {}, {}, {}.", pos[0], pos[1], pos[2]);
    };
    let time = level.game_time(host).unwrap_or(0);
    let entity = host.block_entity(level, pos);
    let data = entity
        .and_then(|entity| entity.data(host))
        .unwrap_or_default();
    // The busiest level tick's fresh-scan count since the last read (see
    // [`take_scan_peak`]): a harness field, read exactly once per status command.
    let scans = take_scan_peak();
    match block.as_str() {
        CONTROLLER | R_CONTROLLER => {
            let reactor = reactor_state(&data);
            match read_scan(host, level, pos) {
                Ok(formed) => {
                    // The machine's state lives in its master controller: a
                    // second controller reports the same on/off, fuel and buffer.
                    let master_data = formed
                        .shape
                        .master_controller()
                        .and_then(|master| host.block_entity(level, master))
                        .and_then(|entity| entity.data(host))
                        .unwrap_or_else(|| data.clone());
                    let reactor = reactor_state(&master_data);
                    format!(
                        "Reactor at {},{},{}: formed {}x{}x{}, {} fuel rods, {} control rods, {}/{} FE, fuel {}, waste {}, heat {:.1}, fuel heat {:.1}, insertion {}%, moderators {}, active {}, t={}, scans={}, variant {}, charging ports {}, water {}, steam {}, mode {}, waste ejection {}",
                        pos[0],
                        pos[1],
                        pos[2],
                        formed.shape.max[0] - formed.shape.min[0] + 1,
                        formed.shape.max[1] - formed.shape.min[1] + 1,
                        formed.shape.max[2] - formed.shape.min[2] + 1,
                        formed.design.fuel_rods,
                        formed.design.control_rods,
                        reactor.energy as i32,
                        formed.design.energy_capacity(),
                        reactor.fuel,
                        reactor.waste,
                        reactor.reactor_heat,
                        reactor.fuel_heat,
                        reactor.insertion.clamp(0, 100),
                        formed.shape.moderator_cells,
                        reactor.active,
                        time,
                        scans,
                        match formed.design.variant {
                            ReactorVariant::Basic => "basic",
                            ReactorVariant::Reinforced => "reinforced",
                        },
                        formed.shape.charging_ports.len(),
                        reactor.liquid,
                        reactor.gas,
                        if formed.design.active_cooling {
                            "active"
                        } else {
                            "passive"
                        },
                        reactor.waste_ejection.name().to_ascii_lowercase()
                    )
                }
                Err(reason) => format!(
                    "Reactor at {},{},{}: not formed ({reason}), insertion {}%, fuel {}, active {}, t={}, scans={}",
                    pos[0],
                    pos[1],
                    pos[2],
                    reactor.insertion.clamp(0, 100),
                    reactor.fuel,
                    reactor.active,
                    time,
                    scans
                ),
            }
        }
        POWER_TAP | R_POWER_TAP => format!(
            "Power Tap at {},{},{}: {}/{} FE, t={}",
            pos[0],
            pos[1],
            pos[2],
            read_int(&data, "energy"),
            if block.as_str() == R_POWER_TAP {
                R_TAP_CAPACITY
            } else {
                TAP_CAPACITY
            },
            time
        ),
        ACCESS_PORT | R_ACCESS_PORT => format!(
            "Access Port at {},{},{}: {}, out {}, t={}",
            pos[0],
            pos[1],
            pos[2],
            entity
                .and_then(|entity| entity
                    .item_slot(host, PORT_INPUT_SLOT as u32)
                    .ok()
                    .flatten())
                .map_or_else(
                    || "empty".to_owned(),
                    |stack| format!("{} x{}", stack.item().id(host), stack.count())
                ),
            charge_slot_text(host, level, pos, PORT_OUTPUT_SLOT),
            time
        ),
        CHARGE_PORT | R_CHARGE_PORT => format!(
            "Charging Port at {},{},{}: {}, out {}, rate {} FE/t, t={}",
            pos[0],
            pos[1],
            pos[2],
            charge_slot_text(host, level, pos, CHARGE_INPUT_SLOT),
            charge_slot_text(host, level, pos, CHARGE_OUTPUT_SLOT),
            variant_of(&block).map_or(0, ReactorVariant::charger_rate),
            time
        ),
        ENERGIZER_CONTROLLER => {
            match machine_at(host, level, pos) {
                Ok(machine) => {
                    // The machine's state lives in its master controller: a second
                    // controller reports the same on/off and buffer.
                    let data = host
                        .block_entity(level, machine.master)
                        .and_then(|entity| entity.data(host))
                        .unwrap_or(data);
                    let energizer = energizer_state(&data);
                    let visits =
                        level_key(host, level).map_or(0, |key| visits_of(key, machine.master));
                    format!(
                        "Energizer at {},{},{}: formed {}x{}x{}, {} cells, {}/{} FE, active {}, t={}, scans={}, visits={}, charging ports {}, status displays {}",
                        pos[0],
                        pos[1],
                        pos[2],
                        machine.formed.shape.max[0] - machine.formed.shape.min[0] + 1,
                        machine.formed.shape.max[1] - machine.formed.shape.min[1] + 1,
                        machine.formed.shape.max[2] - machine.formed.shape.min[2] + 1,
                        machine.formed.design.cells,
                        energizer.energy,
                        machine.formed.design.capacity(),
                        energizer.active,
                        time,
                        scans,
                        visits,
                        machine.formed.shape.charging_ports.len(),
                        machine.formed.shape.status_displays.len()
                    )
                }
                Err(reason) => format!(
                    "Energizer at {},{},{}: not formed ({reason}), active {}, t={}, scans={}, visits=0",
                    pos[0],
                    pos[1],
                    pos[2],
                    energizer_state(&data).active,
                    time,
                    scans
                ),
            }
        }
        ENERGIZER_CHARGE_PORT => format!(
            "Energizer Charging Port at {},{},{}: {}, out {}, rate unlimited FE/t, t={}",
            pos[0],
            pos[1],
            pos[2],
            charge_slot_text(host, level, pos, CHARGE_INPUT_SLOT),
            charge_slot_text(host, level, pos, CHARGE_OUTPUT_SLOT),
            time
        ),
        ENERGIZER_PORT => {
            let direction = read_direction(&data);
            match machine_at(host, level, pos) {
                Ok(machine) => {
                    let controller = host
                        .block_entity(level, machine.master)
                        .and_then(|entity| entity.data(host))
                        .unwrap_or_default();
                    format!(
                        "Energizer Power Port at {},{},{}: {}, {}/{} FE, t={}",
                        pos[0],
                        pos[1],
                        pos[2],
                        direction,
                        energizer_state(&controller).energy,
                        machine.formed.design.capacity(),
                        time
                    )
                }
                Err(_) => format!(
                    "Energizer Power Port at {},{},{}: not formed, {}, t={}",
                    pos[0], pos[1], pos[2], direction, time
                ),
            }
        }
        ENERGIZER_STATUS => match machine_at(host, level, pos) {
            Ok(machine) => {
                let controller = host
                    .block_entity(level, machine.master)
                    .and_then(|entity| entity.data(host))
                    .unwrap_or_default();
                let energizer = energizer_state(&controller);
                format!(
                    "Energizer Status Display at {},{},{}: {}/{} FE, active {}, t={}",
                    pos[0],
                    pos[1],
                    pos[2],
                    energizer.energy,
                    machine.formed.design.capacity(),
                    energizer.active,
                    time
                )
            }
            Err(reason) => format!(
                "Energizer Status Display at {},{},{}: not formed ({reason}), t={}",
                pos[0], pos[1], pos[2], time
            ),
        },
        ENERGIZER_CELL | ENERGIZER_CASING => match energizer_read_scan(host, level, pos) {
            Ok(formed) => format!(
                "Energizer part at {},{},{}: formed {}x{}x{}, {} cells, t={}",
                pos[0],
                pos[1],
                pos[2],
                formed.shape.max[0] - formed.shape.min[0] + 1,
                formed.shape.max[1] - formed.shape.min[1] + 1,
                formed.shape.max[2] - formed.shape.min[2] + 1,
                formed.design.cells,
                time
            ),
            Err(reason) => format!(
                "Energizer part at {},{},{}: not formed ({reason}), t={}",
                pos[0], pos[1], pos[2], time
            ),
        },
        REPROCESSOR_CONTROLLER => match reprocessor_at(host, level, pos) {
            Ok(formed) => {
                let data = host
                    .block_entity(level, formed.master)
                    .and_then(|entity| entity.data(host))
                    .unwrap_or(data);
                let machine = reprocessor_state(&data);
                format!(
                    "Reprocessor at {},{},{}: formed 3x7x3, active {}, {}/{} FE, fluid {}, progress {}/{}, waste {}, output {}, t={}, scans={}",
                    pos[0],
                    pos[1],
                    pos[2],
                    machine.active,
                    machine.energy,
                    REPROCESSOR_ENERGY_CAPACITY,
                    fluid_text(&machine),
                    machine.progress,
                    REPROCESSOR_TICKS,
                    slot_text(host, level, formed.formed.shape.waste_injector, 0),
                    slot_text(host, level, formed.formed.shape.output_port, 0),
                    time,
                    scans
                )
            }
            Err(reason) => format!(
                "Reprocessor at {},{},{}: not formed ({reason}), active {}, t={}, scans={}",
                pos[0],
                pos[1],
                pos[2],
                reprocessor_state(&data).active,
                time,
                scans
            ),
        },
        REPROCESSOR_WASTE => format!(
            "Reprocessor Waste Injector at {},{},{}: {}, t={}",
            pos[0],
            pos[1],
            pos[2],
            slot_text(host, level, pos, 0),
            time
        ),
        REPROCESSOR_OUTPUT => format!(
            "Reprocessor Output Port at {},{},{}: {}, t={}",
            pos[0],
            pos[1],
            pos[2],
            slot_text(host, level, pos, 0),
            time
        ),
        REPROCESSOR_FLUID => {
            let machine = reprocessor_at(host, level, pos)
                .ok()
                .and_then(|machine| host.block_entity(level, machine.master))
                .and_then(|entity| entity.data(host))
                .map_or_else(Reprocessor::new, |data| reprocessor_state(&data));
            format!(
                "Reprocessor Fluid Injector at {},{},{}: {}, t={}",
                pos[0],
                pos[1],
                pos[2],
                fluid_text(&machine),
                time
            )
        }
        REPROCESSOR_POWER => {
            let energy = reprocessor_at(host, level, pos)
                .ok()
                .and_then(|machine| host.block_entity(level, machine.master))
                .and_then(|entity| entity.data(host))
                .map_or(0, |data| reprocessor_state(&data).energy);
            format!(
                "Reprocessor Power Port at {},{},{}: {}/{} FE, t={}",
                pos[0], pos[1], pos[2], energy, REPROCESSOR_ENERGY_CAPACITY, time
            )
        }
        REPROCESSOR_CASING | REPROCESSOR_GLASS | REPROCESSOR_COLLECTOR => {
            format!(
                "Reprocessor part at {},{},{}: t={}",
                pos[0], pos[1], pos[2], time
            )
        }
        FLUIDIZER_CONTROLLER => match fluidizer_at(host, level, pos) {
            Ok(formed) => {
                let data = host
                    .block_entity(level, formed.master)
                    .and_then(|entity| entity.data(host))
                    .unwrap_or(data);
                let machine = fluidizer_state(&data);
                let shape = &formed.formed.shape;
                let size = shape.size();
                let ticks = fluidizer_matched(host, level, shape, &machine)
                    .map_or(0, |recipe| recipe.ticks());
                format!(
                    "Fluidizer at {},{},{}: formed {}x{}x{}, active {}, {}/{} FE, fluid {}, progress {}/{}, injectors {}, t={}, scans={}",
                    pos[0],
                    pos[1],
                    pos[2],
                    size[0],
                    size[1],
                    size[2],
                    machine.active,
                    machine.energy,
                    FLUIDIZER_ENERGY_CAPACITY,
                    fluidizer_text(&machine),
                    machine.progress,
                    ticks,
                    injectors_text(shape.injectors()),
                    time,
                    scans
                )
            }
            Err(reason) => format!(
                "Fluidizer at {},{},{}: not formed ({reason}), active {}, t={}, scans={}",
                pos[0],
                pos[1],
                pos[2],
                fluidizer_state(&data).active,
                time,
                scans
            ),
        },
        FLUIDIZER_SOLID => format!(
            "Fluidizer Solid Injector at {},{},{}: {}, t={}",
            pos[0],
            pos[1],
            pos[2],
            slot_text(host, level, pos, 0),
            time
        ),
        FLUIDIZER_FLUID => {
            let held = match level.capability(host, &FLUIDS, pos, None) {
                Some(handler) => {
                    let amount = handler.amount(host, 0);
                    let id = handler
                        .resource(host, 0)
                        .and_then(|resource| resource.fluid().key())
                        .map(|key| key.id(host).to_owned());
                    id.map_or_else(|| "empty".to_owned(), |id| format!("{id} {amount} mB"))
                }
                None => "empty".to_owned(),
            };
            format!(
                "Fluidizer Fluid Injector at {},{},{}: {}, t={}",
                pos[0], pos[1], pos[2], held, time
            )
        }
        FLUIDIZER_OUTPUT => {
            let machine = fluidizer_at(host, level, pos)
                .ok()
                .and_then(|machine| host.block_entity(level, machine.master))
                .and_then(|entity| entity.data(host))
                .map_or_else(Fluidizer::new, |data| fluidizer_state(&data));
            format!(
                "Fluidizer Output Port at {},{},{}: {}, t={}",
                pos[0],
                pos[1],
                pos[2],
                fluidizer_text(&machine),
                time
            )
        }
        FLUIDIZER_POWER => {
            let energy = fluidizer_at(host, level, pos)
                .ok()
                .and_then(|machine| host.block_entity(level, machine.master))
                .and_then(|entity| entity.data(host))
                .map_or(0, |data| fluidizer_state(&data).energy);
            format!(
                "Fluidizer Power Port at {},{},{}: {}/{} FE, t={}",
                pos[0], pos[1], pos[2], energy, FLUIDIZER_ENERGY_CAPACITY, time
            )
        }
        FLUIDIZER_CASING | FLUIDIZER_GLASS => {
            format!(
                "Fluidizer part at {},{},{}: t={}",
                pos[0], pos[1], pos[2], time
            )
        }
        TURBINE_CONTROLLER | RT_CONTROLLER => match turbine_at(host, level, pos) {
            Ok(machine) => {
                let master_data = host
                    .block_entity(level, machine.master)
                    .and_then(|entity| entity.data(host))
                    .unwrap_or_else(|| data.clone());
                let turbine = turbine_state(&master_data);
                let shape = &machine.formed.shape;
                let size = shape.size();
                format!(
                    "Turbine at {},{},{}: formed {}x{}x{}, {} shafts, {} blades, {} coils, speed {:.1}, rotor energy {:.1}, {}/{} FE, steam {}, water {}, max intake {}, inductor {}, active {}, t={}, scans={}, variant {}, max extraction {} FE/t, charging ports {}",
                    pos[0],
                    pos[1],
                    pos[2],
                    size[0],
                    size[1],
                    size[2],
                    shape.shafts.len(),
                    shape.blades.len(),
                    shape.coils.len(),
                    turbine.speed(&machine.formed.design),
                    turbine.rotor_energy,
                    turbine.energy as i32,
                    machine.formed.design.energy_capacity,
                    turbine.steam,
                    turbine.water,
                    turbine.intake_rate(&machine.formed.design),
                    turbine.inductor,
                    turbine.active,
                    time,
                    scans,
                    shape.variant.name(),
                    shape.variant.max_extraction_rate(),
                    shape.charging_ports.len()
                )
            }
            Err(reason) => format!(
                "Turbine at {},{},{}: not formed ({reason}), active {}, t={}, scans={}",
                pos[0],
                pos[1],
                pos[2],
                turbine_state(&data).active,
                time,
                scans
            ),
        },
        TURBINE_BEARING | RT_BEARING => match turbine_read_scan(host, level, pos) {
            Ok(formed) => {
                let master_data = formed
                    .shape
                    .master_controller()
                    .and_then(|master| host.block_entity(level, master))
                    .and_then(|entity| entity.data(host))
                    .unwrap_or_else(|| data.clone());
                let turbine = turbine_state(&master_data);
                format!(
                    "Turbine Rotor Bearing at {},{},{}: speed {:.1}, rotor energy {:.1}, inductor {}, active {}, t={}",
                    pos[0],
                    pos[1],
                    pos[2],
                    turbine.speed(&formed.design),
                    turbine.rotor_energy,
                    turbine.inductor,
                    turbine.active,
                    time
                )
            }
            Err(reason) => format!(
                "Turbine Rotor Bearing at {},{},{}: not formed ({reason}), active {}, t={}",
                pos[0],
                pos[1],
                pos[2],
                turbine_state(&data).active,
                time
            ),
        },
        TURBINE_FLUID_PORT | RT_FLUID_PORT | R_FLUID_PORT => {
            let direction = read_direction(&data);
            let held = match level.capability(host, &FLUIDS, pos, None) {
                Some(handler) => {
                    let amount = handler.amount(host, 0);
                    let id = handler
                        .resource(host, 0)
                        .and_then(|resource| resource.fluid().key())
                        .map(|key| key.id(host).to_owned());
                    id.map_or_else(|| "empty".to_owned(), |id| format!("{id} {amount} mB"))
                }
                None => "empty".to_owned(),
            };
            let name = if block.as_str() == R_FLUID_PORT {
                "Reactor Fluid Port"
            } else if block.as_str() == RT_FLUID_PORT {
                "Turbine Fluid Port (Reinforced)"
            } else {
                "Turbine Fluid Port"
            };
            format!(
                "{name} at {},{},{}: {direction}, {held}, t={}",
                pos[0], pos[1], pos[2], time
            )
        }
        TURBINE_POWER_PORT | RT_POWER_PORT => format!(
            "Turbine Power Tap at {},{},{}: {}/{} FE, t={}",
            pos[0],
            pos[1],
            pos[2],
            read_int(&data, "energy"),
            if block.as_str() == RT_POWER_PORT {
                RT_TAP_CAPACITY
            } else {
                TURBINE_TAP_CAPACITY
            },
            time
        ),
        T_CHARGING_PORT | RT_CHARGING_PORT => format!(
            "Turbine Charging Port at {},{},{}: {}, out {}, rate {} FE/t, t={}",
            pos[0],
            pos[1],
            pos[2],
            charge_slot_text(host, level, pos, CHARGE_INPUT_SLOT),
            charge_slot_text(host, level, pos, CHARGE_OUTPUT_SLOT),
            turbine_variant_of(&block).map_or(0, TurbineVariant::charger_rate),
            time
        ),
        T_CREATIVE_STEAM | RT_CREATIVE_STEAM => format!(
            "Turbine Creative Steam Generator at {},{},{}: t={}",
            pos[0], pos[1], pos[2], time
        ),
        T_REDSTONE_PORT | RT_REDSTONE_PORT => format!(
            "Turbine Redstone Port at {},{},{}: {}, t={}",
            pos[0],
            pos[1],
            pos[2],
            redstone_text(redstone_setting(&data)),
            time
        ),
        REDSTONE_PORT | R_REDSTONE_PORT => format!(
            "Reactor Redstone Port at {},{},{}: {}, t={}",
            pos[0],
            pos[1],
            pos[2],
            redstone_text(redstone_setting(&data)),
            time
        ),
        R_FLUID_ACCESS_PORT => {
            let (fuel, fuel_amount) = read_tank(&data, "invin");
            let (waste, waste_amount) = read_tank(&data, "invout");
            format!(
                "Reactor Fluid Access Port at {},{},{}: {}, fuel {}, waste {}, t={}",
                pos[0],
                pos[1],
                pos[2],
                read_direction(&data),
                tank_text(&fuel, fuel_amount),
                tank_text(&waste, waste_amount),
                time
            )
        }
        _ => format!("No reactor block at {}, {}, {}.", pos[0], pos[1], pos[2]),
    }
}

fn position_argument(value: Option<&CommandArgumentValue>) -> Option<[i32; 3]> {
    match value? {
        CommandArgumentValue::BlockPos(pos) => Some(*pos),
        _ => None,
    }
}

fn integer_argument(value: Option<&CommandArgumentValue>) -> Option<i32> {
    match value? {
        CommandArgumentValue::Integer(percent) => Some(*percent),
        _ => None,
    }
}

fn word_argument(value: Option<&CommandArgumentValue>) -> Option<&str> {
    match value? {
        CommandArgumentValue::String(word) => Some(word.as_str()),
        _ => None,
    }
}

fn feedback(host: &mut dyn ServerHost, line: &str) {
    let _ = host.commands().feedback(Text::literal(line));
}

// ---------------------------------------------------------------------------
// Saved-compound reads
// ---------------------------------------------------------------------------

fn read_int(nbt: &Compound, key: &str) -> i32 {
    match nbt.get(&key.into()) {
        Some(Tag::Int(value)) => *value,
        _ => 0,
    }
}

fn write_int(nbt: &mut Compound, key: &str, value: i32) {
    nbt.insert(key.into(), Tag::Int(value));
}

/// An int in a saved compound; None for an absent key or another type.
fn read_optional_int(nbt: &Compound, key: &str) -> Option<i32> {
    match nbt.get(&key.into()) {
        Some(Tag::Int(value)) => Some(*value),
        _ => None,
    }
}

/// A string in a saved compound; None for an absent key or another type.
fn read_str(nbt: &Compound, key: &str) -> Option<String> {
    match nbt.get(&key.into()) {
        Some(Tag::String(value)) => Some(value.to_string_lossy()),
        _ => None,
    }
}

fn write_str(nbt: &mut Compound, key: &str, value: &str) {
    nbt.insert(key.into(), Tag::String(value.into()));
}

/// An unsigned 64-bit amount, as upstream's `WideAmount` integer part, kept in a `Long`.
fn read_u64(nbt: &Compound, key: &str) -> u64 {
    match nbt.get(&key.into()) {
        Some(Tag::Long(value)) => *value as u64,
        _ => 0,
    }
}

fn write_u64(nbt: &mut Compound, key: &str, value: u64) {
    nbt.insert(key.into(), Tag::Long(value as i64));
}

fn read_f64(nbt: &Compound, key: &str) -> Option<f64> {
    match nbt.get(&key.into()) {
        Some(Tag::Double(bits)) => Some(f64::from_bits(*bits)),
        _ => None,
    }
}

fn write_f64(nbt: &mut Compound, key: &str, value: f64) {
    nbt.insert(key.into(), Tag::Double(value.to_bits()));
}

fn read_bool(nbt: &Compound, key: &str) -> bool {
    matches!(nbt.get(&key.into()), Some(Tag::Byte(1)))
}

fn write_bool(nbt: &mut Compound, key: &str, value: bool) {
    nbt.insert(key.into(), Tag::Byte(i8::from(value)));
}

// ---------------------------------------------------------------------------
// The turbine's block entities and the reactor's fluid port
// ---------------------------------------------------------------------------

/// The turbine's machine (`TurbineControllerEntity`): owns on/off, the
/// inductor, the rotor energy, the FE buffer and the water/steam tanks.
struct TurbineControllerPart;
/// The steam-in / water-out face (`TurbineFluidPortEntity`).
struct TurbineFluidPortPart;
/// The FE face (`TurbinePowerTapEntity`).
struct TurbinePowerPortPart;
/// The rotor bearing (`TurbineRotorBearingEntity`): the rotor's anchor on a
/// face, and the block the inductor is engaged at (upstream's switch is in the
/// controller's GUI).
struct TurbineBearingPart;
/// The reactor's active fluid port (`ReactorFluidPortEntity`): water in,
/// steam out, and the block that makes a reactor actively cooled.
struct ReactorFluidPortPart;
/// The reactor's fluid access port (`ReactorFluidAccessPortEntity`): its fuel
/// tank on the input face, its waste tank on the output one; the reactor's
/// refuel cycle reads and writes them.
struct ReactorFluidAccessPortPart;

#[mod_api::horizon_part]
impl BlockPart for TurbineControllerPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for TurbineControllerPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        turbine_tick(host, event);
    }
}

macro_rules! fluid_port_part {
    ($part:ty) => {
        #[mod_api::horizon_part]
        impl BlockPart for $part {
            /// A bucket (or any fluid container) right-clicked on the port moves
            /// its fluid into or out of the machine's tank
            /// (`FluidUtil.interactWithFluidHandler`).
            fn use_item_on(
                &self,
                host: &mut dyn ServerHost,
                event: &mut UseItemOnEvent<'_>,
            ) -> Option<InteractionResult> {
                let click = event.click;
                let player = host.player(click.player)?;
                let level = player.level(host)?;
                let side = Direction::ALL
                    .into_iter()
                    .find(|d| d.normal() == click.hit.face);
                fluid_util::interact_with_fluid_handler(
                    host, player, click.hand, level, click.pos, side,
                )
                .then_some(InteractionResult::Success)
            }
        }

        #[mod_api::horizon_part]
        impl BlockEntityPart for $part {
            fn block_entity(
                &self,
                _level: LevelSide,
                _event: &mut BlockEntityEvent<'_>,
            ) -> Option<Compound> {
                Some(Compound::new())
            }
        }
    };
}

fluid_port_part!(TurbineFluidPortPart);
fluid_port_part!(ReactorFluidPortPart);
fluid_port_part!(ReactorFluidAccessPortPart);
plain_part!(TurbinePowerPortPart);
plain_part!(TurbineBearingPart);

/// The turbine's item charger (`TurbineChargingPortEntity`): its two slots are
/// filled from the machine's buffer by the controller's tick, like the
/// reactor's.
struct TurbineChargingPortPart;

#[mod_api::horizon_part]
impl BlockPart for TurbineChargingPortPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for TurbineChargingPortPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// The port itself does nothing on its tick: the controller charges its slot.
    fn block_entity_tick(&self, _host: &mut dyn ServerHost, _event: &mut BlockEntityTickEvent<'_>) {
    }
}

/// The creative steam generator (`TurbineCreativeSteamGenerator`): every tick
/// it fills the turbine's input tank with the hard intake limit.
struct TurbineCreativeSteamPart;

#[mod_api::horizon_part]
impl BlockPart for TurbineCreativeSteamPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for TurbineCreativeSteamPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }
}

/// The redstone port (`TurbineRedstonePortEntity`): its own saved setting, a
/// server tick that runs it, and the block's redstone answer.
struct TurbineRedstonePortPart;

#[mod_api::horizon_part]
impl BlockPart for TurbineRedstonePortPart {
    /// Upstream `TurbineRedstonePortBlock.getSignal`/`getDirectSignal`: 15 on
    /// every face while the sensor's test passes, 0 otherwise (the port is
    /// lit only for an output sensor that matches, or an arriving signal).
    fn block_signal(&self, _level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        event.signal = if redstone_output(event.dimension.key(), pos) {
            15
        } else {
            0
        };
    }

    /// Upstream `isSignalSource` answers true for the port always, so wire
    /// beside it connects whether or not a sensor is set.
    fn is_signal_source(&self, _level: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        event.source = true;
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for TurbineRedstonePortPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        turbine_redstone_port_tick(host, event);
    }
}

/// The reactor's redstone port (`ReactorRedstonePortEntity`, 0.2.30): the same
/// block hooks and its own saved setting, ticking the reactor's master.
struct ReactorRedstonePortPart;

#[mod_api::horizon_part]
impl BlockPart for ReactorRedstonePortPart {
    /// Upstream `ReactorRedstonePortBlock.getSignal`/`getDirectSignal`: 15 on
    /// every face while the sensor's test passes, 0 otherwise.
    fn block_signal(&self, _level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        event.signal = if redstone_output(event.dimension.key(), pos) {
            15
        } else {
            0
        };
    }

    /// Upstream `isSignalSource` answers true always, as the turbine's does.
    fn is_signal_source(&self, _level: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        event.source = true;
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for ReactorRedstonePortPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        reactor_redstone_port_tick(host, event);
    }
}

/// The turbine port's tank: input mode answers the steam tank (fills only),
/// output mode the water tank (drains only) - upstream's active fluid port
/// exposes the gas on input and the coolant on output.
struct TurbineFluids {
    at: BlockSide,
}

impl TurbineFluids {
    fn machine(&self, host: &mut dyn ServerHost) -> Option<(TurbineMachine, Compound)> {
        let machine = turbine_at(host, self.at.level, self.at.pos).ok()?;
        let entity = host.block_entity(self.at.level, machine.master)?;
        let data = entity.data(host)?;
        Some((machine, data))
    }
}

impl ResourceHandler<FluidResource> for TurbineFluids {
    fn size(&self, _host: &mut dyn ServerHost) -> usize {
        1
    }

    fn resource(&self, host: &mut dyn ServerHost, index: usize) -> Option<FluidResource> {
        if index != 0 {
            return None;
        }
        let direction = port_direction(host, self.at.level, self.at.pos);
        let (_, data) = self.machine(host)?;
        let turbine = turbine_state(&data);
        let (id, amount) = match direction {
            IoDirection::Input => (STEAM, turbine.steam),
            IoDirection::Output => (WATER, turbine.water),
        };
        if amount <= 0 {
            return None;
        }
        let key = host.fluid_key(id)?;
        Some(FluidResource::of(&FluidStack::new(
            key,
            u32::try_from(amount).unwrap_or(0),
        )))
    }

    fn amount(&self, host: &mut dyn ServerHost, index: usize) -> u32 {
        if index != 0 {
            return 0;
        }
        let direction = port_direction(host, self.at.level, self.at.pos);
        self.machine(host).map_or(0, |(_, data)| {
            let turbine = turbine_state(&data);
            let amount = match direction {
                IoDirection::Input => turbine.steam,
                IoDirection::Output => turbine.water,
            };
            u32::try_from(amount.max(0)).unwrap_or(0)
        })
    }

    fn capacity(&self, host: &mut dyn ServerHost, index: usize, _resource: &FluidResource) -> u32 {
        if index != 0 {
            return 0;
        }
        self.machine(host).map_or(0, |(machine, _)| {
            u32::try_from(machine.formed.design.fluid_capacity.max(0)).unwrap_or(0)
        })
    }

    fn is_valid(&self, host: &mut dyn ServerHost, index: usize, resource: &FluidResource) -> bool {
        if index != 0 || port_direction(host, self.at.level, self.at.pos) != IoDirection::Input {
            return false;
        }
        resource
            .fluid()
            .key()
            .is_some_and(|key| key.id(host) == STEAM)
    }

    fn insert(
        &self,
        host: &mut dyn ServerHost,
        _tx: &Transaction,
        index: usize,
        resource: &FluidResource,
        amount: u32,
    ) -> u32 {
        if index != 0 || port_direction(host, self.at.level, self.at.pos) != IoDirection::Input {
            return 0;
        }
        let Some(key) = resource.fluid().key() else {
            return 0;
        };
        if key.id(host) != STEAM {
            return 0;
        }
        let Some((machine, data)) = self.machine(host) else {
            return 0;
        };
        let mut turbine = turbine_state(&data);
        let taken = turbine.insert_steam(
            &machine.formed.design,
            i32::try_from(amount).unwrap_or(i32::MAX),
        );
        if taken == 0 {
            return 0;
        }
        let Some(entity) = host.block_entity(self.at.level, machine.master) else {
            return 0;
        };
        let mut patch = Compound::new();
        store_turbine(&mut patch, &turbine);
        if entity.merge_data(host, patch).is_err() {
            return 0;
        }
        u32::try_from(taken).unwrap_or(0)
    }

    fn extract(
        &self,
        host: &mut dyn ServerHost,
        _tx: &Transaction,
        index: usize,
        resource: &FluidResource,
        amount: u32,
    ) -> u32 {
        if index != 0 || port_direction(host, self.at.level, self.at.pos) != IoDirection::Output {
            return 0;
        }
        let Some(key) = resource.fluid().key() else {
            return 0;
        };
        if key.id(host) != WATER {
            return 0;
        }
        let Some((machine, data)) = self.machine(host) else {
            return 0;
        };
        let mut turbine = turbine_state(&data);
        let taken = turbine.take_water(i32::try_from(amount).unwrap_or(i32::MAX));
        if taken == 0 {
            return 0;
        }
        let Some(entity) = host.block_entity(self.at.level, machine.master) else {
            return 0;
        };
        let mut patch = Compound::new();
        store_turbine(&mut patch, &turbine);
        if entity.merge_data(host, patch).is_err() {
            return 0;
        }
        u32::try_from(taken).unwrap_or(0)
    }
}

/// The reactor fluid port: input mode takes water into the reactor's liquid
/// tank (the tank's shared capacity), output mode gives the steam in its gas
/// tank. The port's state lives in the master controller's compound.
struct ReactorFluid {
    at: BlockSide,
}

impl ReactorFluid {
    fn machine(&self, host: &mut dyn ServerHost) -> Option<(ReactorMachine, Compound)> {
        let machine = reactor_at(host, self.at.level, self.at.pos).ok()?;
        let entity = host.block_entity(self.at.level, machine.master)?;
        let data = entity.data(host)?;
        Some((machine, data))
    }
}

/// The current reactor formation and its master controller's compound.
struct ReactorMachine {
    master: [i32; 3],
    formed: Formed,
}

fn reactor_at(
    host: &dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
) -> Result<ReactorMachine, Arc<str>> {
    let formed = read_scan(host, level, pos)?;
    let Some(master) = formed.shape.master_controller() else {
        return Err(Arc::from("the reactor has no controller"));
    };
    Ok(ReactorMachine {
        master,
        formed: (*formed).clone(),
    })
}

impl ResourceHandler<FluidResource> for ReactorFluid {
    fn size(&self, _host: &mut dyn ServerHost) -> usize {
        1
    }

    fn resource(&self, host: &mut dyn ServerHost, index: usize) -> Option<FluidResource> {
        if index != 0 {
            return None;
        }
        let direction = port_direction(host, self.at.level, self.at.pos);
        let (_, data) = self.machine(host)?;
        let reactor = reactor_state(&data);
        let (id, amount) = match direction {
            IoDirection::Input => (WATER, reactor.liquid),
            IoDirection::Output => (STEAM, reactor.gas),
        };
        if amount <= 0 {
            return None;
        }
        let key = host.fluid_key(id)?;
        Some(FluidResource::of(&FluidStack::new(
            key,
            u32::try_from(amount).unwrap_or(0),
        )))
    }

    fn amount(&self, host: &mut dyn ServerHost, index: usize) -> u32 {
        if index != 0 {
            return 0;
        }
        let direction = port_direction(host, self.at.level, self.at.pos);
        self.machine(host).map_or(0, |(_, data)| {
            let reactor = reactor_state(&data);
            let amount = match direction {
                IoDirection::Input => reactor.liquid,
                IoDirection::Output => reactor.gas,
            };
            u32::try_from(amount.max(0)).unwrap_or(0)
        })
    }

    fn capacity(&self, host: &mut dyn ServerHost, index: usize, _resource: &FluidResource) -> u32 {
        if index != 0 {
            return 0;
        }
        self.machine(host)
            .map_or(0, |(machine, _)| machine.formed.design.fluid_capacity)
    }

    fn is_valid(&self, host: &mut dyn ServerHost, index: usize, resource: &FluidResource) -> bool {
        if index != 0 || port_direction(host, self.at.level, self.at.pos) != IoDirection::Input {
            return false;
        }
        resource
            .fluid()
            .key()
            .is_some_and(|key| key.id(host) == WATER)
    }

    fn insert(
        &self,
        host: &mut dyn ServerHost,
        _tx: &Transaction,
        index: usize,
        resource: &FluidResource,
        amount: u32,
    ) -> u32 {
        if index != 0 || port_direction(host, self.at.level, self.at.pos) != IoDirection::Input {
            return 0;
        }
        let Some(key) = resource.fluid().key() else {
            return 0;
        };
        if key.id(host) != WATER {
            return 0;
        }
        let Some((machine, data)) = self.machine(host) else {
            return 0;
        };
        let mut reactor = reactor_state(&data);
        let taken = reactor.insert_liquid(
            machine.formed.design.fluid_capacity,
            i32::try_from(amount).unwrap_or(i32::MAX),
        );
        if taken == 0 {
            return 0;
        }
        let Some(entity) = host.block_entity(self.at.level, machine.master) else {
            return 0;
        };
        let mut patch = Compound::new();
        store_reactor(&mut patch, &reactor);
        if entity.merge_data(host, patch).is_err() {
            return 0;
        }
        u32::try_from(taken).unwrap_or(0)
    }

    fn extract(
        &self,
        host: &mut dyn ServerHost,
        _tx: &Transaction,
        index: usize,
        resource: &FluidResource,
        amount: u32,
    ) -> u32 {
        if index != 0 || port_direction(host, self.at.level, self.at.pos) != IoDirection::Output {
            return 0;
        }
        let Some(key) = resource.fluid().key() else {
            return 0;
        };
        if key.id(host) != STEAM {
            return 0;
        }
        let Some((machine, data)) = self.machine(host) else {
            return 0;
        };
        let mut reactor = reactor_state(&data);
        let taken = reactor.take_gas(i32::try_from(amount).unwrap_or(i32::MAX));
        if taken == 0 {
            return 0;
        }
        let Some(entity) = host.block_entity(self.at.level, machine.master) else {
            return 0;
        };
        let mut patch = Compound::new();
        store_reactor(&mut patch, &reactor);
        if entity.merge_data(host, patch).is_err() {
            return 0;
        }
        u32::try_from(taken).unwrap_or(0)
    }
}

/// The reactor fluid access port: the fuel tank on the input face, the waste
/// tank on the output face. Both tanks live in the port's own compound
/// (`invin`/`invout`); the reactor's refuel cycle moves them on the master tick.
struct ReactorAccessFluid {
    at: BlockSide,
}

impl ReactorAccessFluid {
    fn data(&self, host: &mut dyn ServerHost) -> Option<Compound> {
        host.block_entity(self.at.level, self.at.pos)
            .and_then(|entity| entity.data(host))
    }

    /// Saves one tank of the port; false when the port is gone or refuses the write.
    fn write(&self, host: &mut dyn ServerHost, key: &str, fluid: &str, amount: i32) -> bool {
        let Some(entity) = host.block_entity(self.at.level, self.at.pos) else {
            return false;
        };
        let mut patch = Compound::new();
        write_tank(&mut patch, key, fluid, amount);
        matches!(entity.merge_data(host, patch), Ok(true))
    }
}

impl ResourceHandler<FluidResource> for ReactorAccessFluid {
    fn size(&self, _host: &mut dyn ServerHost) -> usize {
        1
    }

    fn resource(&self, host: &mut dyn ServerHost, index: usize) -> Option<FluidResource> {
        if index != 0 {
            return None;
        }
        let direction = port_direction(host, self.at.level, self.at.pos);
        let data = self.data(host)?;
        let key = match direction {
            IoDirection::Input => "invin",
            IoDirection::Output => "invout",
        };
        let (fluid, amount) = read_tank(&data, key);
        if amount <= 0 {
            return None;
        }
        let fluid_key = host.fluid_key(&fluid)?;
        let stack = FluidStack::new(fluid_key, u32::try_from(amount).unwrap_or(0));
        Some(FluidResource::of(&stack))
    }

    fn amount(&self, host: &mut dyn ServerHost, index: usize) -> u32 {
        if index != 0 {
            return 0;
        }
        let direction = port_direction(host, self.at.level, self.at.pos);
        let Some(data) = self.data(host) else {
            return 0;
        };
        let key = match direction {
            IoDirection::Input => "invin",
            IoDirection::Output => "invout",
        };
        u32::try_from(read_tank(&data, key).1).unwrap_or(0)
    }

    fn capacity(&self, _host: &mut dyn ServerHost, index: usize, _resource: &FluidResource) -> u32 {
        if index != 0 {
            return 0;
        }
        u32::try_from(runtime::FLUID_ACCESS_TANK_CAPACITY).unwrap_or(0)
    }

    fn is_valid(&self, host: &mut dyn ServerHost, index: usize, resource: &FluidResource) -> bool {
        if index != 0 || port_direction(host, self.at.level, self.at.pos) != IoDirection::Input {
            return false;
        }
        resource
            .fluid()
            .key()
            .is_some_and(|key| key.id(host) == YELLORIUM)
    }

    fn insert(
        &self,
        host: &mut dyn ServerHost,
        _tx: &Transaction,
        index: usize,
        resource: &FluidResource,
        amount: u32,
    ) -> u32 {
        if index != 0 || port_direction(host, self.at.level, self.at.pos) != IoDirection::Input {
            return 0;
        }
        let Some(key) = resource.fluid().key() else {
            return 0;
        };
        if key.id(host) != YELLORIUM {
            return 0;
        }
        let Some(data) = self.data(host) else {
            return 0;
        };
        let (held, held_amount) = read_tank(&data, "invin");
        if held_amount > 0 && held != YELLORIUM {
            return 0;
        }
        let room = (runtime::FLUID_ACCESS_TANK_CAPACITY - held_amount).max(0);
        let taken = i32::try_from(amount).unwrap_or(i32::MAX).min(room);
        if taken <= 0 || !self.write(host, "invin", YELLORIUM, held_amount + taken) {
            return 0;
        }
        u32::try_from(taken).unwrap_or(0)
    }

    fn extract(
        &self,
        host: &mut dyn ServerHost,
        _tx: &Transaction,
        index: usize,
        resource: &FluidResource,
        amount: u32,
    ) -> u32 {
        if index != 0 || port_direction(host, self.at.level, self.at.pos) != IoDirection::Output {
            return 0;
        }
        let Some(key) = resource.fluid().key() else {
            return 0;
        };
        let Some(data) = self.data(host) else {
            return 0;
        };
        let (fluid, held) = read_tank(&data, "invout");
        if held <= 0 || fluid != key.id(host) {
            return 0;
        }
        let taken = i32::try_from(amount).unwrap_or(i32::MAX).min(held);
        if taken <= 0 || !self.write(host, "invout", &fluid, held - taken) {
            return 0;
        }
        u32::try_from(taken).unwrap_or(0)
    }
}

/// Queues a tap position for this level's energy push (once per tap per tick).
fn queue_tap(level: LevelRef, pos: [i32; 3]) {
    let mut queue = TAP_QUEUE
        .lock()
        .expect("the tap queue lock is held for one push");
    if !queue
        .iter()
        .any(|(queued_level, queued)| *queued_level == level && *queued == pos)
    {
        queue.push((level, pos));
    }
}

/// Queues a port position for this level's fluid push (once per port per tick).
fn queue_fluid(level: LevelRef, pos: [i32; 3]) {
    let mut queue = FLUID_QUEUE
        .lock()
        .expect("the fluid queue lock is held for one push");
    if !queue
        .iter()
        .any(|(queued_level, queued)| *queued_level == level && *queued == pos)
    {
        queue.push((level, pos));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_six_reactor_blocks_are_the_six_parts() {
        assert_eq!(part_of(CASING), Some(Part::Casing));
        assert_eq!(part_of(CONTROLLER), Some(Part::Controller));
        assert_eq!(part_of(FUEL_ROD), Some(Part::FuelRod));
        assert_eq!(part_of(CONTROL_ROD), Some(Part::ControlRod));
        assert_eq!(part_of(ACCESS_PORT), Some(Part::AccessPort));
        assert_eq!(part_of(POWER_TAP), Some(Part::PowerTap));
        assert_eq!(part_of("minecraft:iron_block"), None);
        assert_eq!(part_of(GLASS), Some(Part::Glass));
        // The redstone port (0.2.30), both variants.
        assert_eq!(part_of(REDSTONE_PORT), Some(Part::RedstonePort));
        assert_eq!(part_of(R_REDSTONE_PORT), Some(Part::RedstonePort));
        assert_eq!(
            variant_of(REDSTONE_PORT),
            Some(ReactorVariant::Basic),
            "the basic port is a basic part"
        );
        assert_eq!(
            variant_of(R_REDSTONE_PORT),
            Some(ReactorVariant::Reinforced)
        );
        assert_eq!(
            part_of_variant(REDSTONE_PORT, ReactorVariant::Reinforced),
            None,
            "basic port is not a part of a reinforced machine"
        );
    }

    #[test]
    fn the_reactor_glass_is_a_shell_part_of_its_own_variant_only() {
        // Content.java registers basic_reactorglass (Basic) and
        // reinforced_reactorglass (Reinforced) with ReactorPartType.Glass, and
        // upstream isPartCompatible refuses the other variant's parts: in the
        // scan's reader wrong-variant glass reads as no part (a hole).
        assert_eq!(part_of(R_GLASS), Some(Part::Glass));
        assert_eq!(variant_of(GLASS), Some(ReactorVariant::Basic));
        assert_eq!(variant_of(R_GLASS), Some(ReactorVariant::Reinforced));
        assert_eq!(
            part_of_variant(GLASS, ReactorVariant::Basic),
            Some(Part::Glass)
        );
        assert_eq!(
            part_of_variant(GLASS, ReactorVariant::Reinforced),
            None,
            "basic glass is not a part of a reinforced machine"
        );
        assert_eq!(
            part_of_variant(R_GLASS, ReactorVariant::Reinforced),
            Some(Part::Glass)
        );
        assert_eq!(
            part_of_variant(R_GLASS, ReactorVariant::Basic),
            None,
            "reinforced glass is not a part of a basic machine"
        );
    }

    #[test]
    fn the_creative_water_generator_is_a_reinforced_reactor_part_only() {
        // Content.java (2.4.27) registers only
        // reinforced_reactorcreativewatergenerator (ReactorVariant.Reinforced,
        // ReactorPartType.CreativeWaterGenerator): there is no basic block.
        assert_eq!(
            part_of(R_CREATIVE_WATER_GENERATOR),
            Some(Part::CreativeWaterGenerator)
        );
        assert_eq!(
            variant_of(R_CREATIVE_WATER_GENERATOR),
            Some(ReactorVariant::Reinforced)
        );
        assert_eq!(
            part_of_variant(R_CREATIVE_WATER_GENERATOR, ReactorVariant::Reinforced),
            Some(Part::CreativeWaterGenerator)
        );
        assert_eq!(
            part_of_variant(R_CREATIVE_WATER_GENERATOR, ReactorVariant::Basic),
            None,
            "the creative water generator is not a part of a basic machine"
        );
        assert_eq!(
            part_of_variant(R_CASING, ReactorVariant::Reinforced),
            Some(Part::Casing),
            "the reinforced shell is still read"
        );
    }

    #[test]
    fn the_turbine_blocks_map_to_their_parts_and_variants() {
        // The reinforced turbine's shell is the same roles in the other block
        // family, and upstream isPartCompatible refuses the other variant's
        // parts (0.2.27).
        assert_eq!(turbine_part_of(TURBINE_CASING), Some(TurbinePart::Casing));
        assert_eq!(turbine_part_of(RT_CASING), Some(TurbinePart::Casing));
        assert_eq!(
            turbine_variant_of(TURBINE_CASING),
            Some(TurbineVariant::Basic)
        );
        assert_eq!(
            turbine_variant_of(RT_CONTROLLER),
            Some(TurbineVariant::Reinforced)
        );
        assert_eq!(
            turbine_part_of_variant(TURBINE_CASING, TurbineVariant::Reinforced),
            None,
            "a basic casing is not a part of a reinforced turbine"
        );
        assert_eq!(
            turbine_part_of_variant(RT_BEARING, TurbineVariant::Reinforced),
            Some(TurbinePart::RotorBearing)
        );
        assert_eq!(
            turbine_part_of(T_CHARGING_PORT),
            Some(TurbinePart::ChargingPort)
        );
        assert_eq!(
            turbine_part_of(RT_CHARGING_PORT),
            Some(TurbinePart::ChargingPort)
        );
        assert_eq!(
            turbine_part_of(T_REDSTONE_PORT),
            Some(TurbinePart::RedstonePort)
        );
        assert_eq!(
            turbine_part_of(RT_CREATIVE_STEAM),
            Some(TurbinePart::CreativeSteamGenerator)
        );
        assert_eq!(turbine_part_of("minecraft:iron_block"), None);
    }

    #[test]
    fn the_charging_ports_are_shell_parts_of_their_own_variant() {
        // Content.java registers basic_reactorchargingportfe (Basic) and
        // reinforced_reactorchargingportfe (Reinforced) with
        // ReactorPartType.ChargingPortFE, and upstream isPartCompatible
        // refuses the other variant's parts: in the scan's reader a
        // wrong-variant charging port reads as no part (a hole).
        assert_eq!(part_of(CHARGE_PORT), Some(Part::ChargingPortFE));
        assert_eq!(part_of(R_CHARGE_PORT), Some(Part::ChargingPortFE));
        assert_eq!(variant_of(CHARGE_PORT), Some(ReactorVariant::Basic));
        assert_eq!(variant_of(R_CHARGE_PORT), Some(ReactorVariant::Reinforced));
        assert_eq!(
            part_of_variant(CHARGE_PORT, ReactorVariant::Basic),
            Some(Part::ChargingPortFE)
        );
        assert_eq!(
            part_of_variant(CHARGE_PORT, ReactorVariant::Reinforced),
            None,
            "a basic charging port is not a part of a reinforced machine"
        );
        assert_eq!(
            part_of_variant(R_CHARGE_PORT, ReactorVariant::Reinforced),
            Some(Part::ChargingPortFE)
        );
        assert_eq!(
            part_of_variant(R_CHARGE_PORT, ReactorVariant::Basic),
            None,
            "a reinforced charging port is not a part of a basic machine"
        );
    }

    #[test]
    fn the_reinforced_blocks_are_the_same_parts_of_the_other_variant() {
        // Content.java registers the reinforced set with the same part types;
        // upstream's isPartCompatible refuses a shell mixing the variants.
        for (basic, reinforced, part) in [
            (CASING, R_CASING, Part::Casing),
            (CONTROLLER, R_CONTROLLER, Part::Controller),
            (FUEL_ROD, R_FUEL_ROD, Part::FuelRod),
            (CONTROL_ROD, R_CONTROL_ROD, Part::ControlRod),
            (ACCESS_PORT, R_ACCESS_PORT, Part::AccessPort),
            (POWER_TAP, R_POWER_TAP, Part::PowerTap),
        ] {
            assert_eq!(part_of(reinforced), Some(part));
            assert_eq!(variant_of(basic), Some(ReactorVariant::Basic));
            assert_eq!(variant_of(reinforced), Some(ReactorVariant::Reinforced));
            assert_eq!(
                part_of_variant(basic, ReactorVariant::Reinforced),
                None,
                "a basic part is not a part of a reinforced machine"
            );
            assert_eq!(
                part_of_variant(reinforced, ReactorVariant::Basic),
                None,
                "a reinforced part is not a part of a basic machine"
            );
            assert_eq!(
                part_of_variant(reinforced, ReactorVariant::Reinforced),
                Some(part)
            );
        }
        assert_eq!(R_TAP_CAPACITY, 50_000_000);
        assert_eq!(variant_of("minecraft:iron_block"), None);
    }

    #[test]
    fn the_vanilla_storage_blocks_are_the_registered_moderators() {
        // ReactorGameData.registerModerators names these by their c: tags;
        // the glue maps the vanilla members by direct id. Reactor parts and
        // unregistered blocks are not moderators.
        assert_eq!(
            moderator_of("minecraft:iron_block"),
            Some(MODERATOR_IRON_BLOCK)
        );
        assert_eq!(
            moderator_of("minecraft:diamond_block"),
            Some(MODERATOR_DIAMOND_BLOCK)
        );
        assert_eq!(
            moderator_of("minecraft:gold_block"),
            Some(MODERATOR_GOLD_BLOCK)
        );
        assert_eq!(
            moderator_of("minecraft:emerald_block"),
            Some(MODERATOR_EMERALD_BLOCK)
        );
        assert_eq!(
            moderator_of("minecraft:copper_block"),
            Some(MODERATOR_COPPER_BLOCK)
        );
        assert_eq!(
            moderator_of("minecraft:netherite_block"),
            Some(MODERATOR_NETHERITE_BLOCK)
        );
        assert_eq!(moderator_of("minecraft:ice"), Some(MODERATOR_ICE));
        assert_eq!(moderator_of("minecraft:glass"), Some(MODERATOR_GLASS_BLOCK));
        assert_eq!(moderator_of("minecraft:stone"), None);
        assert_eq!(moderator_of(CASING), None);
        assert_eq!(moderator_of(FUEL_ROD), None);
    }

    #[test]
    fn a_stored_reactor_reads_back() {
        let mut nbt = Compound::new();
        let mut reactor = Reactor::new();
        reactor.active = true;
        reactor.fuel = 2_500;
        reactor.energy = 1_234.5;
        reactor.fuel_heat = 88.25;
        reactor.reactor_heat = 61.5;
        reactor.insertion = 37;
        store_reactor(&mut nbt, &reactor);
        let back = reactor_state(&nbt);
        assert_eq!(back, reactor);
        assert_eq!(read_int(&nbt, "insertion"), 37);
        assert_eq!(read_int(&nbt, "energy"), 1_234);
        assert!((read_f64(&nbt, "energy_fraction").unwrap_or(0.0) - 0.5).abs() < 1e-9);
    }

    #[test]
    fn the_status_readout_is_operator_only() {
        // The readout names a loaded access port's contents at coordinates a player
        // chooses: level 0 would let any player read another player's machine.
        assert_eq!(STATUS_LEVEL, 2);
        let command = Command::op(STATUS_USAGE, STATUS_LEVEL);
        assert_eq!(command.level, 2);
        assert!(command.usage.starts_with("bigreactors status "));
    }

    #[test]
    fn the_insertion_command_is_operator_only_and_takes_an_integer() {
        // The setter changes a machine's physics at player-chosen coordinates, so
        // it carries the status readout's operator level; its percent arrives as
        // the pin's integer argument kind.
        let command = Command::op(INSERTION_USAGE, STATUS_LEVEL);
        assert_eq!(command.level, 2);
        assert!(command.usage.starts_with("bigreactors insertion "));
        assert!(command.usage.contains("<percent:integer>"));
        assert_eq!(
            integer_argument(Some(&CommandArgumentValue::Integer(42))),
            Some(42)
        );
        assert_eq!(
            integer_argument(Some(&CommandArgumentValue::String("42".into()))),
            None
        );
        assert_eq!(integer_argument(None), None);
    }

    #[test]
    fn a_formation_is_answered_from_the_cache_until_it_is_cleared() {
        // A formed machine's proof survives a change that cannot touch it; a change
        // inside its box drops it, so the next tick re-scans.
        let mut cache: Formations<u8, &'static str> = Formations::new();
        cache.insert([1], &proven_formation(Ok("formed")));
        assert_eq!(cached_answer(&cache, 1), Some(Ok("formed")));
        cache.invalidate(LevelKey::OVERWORLD, [11, 21, 31], false);
        assert_eq!(cached_answer(&cache, 1), None);
    }

    /// The answer a cache holds for `key`, as a plain value: `None` when the proof was
    /// dropped, `Some(Ok(_))` when it formed, `Some(Err(()))` when it did not.
    fn cached_answer(
        cache: &Formations<u8, &'static str>,
        key: u8,
    ) -> Option<Result<&'static str, ()>> {
        cache
            .get(&key)
            .map(|answer| answer.map(|shared| *shared).map_err(|_| ()))
    }

    /// A proof of a machine whose box is `[10,20,30]..=[12,22,32]`.
    fn proven_formation(answer: Result<&'static str, &'static str>) -> Proven<&'static str> {
        Proven {
            answer: answer.map(Arc::new).map_err(Arc::from),
            level: LevelKey::OVERWORLD,
            min: [10, 20, 30],
            max: [12, 22, 32],
        }
    }

    #[test]
    fn an_unrelated_block_change_does_not_force_a_rescan() {
        // The tick cost this cache exists to avoid: a break four blocks north of the
        // shell cannot change the machine, so its proof must stand and no controller
        // scans on the next tick.
        let mut cache: Formations<u8, &'static str> = Formations::new();
        cache.insert([1], &proven_formation(Ok("formed")));
        cache.invalidate(LevelKey::OVERWORLD, [10, 20, 37], false);
        assert_eq!(
            cached_answer(&cache, 1),
            Some(Ok("formed")),
            "an unrelated break dropped the proof and would force a rescan"
        );
    }

    #[test]
    fn a_part_in_the_ring_is_re_proven() {
        // A casing placed beside the shell joins the connected component and can grow
        // the box past the limit, so it must not be answered from the old proof.
        let mut cache: Formations<u8, &'static str> = Formations::new();
        cache.insert([1], &proven_formation(Ok("formed")));
        cache.invalidate(LevelKey::OVERWORLD, [13, 21, 31], true);
        assert_eq!(
            cached_answer(&cache, 1),
            None,
            "a part in the ring was ignored"
        );
        // A non-part in the same ring cannot join the component.
        cache.insert([1], &proven_formation(Ok("formed")));
        cache.invalidate(LevelKey::OVERWORLD, [13, 21, 31], false);
        assert_eq!(cached_answer(&cache, 1), Some(Ok("formed")));
    }

    #[test]
    fn a_change_in_another_level_leaves_the_proof_alone() {
        let mut cache: Formations<u8, &'static str> = Formations::new();
        cache.insert([1], &proven_formation(Ok("formed")));
        cache.invalidate(LevelKey::NETHER, [11, 21, 31], false);
        assert_eq!(
            cached_answer(&cache, 1),
            Some(Ok("formed")),
            "a Nether write dropped an Overworld proof"
        );
    }

    #[test]
    fn one_scan_answers_every_controller_of_a_component() {
        let mut cache: Formations<u8, &'static str> = Formations::new();
        cache.insert([1, 2], &proven_formation(Ok("formed")));
        assert_eq!(cached_answer(&cache, 1), Some(Ok("formed")));
        assert_eq!(
            cached_answer(&cache, 2),
            Some(Ok("formed")),
            "the machine's second controller scanned again"
        );
    }

    #[test]
    fn the_tick_budget_bounds_fresh_scans() {
        let mut budget = ScanBudget::new(2);
        assert!(budget.charge(Budget::Tick), "the first scan");
        assert!(budget.charge(Budget::Tick), "the second");
        assert!(
            !budget.charge(Budget::Tick),
            "the third waits for the next tick"
        );
        budget.begin_tick();
        assert!(budget.charge(Budget::Tick), "a new tick pays again");
    }

    /// The reviewer's bypass (0.2.4): an energizer tick asks each adjacent machine for its
    /// `capacity`, and every answer is a fresh formation scan. Inside a tick those scans
    /// are the tick's own work and must come out of the same share, or the cap bounds one
    /// scan and not the tick.
    #[test]
    fn a_capability_scan_inside_a_tick_is_charged_to_the_tick() {
        let mut budget = ScanBudget::new(SCANS_PER_TICK);
        budget.begin_tick();
        let machines = SCANS_PER_TICK + 2;
        let mut scanned = 0;
        let mut paused = 0;
        for _ in 0..machines {
            if budget.allow_scan(Budget::Action) {
                scanned += 1;
            } else {
                paused += 1;
            }
        }
        assert_eq!(
            scanned, SCANS_PER_TICK as usize,
            "a capability scan inside a tick must come out of the tick's share"
        );
        assert_eq!(
            paused, 2,
            "the machines past the share must pause, not scan"
        );
        budget.end_tick();
        assert_eq!(
            budget.take_peak(),
            SCANS_PER_TICK,
            "the readout must report the tick's fresh scans, which can never pass the share"
        );
        budget.begin_tick();
        assert!(
            budget.allow_scan(Budget::Action),
            "a machine paused by the budget recovers on a later tick"
        );
    }

    /// The readout the game leg asserts on: every fresh scan a tick runs is counted, and a
    /// read clears the high-water mark. A scan outside a tick is not tick work.
    #[test]
    fn the_readout_reports_the_busiest_tick_and_clears_it() {
        let mut budget = ScanBudget::new(SCANS_PER_TICK);
        budget.begin_tick();
        assert!(budget.allow_scan(Budget::Tick));
        assert!(budget.allow_scan(Budget::Action));
        budget.end_tick();
        assert_eq!(
            budget.take_peak(),
            2,
            "the readout must count every fresh scan of the tick"
        );
        assert_eq!(budget.take_peak(), 0, "a read clears the high-water mark");
        assert!(
            budget.allow_scan(Budget::Action),
            "a capability call outside a tick is still one free scan"
        );
        budget.end_tick();
        assert_eq!(
            budget.take_peak(),
            0,
            "a scan outside a tick is not the tick's work"
        );
    }

    /// The control: the same capability call outside a tick is one scan for one action, so
    /// it is never refused. If the fix only worked because every scan became budgeted,
    /// this fails.
    #[test]
    fn a_capability_scan_outside_a_tick_is_one_free_scan() {
        let mut budget = ScanBudget::new(SCANS_PER_TICK);
        for machine in 0..(SCANS_PER_TICK * 2) {
            assert!(
                budget.charge(Budget::Action),
                "capability call {machine} outside a tick was charged to a tick"
            );
        }
    }

    #[test]
    fn the_ring_only_matters_when_a_machine_part_moves() {
        let (min, max) = ([10, 20, 30], [12, 22, 32]);
        assert!(
            change_affects(min, max, [11, 21, 31], false),
            "a change inside the box always matters"
        );
        assert!(
            change_affects(min, max, [12, 22, 32], false),
            "a change on the shell matters"
        );
        assert!(
            change_affects(min, max, [13, 21, 31], true),
            "a part in the ring can join the component"
        );
        assert!(
            !change_affects(min, max, [13, 21, 31], false),
            "a non-part in the ring cannot"
        );
        assert!(
            !change_affects(min, max, [14, 21, 31], true),
            "a part two blocks out cannot reach the box"
        );
        assert!(
            !change_affects(min, max, [10, 20, 37], false),
            "a break four blocks away cannot"
        );
    }

    #[test]
    fn an_empty_compound_is_a_cold_off_reactor() {
        let reactor = reactor_state(&Compound::new());
        assert!(!reactor.active);
        assert_eq!(reactor.fuel, 0);
        assert_eq!(
            reactor.insertion, 0,
            "a save with no insertion key is retracted"
        );
        assert!((reactor.reactor_heat - Reactor::new().reactor_heat).abs() < f64::EPSILON);
        assert!((reactor.fertility - 1.0).abs() < f64::EPSILON);
    }

    #[test]
    fn the_energizer_blocks_are_the_four_parts() {
        assert_eq!(
            energizer_part_of(ENERGIZER_CASING),
            Some(EnergizerPart::Casing)
        );
        assert_eq!(energizer_part_of(ENERGIZER_CELL), Some(EnergizerPart::Cell));
        assert_eq!(
            energizer_part_of(ENERGIZER_CONTROLLER),
            Some(EnergizerPart::Controller)
        );
        assert_eq!(
            energizer_part_of(ENERGIZER_PORT),
            Some(EnergizerPart::PowerPort)
        );
        assert_eq!(energizer_part_of("minecraft:iron_block"), None);
        assert_eq!(
            energizer_part_of("bigreactors:basic_reactorcasing"),
            None,
            "the reactor's casing is not an energizer part"
        );
    }

    #[test]
    fn the_energizer_charging_port_is_an_energizer_part_only() {
        assert_eq!(
            energizer_part_of(ENERGIZER_CHARGE_PORT),
            Some(EnergizerPart::ChargingPort)
        );
        assert_eq!(
            part_of(ENERGIZER_CHARGE_PORT),
            None,
            "the energizer charging port is not a reactor part"
        );
        assert_eq!(
            energizer_part_of(CHARGE_PORT),
            None,
            "a reactor charging port is not an energizer part (wrong-machine shell reads as a hole)"
        );
    }

    #[test]
    fn the_energizer_status_display_is_an_energizer_part_only() {
        assert_eq!(
            energizer_part_of(ENERGIZER_STATUS),
            Some(EnergizerPart::StatusDisplay)
        );
        assert_eq!(
            part_of(ENERGIZER_STATUS),
            None,
            "the energizer status display is not a reactor part"
        );
        assert_eq!(
            energizer_part_of(CHARGE_PORT),
            None,
            "a reactor charging port is not an energizer part (wrong-machine shell reads as a hole)"
        );
    }

    #[test]
    fn a_stored_energizer_reads_back() {
        let mut nbt = Compound::new();
        let mut energizer = Energizer::new();
        energizer.active = true;
        energizer.energy = 683_212_743_470_724;
        store_energizer(&mut nbt, &energizer);
        assert_eq!(energizer_state(&nbt), energizer);
        assert_eq!(read_u64(&nbt, "energy"), 683_212_743_470_724);
    }

    #[test]
    fn a_power_port_direction_reads_back() {
        let mut nbt = Compound::new();
        assert_eq!(read_direction(&nbt), IoDirection::Input);
        write_direction(&mut nbt, IoDirection::Output);
        assert_eq!(read_direction(&nbt), IoDirection::Output);
        write_direction(&mut nbt, IoDirection::Input);
        assert_eq!(read_direction(&nbt), IoDirection::Input);
    }

    #[test]
    fn an_empty_compound_is_an_off_empty_energizer() {
        let energizer = energizer_state(&Compound::new());
        assert!(!energizer.active);
        assert_eq!(energizer.energy, 0);
    }

    // -----------------------------------------------------------------------
    // Review 2026-11-21 findings 1-3: one record, one visit, membership on access
    // -----------------------------------------------------------------------

    /// A machine record that counts its deep copies: the unit finding 1 is measured in.
    #[derive(Default)]
    struct Counted;

    static COPIES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

    impl Counted {
        fn copies() -> usize {
            COPIES.load(std::sync::atomic::Ordering::SeqCst)
        }
    }

    impl Clone for Counted {
        fn clone(&self) -> Self {
            COPIES.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Self
        }
    }

    /// Finding (1): `Formations::insert` deep-cloned the whole machine record for every
    /// controller of the machine. A 32³ energizer's shell holds up to 5,768
    /// controller/port blocks, so 0.2.4 kept 5,768 × 5,768 coordinates ≈ 381 MiB. One
    /// machine is one record, shared by every controller that answers for it.
    #[test]
    fn a_machines_formation_is_stored_once_and_shared() {
        COPIES.store(0, std::sync::atomic::Ordering::SeqCst);
        let controllers = [[0, 1, 1], [1, 1, 1], [2, 1, 1], [0, 2, 2]];
        let mut cache: Formations<[i32; 3], Counted> = Formations::new();
        cache.insert(
            controllers,
            &Proven {
                answer: Ok(Arc::new(Counted)),
                level: LevelKey::OVERWORLD,
                min: [0, 0, 0],
                max: [2, 2, 2],
            },
        );
        assert_eq!(
            Counted::copies(),
            0,
            "the machine's record was deep-copied once per controller"
        );

        let first = cache.get(&controllers[0]).expect("the first controller");
        for controller in &controllers[1..] {
            let other = cache
                .get(controller)
                .expect("every controller of the machine has the proof");
            match (&first, &other) {
                (Ok(one), Ok(two)) => assert!(
                    Arc::ptr_eq(one, two),
                    "two controllers of one machine hold two copies of its shape"
                ),
                _ => panic!("the proof must be a formed machine"),
            }
        }
    }

    /// A machine's per-port worker that only counts, so the test measures visits and
    /// never wall time.
    #[derive(Default)]
    struct CountingVisitor {
        visited: usize,
    }

    impl PortVisitor for CountingVisitor {
        fn visit(&mut self, _port: [i32; 3]) {
            self.visited += 1;
        }
    }

    /// Finding (2): every controller walked every port, so a controller/port split
    /// multiplied the work (over 8 million visits per tick on a 32³ shell), and a
    /// switched-off machine still walked its ports. The unit is a (controller, port)
    /// visit: N controllers on one machine cost `ports`, not `N × ports`.
    #[test]
    fn a_machine_visits_its_ports_once_per_tick_however_many_controllers_it_has() {
        let controllers = [[0, 1, 1], [1, 1, 1], [2, 1, 1], [0, 2, 2]];
        let ports = [[2, 1, 1], [0, 0, 1]];
        let master = [0, 1, 1];
        let mut ticks = MachineTicks::new();
        let mut visitor = CountingVisitor::default();

        let visit_every_controller =
            |ticks: &mut MachineTicks, active: bool, visitor: &mut CountingVisitor| {
                controllers
                    .iter()
                    .map(|_| {
                        visit_machine_ports(
                            ticks,
                            LevelKey::OVERWORLD,
                            master,
                            active,
                            &ports,
                            visitor,
                        )
                    })
                    .sum::<u32>()
            };

        // One level tick: every controller of the machine ticks, as the game runs them.
        ticks.begin();
        assert_eq!(
            visit_every_controller(&mut ticks, true, &mut visitor),
            u32::try_from(ports.len()).unwrap(),
            "N controllers must cost O(ports) visits, not O(N x ports)"
        );
        assert_eq!(
            visitor.visited,
            ports.len(),
            "the ports were visited once each"
        );

        // The claim is per tick, not per machine: the next tick visits them again.
        ticks.begin();
        visitor.visited = 0;
        assert_eq!(
            visit_every_controller(&mut ticks, true, &mut visitor),
            u32::try_from(ports.len()).unwrap()
        );

        // A switched-off machine walks nothing at all.
        ticks.begin();
        visitor.visited = 0;
        assert_eq!(
            visit_every_controller(&mut ticks, false, &mut visitor),
            0,
            "an off machine walked its ports"
        );
        assert_eq!(visitor.visited, 0);
    }

    /// A 5×5×5 energizer's shape, as the scan would report it.
    fn five_cube() -> EnergizerShape {
        EnergizerShape {
            min: [0, 0, 0],
            max: [4, 4, 4],
            parts: 98,
            cells: 27,
            interior_volume: 27,
            controllers: vec![[0, 2, 2]],
            ports: vec![[4, 2, 2]],
            charging_ports: Vec::new(),
            status_displays: Vec::new(),
        }
    }

    /// Finding (3): the port answered from its saved controller coordinates plus the
    /// controller's `formed` bit, so a port a smaller rebuild left outside still reached
    /// the machine's buffer. Membership is the current formation.
    #[test]
    fn a_port_the_current_formation_does_not_list_is_not_a_member() {
        let big = five_cube();
        let old_port = [4, 2, 2];
        assert!(in_formation(&big, old_port), "the 5x5x5 lists its port");
        assert!(in_formation(&big, [0, 2, 2]), "and its controller");

        // The same controller, rebuilt into a 3×3×3 with its own port: the old port is
        // outside the new box and belongs to nothing.
        let small = EnergizerShape {
            min: [0, 0, 2],
            max: [2, 2, 4],
            parts: 26,
            cells: 1,
            interior_volume: 1,
            controllers: vec![[0, 2, 2]],
            ports: vec![[2, 2, 2]],
            charging_ports: Vec::new(),
            status_displays: Vec::new(),
        };
        assert_eq!(small.master_controller(), big.master_controller());
        assert!(
            !in_formation(&small, old_port),
            "a port the smaller rebuild left outside must not answer for it"
        );
        assert!(
            in_formation(&small, [2, 2, 2]),
            "the new port is a member of the current machine"
        );
    }

    /// The active (steam) mode keeps its water and steam in the master controller's
    /// compound, so the saved state must carry both tanks: a tick that read them
    /// back as zero would never boil the water the fluid port just inserted.
    #[test]
    fn the_reactor_saved_state_round_trips_its_fluid_tanks() {
        let mut reactor = Reactor::new();
        reactor.liquid = 1_234;
        reactor.gas = 5_678;
        let mut nbt = Compound::new();
        store_reactor(&mut nbt, &reactor);
        let back = reactor_state(&nbt);
        assert_eq!(back.liquid, 1_234, "the water tank is saved");
        assert_eq!(back.gas, 5_678, "the steam tank is saved");
    }

    /// The redstone port's setting is the port block entity's own saved data
    /// (`TurbineSensorSetting.syncDataTo`: sensor, behavior, v1, v2).
    #[test]
    fn a_redstone_ports_setting_round_trips_through_its_compound() {
        let setting = RedstoneSetting::new(
            RedstoneSensor::OutputRotorSpeed,
            RedstoneBehavior::ActiveWhileBetween,
            10,
            20,
        );
        let mut nbt = Compound::new();
        store_redstone_setting(&mut nbt, setting);
        assert_eq!(redstone_setting(&nbt), setting);
        let regulator = RedstoneSetting::new(
            RedstoneSensor::InputFlowRegulator,
            RedstoneBehavior::SetFromSignalLevel,
            0,
            0,
        );
        store_redstone_setting(&mut nbt, regulator);
        assert_eq!(redstone_setting(&nbt), regulator);
    }

    /// The flow regulator's saved rate (`TurbineData`: "maxintake"): absent in
    /// older saves, where the variant's hard limit is the initial value.
    #[test]
    fn the_max_intake_setting_round_trips_and_absent_means_the_variants_limit() {
        let mut nbt = Compound::new();
        assert_eq!(
            turbine_state(&nbt).max_intake_rate,
            None,
            "an old save reads the variant's limit"
        );
        let mut turbine = Turbine::new();
        turbine.max_intake_rate = Some(300);
        store_turbine(&mut nbt, &turbine);
        assert_eq!(turbine_state(&nbt).max_intake_rate, Some(300));
    }

    #[test]
    fn an_empty_compound_is_a_disabled_redstone_sensor() {
        assert_eq!(
            redstone_setting(&Compound::new()),
            RedstoneSetting::disabled()
        );
    }

    #[test]
    fn the_redstone_command_is_operator_only_and_names_its_arguments() {
        let command = Command::op(REDSTONE_USAGE, STATUS_LEVEL);
        assert!(command.usage.starts_with("bigreactors redstone "));
        for argument in ["pos", "sensor", "behavior", "value"] {
            assert!(
                command.usage.contains(&format!("<{argument}:")),
                "the usage names {argument}: {}",
                command.usage
            );
        }
        assert_eq!(command.level, STATUS_LEVEL);
    }
}
