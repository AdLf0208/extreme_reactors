// Pure model of a basic Extreme Reactors reactor (passive cooling).
//
// The numbers are the upstream mod's own: `FINDINGS.md` records the file each
// one was read from, and the reference trajectory the tests pin was produced by
// a second, independent transcription of those formulas.

/// FE produced per unit of radiation (upstream `EnergyConversion`).
pub const ENERGY_PER_RADIATION_UNIT: f64 = 10.0;
/// FE per °C per block of volume (upstream `EnergyConversion`).
pub const ENERGY_PER_CENTIGRADE_PER_UNIT_VOLUME: f64 = 10.0;
/// A cold reactor sits at ambient (upstream `IHeatEntity.AMBIENT_HEAT`).
pub const AMBIENT_HEAT: f64 = 20.0;
/// Upstream `Moderator.AIR`: absorption, heat efficiency, moderation, conductivity.
pub const MODERATOR_AIR: Moderator = Moderator {
    absorption: 0.1,
    heat_efficiency: 0.25,
    moderation: 1.1,
    conductivity: 0.05,
};
/// Upstream `ReactorGameData.registerModerators`: `c:storage_blocks/iron`
/// (0.50, 0.75, 1.40, `CONDUCTIVITY_IRON`).
pub const MODERATOR_IRON_BLOCK: Moderator = Moderator {
    absorption: 0.50,
    heat_efficiency: 0.75,
    moderation: 1.40,
    conductivity: 0.6,
};
/// `c:storage_blocks/gold` (0.52, 0.80, 1.45, `CONDUCTIVITY_GOLD`).
pub const MODERATOR_GOLD_BLOCK: Moderator = Moderator {
    absorption: 0.52,
    heat_efficiency: 0.80,
    moderation: 1.45,
    conductivity: 2.0,
};
/// `c:storage_blocks/diamond` (0.55, 0.85, 1.50, `CONDUCTIVITY_DIAMOND`).
pub const MODERATOR_DIAMOND_BLOCK: Moderator = Moderator {
    absorption: 0.55,
    heat_efficiency: 0.85,
    moderation: 1.50,
    conductivity: 3.0,
};
/// `c:storage_blocks/emerald` (0.55, 0.85, 1.50, `CONDUCTIVITY_EMERALD`).
pub const MODERATOR_EMERALD_BLOCK: Moderator = Moderator {
    absorption: 0.55,
    heat_efficiency: 0.85,
    moderation: 1.50,
    conductivity: 2.5,
};
/// `c:storage_blocks/copper` (0.50, 0.75, 1.40, `CONDUCTIVITY_COPPER`).
pub const MODERATOR_COPPER_BLOCK: Moderator = Moderator {
    absorption: 0.50,
    heat_efficiency: 0.75,
    moderation: 1.40,
    conductivity: 1.0,
};
/// `c:storage_blocks/netherite` (0.55, 0.95, 1.65, `CONDUCTIVITY_DIAMOND`).
pub const MODERATOR_NETHERITE_BLOCK: Moderator = Moderator {
    absorption: 0.55,
    heat_efficiency: 0.95,
    moderation: 1.65,
    conductivity: 3.0,
};
/// `minecraft:ice` (0.33, 0.33, 1.15, `CONDUCTIVITY_WATER`).
pub const MODERATOR_ICE: Moderator = Moderator {
    absorption: 0.33,
    heat_efficiency: 0.33,
    moderation: 1.15,
    conductivity: 0.1,
};
/// `c:glass/colorless` (0.20, 0.25, 1.10, `CONDUCTIVITY_GLASS`).
pub const MODERATOR_GLASS_BLOCK: Moderator = Moderator {
    absorption: 0.20,
    heat_efficiency: 0.25,
    moderation: 1.10,
    conductivity: 0.3,
};
/// Upstream `IHeatEntity.CONDUCTIVITY_IRON`, the reactor→coolant coefficient.
pub const CONDUCTIVITY_IRON: f64 = 0.6;
/// Upstream `REACTOR_HEAT_LOSS_CONDUCTIVITY`, per external surface block.
pub const REACTOR_HEAT_LOSS_CONDUCTIVITY: f64 = 0.001;
/// Passive cooling transfers this share of the heat differential per tick.
pub const PASSIVE_COOLING_TRANSFER_EFFICIENCY: f64 = 0.2;
/// ... and turns it into power at this efficiency.
pub const PASSIVE_COOLING_POWER_EFFICIENCY: f64 = 0.5;
/// The basic variant's energy generation efficiency.
pub const BASIC_GENERATION_EFFICIENCY: f64 = 0.8;
/// The basic variant's buffer per part.
pub const BASIC_PART_ENERGY_CAPACITY: i32 = 10_000;
/// The basic variant's maximum extraction rate (the power tap's throughput).
pub const BASIC_MAX_EXTRACTION_RATE: i32 = 50_000;
/// The reinforced variant's energy generation efficiency
/// (`ReactorVariant.Reinforced`, upstream `ReactorVariant.java:44-57`).
pub const REINFORCED_GENERATION_EFFICIENCY: f64 = 1.0;
/// The reinforced variant's buffer per part (same upstream line).
pub const REINFORCED_PART_ENERGY_CAPACITY: i32 = 30_000;
/// The reinforced variant's maximum extraction rate (same upstream line).
pub const REINFORCED_MAX_EXTRACTION_RATE: i32 = 50_000_000;
/// The basic variant's charging-port rate (`setMaxChargerRate(250)`,
/// `ReactorVariant.java:39` at tag 1.21.1-2.4.27; see the gate log for the
/// jar-tag 2.4.9 discrepancy on the reinforced value).
pub const BASIC_CHARGER_RATE: i32 = 250;
/// The reinforced variant's charging-port rate (same upstream line, 25,000).
pub const REINFORCED_CHARGER_RATE: i32 = 25_000;

/// A reactor variant (`ReactorVariant`): which block set the shell is made
/// of, and the numbers that set fixes.
///
/// Basic is `Builder.create(5)` — at most 5 blocks on a side after the
/// config `min` below. Reinforced is `Builder.create(1000)` ("using 1000
/// here so the config values will win"), so its maxima are the config
/// defaults gated at slice start: `maxReactorSize` 32 and
/// `maxReactorHeight` 48 (`config/Reactor.java:39,46`), i.e. 32×48×32.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReactorVariant {
    Basic,
    Reinforced,
}

impl ReactorVariant {
    /// Buffer FE per part (`getPartEnergyCapacity`).
    #[must_use]
    pub fn part_energy_capacity(self) -> i32 {
        match self {
            Self::Basic => BASIC_PART_ENERGY_CAPACITY,
            Self::Reinforced => REINFORCED_PART_ENERGY_CAPACITY,
        }
    }

    /// Fraction of passive heat turned into FE (`getEnergyGenerationEfficiency`);
    /// it also scales the buffer capacity (`MultiblockReactor.java:834-838`).
    #[must_use]
    pub fn generation_efficiency(self) -> f64 {
        match self {
            Self::Basic => BASIC_GENERATION_EFFICIENCY,
            Self::Reinforced => REINFORCED_GENERATION_EFFICIENCY,
        }
    }

    /// FE per tick one charging port may push into an item
    /// (`getChargerMaxRate`). Upstream defines this on the variant but never
    /// calls it (gate log: the reactor charging port keeps the `IPowerPort`
    /// `MAX_VALUE` default), so applying it here is the recorded defect fix.
    #[must_use]
    pub fn charger_rate(self) -> i32 {
        match self {
            Self::Basic => BASIC_CHARGER_RATE,
            Self::Reinforced => REINFORCED_CHARGER_RATE,
        }
    }

    /// What one charging port may offer an item this tick: the variant rate,
    /// capped by the whole FE the buffer holds (upstream's handler offers
    /// `min(remaining, maxTransfer)` per input slot).
    #[must_use]
    pub fn charge_offer(self, buffer: f64) -> u32 {
        let rate = u32::try_from(self.charger_rate()).unwrap_or(0);
        let held = buffer.max(0.0).floor();
        let held = u32::try_from(held as i64).unwrap_or(u32::MAX);
        rate.min(held)
    }

    /// FE per tick the power tap may extract (`getMaxEnergyExtractionRate`).
    #[must_use]
    pub fn max_extraction_rate(self) -> i32 {
        match self {
            Self::Basic => BASIC_MAX_EXTRACTION_RATE,
            Self::Reinforced => REINFORCED_MAX_EXTRACTION_RATE,
        }
    }

    /// Maximum outer size per axis `[x, y, z]`: `min(config, Builder max)`
    /// (`getMaximumXSize/YSize/ZSize`, `ReactorVariant.java:83-95`).
    #[must_use]
    pub fn max_sizes(self) -> [i32; 3] {
        match self {
            Self::Basic => [5, 5, 5],
            Self::Reinforced => [32, 48, 32],
        }
    }
}
/// Fuel per fuel rod, in mB (4 ingots).
pub const FUEL_CAPACITY_PER_FUEL_ROD: i32 = 4_000;
/// One fuel item is this many mB (`STANDARD_SOLID_REACTANT_AMOUNT`).
pub const FUEL_PER_INGOT: i32 = 1_000;
/// Yellorium's `FuelProperties.DEFAULT`.
pub const FISSION_EVENTS_PER_FUEL_UNIT: f64 = 0.01;
pub const FUEL_UNITS_PER_FISSION_EVENT: f64 = 0.0007;
/// Yellorium's reaction reactivity (`Reaction.STANDARD_REACTIVITY`).
pub const STANDARD_REACTIVITY: f64 = 1.05;
/// Blocks a radiation packet crosses before it stops (`RadiationPacket` ttl).
pub const IRRADIATION_TTL: u8 = 4;

/// One moderator cell's properties.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moderator {
    pub absorption: f64,
    pub heat_efficiency: f64,
    pub moderation: f64,
    pub conductivity: f64,
}

/// The moderator cells a radiation packet crosses, per perpendicular
/// direction, and the fuel-to-reactor heat coefficient they imply.
///
/// Upstream walks four directions from the irradiating rod (ttl 4) and
/// applies each crossed cell's own moderator (`MultiblockReactor`'s
/// `applyModerator`); per fuel rod and direction, the cell *adjacent* to
/// the rod contributes its heat conductivity to the fuel-to-reactor
/// coefficient (`ReactorFuelRodEntity.getHeatTransferRate`). This port
/// aggregates to the tightest rod per direction (recorded deviation), so
/// `cells[direction]` is that rod's crossed sequence and
/// `fuel_to_reactor` is summed over every rod and direction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moderation {
    /// Crossed cells per direction, in walk order (east, west, south, north).
    pub lengths: [u8; 4],
    /// The moderator of the k-th crossed cell of each direction; entries at
    /// or past the length are air and never read.
    pub cells: [[Moderator; 4]; 4],
    /// Sum over rods and perpendicular directions of the adjacent cell's
    /// heat conductivity (`getFuelToReactorHeatTransferCoefficient`).
    pub fuel_to_reactor: f64,
}

impl Moderation {
    /// Air in every crossed cell: the pre-moderator model, kept as the
    /// construction every air-interior reactor already tests against.
    #[must_use]
    pub fn air(lengths: [u8; 4], fuel_rods: u32) -> Self {
        Self {
            lengths,
            cells: [[MODERATOR_AIR; 4]; 4],
            fuel_to_reactor: f64::from(fuel_rods) * 4.0 * MODERATOR_AIR.conductivity,
        }
    }
}

/// Why a reactor shape cannot be simulated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DesignError {
    /// Upstream `multiblock.validation.reactor.too_few_rods`.
    NoControlRods,
    /// A reactor with no fuel rods can only ever make nothing.
    NoFuelRods,
}

impl std::fmt::Display for DesignError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DesignError::NoControlRods => formatter.write_str("no control rods"),
            DesignError::NoFuelRods => formatter.write_str("no fuel rods"),
        }
    }
}

impl std::error::Error for DesignError {}

/// A formed reactor's geometry: what the simulation needs, nothing more.
#[derive(Clone, Debug, PartialEq)]
pub struct Design {
    /// Every part in the multiblock, the shell included (upstream `getPartsCount`).
    pub parts: u32,
    pub fuel_rods: u32,
    pub control_rods: u32,
    /// Blocks strictly inside the shell.
    pub interior_volume: u32,
    /// The moderator cells the radiation crosses, per horizontal direction,
    /// and the fuel-to-reactor coefficient they imply.
    pub moderation: Moderation,
    /// Which block set (and which part capacity / efficiency / extraction)
    /// this reactor's shell is made of.
    pub variant: ReactorVariant,
    reactor_to_coolant: f64,
    heat_loss: f64,
}

impl Design {
    /// A box of `size` (outer lengths) holding `fuel_rods` rods, each with a
    /// control rod above it, and air in every crossed cell.
    ///
    /// # Errors
    /// `NoControlRods` / `NoFuelRods` when the shape cannot react at all.
    pub fn try_new(
        size: [u32; 3],
        parts: u32,
        fuel_rods: u32,
        control_rods: u32,
        air_steps: [u8; 4],
    ) -> Result<Self, DesignError> {
        Self::try_new_moderated(
            size,
            parts,
            fuel_rods,
            control_rods,
            Moderation::air(air_steps, fuel_rods),
        )
    }

    /// Like [`Self::try_new`], with the crossed moderator cells and the
    /// fuel-to-reactor coefficient the shape scan measured. The basic variant.
    ///
    /// # Errors
    /// `NoControlRods` / `NoFuelRods` when the shape cannot react at all.
    pub fn try_new_moderated(
        size: [u32; 3],
        parts: u32,
        fuel_rods: u32,
        control_rods: u32,
        moderation: Moderation,
    ) -> Result<Self, DesignError> {
        Self::try_new_variant(
            size,
            parts,
            fuel_rods,
            control_rods,
            moderation,
            ReactorVariant::Basic,
        )
    }

    /// Like [`Self::try_new_moderated`], for the given variant: its part
    /// capacity, generation efficiency and extraction rate (upstream
    /// `ReactorVariant`) instead of the basic constants.
    ///
    /// # Errors
    /// `NoControlRods` / `NoFuelRods` when the shape cannot react at all.
    pub fn try_new_variant(
        size: [u32; 3],
        parts: u32,
        fuel_rods: u32,
        control_rods: u32,
        moderation: Moderation,
        variant: ReactorVariant,
    ) -> Result<Self, DesignError> {
        if control_rods == 0 {
            return Err(DesignError::NoControlRods);
        }
        if fuel_rods == 0 {
            return Err(DesignError::NoFuelRods);
        }
        let inner = |length: u32| length.saturating_sub(2);
        let (x, y, z) = (inner(size[0]), inner(size[1]), inner(size[2]));
        if x == 0 || y == 0 || z == 0 || parts == 0 {
            return Err(DesignError::NoFuelRods);
        }
        let reactor_to_coolant = CONDUCTIVITY_IRON * f64::from(2 * (x * y + x * z + y * z));
        let heat_loss = REACTOR_HEAT_LOSS_CONDUCTIVITY
            * f64::from(2 * (size[0] * size[1] + size[0] * size[2] + size[1] * size[2]));
        Ok(Self {
            parts,
            fuel_rods,
            control_rods,
            interior_volume: x * y * z,
            moderation,
            variant,
            reactor_to_coolant,
            heat_loss,
        })
    }

    /// Upstream: `partEnergyCapacity × partsCount × (powerMultiplier × efficiency)`.
    #[must_use]
    pub fn energy_capacity(&self) -> i32 {
        let raw = f64::from(self.variant.part_energy_capacity())
            * f64::from(self.parts)
            * self.variant.generation_efficiency();
        raw as i32
    }

    /// Upstream: the variant's `getMaxEnergyExtractionRate` (the power tap's
    /// throughput), `50_000_000` for reinforced.
    #[must_use]
    pub fn max_extraction_rate(&self) -> i32 {
        self.variant.max_extraction_rate()
    }

    /// Upstream: 4 ingots per fuel rod.
    #[must_use]
    pub fn fuel_capacity(&self) -> i32 {
        FUEL_CAPACITY_PER_FUEL_ROD * self.fuel_rods as i32
    }
}

/// What one tick produced.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tick {
    /// FE added to the buffer this tick (before the capacity clamp).
    pub energy_generated: f64,
    /// Fuel converted to waste this tick, in mB.
    pub fuel_used: f64,
}

/// A reactor's saved state: what upstream keeps in the controller's NBT.
#[derive(Clone, Debug, PartialEq)]
pub struct Reactor {
    pub active: bool,
    pub fuel: i32,
    pub waste: i32,
    pub fuel_heat: f64,
    pub reactor_heat: f64,
    /// Stored FE; upstream's buffer holds the fraction too.
    pub energy: f64,
    /// Upstream's `_fertility` (`ReactorLogic`), saved with the machine.
    pub fertility: f64,
    /// Fuel fraction not yet turned into waste (upstream's `_radiationFuelUsage`).
    pub accumulator: f64,
    /// Control-rod insertion, 0 (retracted) to 100 (fully inserted), applied to
    /// every assembly of this reactor (upstream's set-all
    /// `MultiblockReactor.setControlRodsInsertionRatio`).
    pub insertion: i32,
}

impl Default for Reactor {
    fn default() -> Self {
        Self::new()
    }
}

impl Reactor {
    #[must_use]
    pub fn new() -> Self {
        Self {
            active: false,
            fuel: 0,
            waste: 0,
            fuel_heat: 0.0,
            reactor_heat: AMBIENT_HEAT,
            energy: 0.0,
            fertility: 1.0,
            accumulator: 0.0,
            insertion: 0,
        }
    }

    /// Sets control-rod insertion, clamped to 0..=100 (upstream's machine-level
    /// setter clamps with `Mth.clamp`); returns the value now in force.
    pub fn set_insertion(&mut self, percent: i32) -> i32 {
        self.insertion = percent.clamp(0, 100);
        self.insertion
    }

    /// The radiation factor insertion leaves: `(100 - insertion) / 100`
    /// (upstream `ReactorLogic`: 100% insertion is a 100% reduction).
    #[must_use]
    pub fn insertion_factor(&self) -> f64 {
        f64::from(100 - self.insertion.clamp(0, 100)) / 100.0
    }

    /// Adds fuel, bounded by the tank and by what the buffer holds.
    ///
    /// Returns the mB accepted.
    pub fn insert_fuel(&mut self, design: &Design, millibuckets: i32) -> i32 {
        if millibuckets <= 0 {
            return 0;
        }
        let room = (design.fuel_capacity() - self.fuel).max(0);
        let accepted = millibuckets.min(room);
        self.fuel += accepted;
        accepted
    }

    /// Upstream's Solid Access Port: one ingot is 1000 mB.
    pub fn insert_ingots(&mut self, design: &Design, ingots: i32) -> i32 {
        let asked = ingots.max(0) * FUEL_PER_INGOT;
        self.insert_fuel(design, asked) / FUEL_PER_INGOT
    }

    /// How many whole ingots the tank still has room for.
    ///
    /// An ingot is 1,000 mB, so a tank with 500 mB of room takes no ingot: the
    /// port's stack stays in its slot instead of being destroyed by a partial take.
    #[must_use]
    pub fn ingots_that_fit(&self, design: &Design) -> i32 {
        (design.fuel_capacity() - self.fuel).max(0) / FUEL_PER_INGOT
    }

    /// Switches the reactor on or off; returns the new state.
    pub fn toggle(&mut self) -> bool {
        self.active = !self.active;
        self.active
    }

    /// One server tick of the reactor, exactly upstream's `ReactorLogic.update`
    /// order: irradiate, decay, refuel, fuel→reactor heat, reactor→coolant,
    /// passive loss.
    pub fn tick(&mut self, design: &Design) -> Tick {
        let mut out = Tick::default();
        if self.active {
            self.irradiate(design, &mut out);
        }
        self.fertility = (self.fertility - (self.fertility / 20.0).max(0.1)).max(0.0);
        if self.active && self.accumulator >= 1.0 {
            let wanted = self.accumulator as i32;
            let converted = wanted.min(self.fuel);
            if converted > 0 {
                self.fuel -= converted;
                self.waste += converted;
                self.accumulator = (self.accumulator - f64::from(converted)).max(0.0);
            } else {
                self.accumulator = 1.0_f64.min(self.accumulator);
            }
            out.fuel_used = f64::from(converted);
        }
        self.transfer_fuel_heat(design);
        self.generate(design, &mut out);
        self.passive_loss(design);
        out
    }

    /// Upstream `performIrradiationFrom` for one fuel rod in a vertical pile.
    fn irradiate(&mut self, design: &Design, out: &mut Tick) {
        if self.fuel <= 0 {
            return;
        }
        let radiation_penalty = (-15.0 * (-0.0025 * self.fuel_heat).exp()).exp();
        let base_fuel = f64::from(self.fuel) + f64::from(self.waste / 100);
        let raw_intensity = base_fuel * FISSION_EVENTS_PER_FUEL_UNIT;
        let mut scaled = raw_intensity.powf(STANDARD_REACTIVITY);
        let rods = f64::from(design.control_rods);
        scaled = (scaled / rods).powf(STANDARD_REACTIVITY) * rods;
        // Upstream ReactorLogic.java:364-368: the factor scales the scaled
        // intensity AND the raw intensity that drives fuel use, so fuel burn
        // falls with the same factor as the heat-effective radiation.
        let control_rod_factor = self.insertion_factor();
        scaled *= control_rod_factor;
        let raw_for_fuel_use = raw_intensity * control_rod_factor;
        let effective = scaled * (1.0 + (-0.95 * (-10.0 * (-0.0012 * self.fuel_heat).exp()).exp()));
        let hardness = 0.2 + 0.8 * radiation_penalty;
        let fertility_modifier = if self.fertility <= 1.0 {
            1.0
        } else {
            self.fertility.log10() + 1.0
        };
        out.fuel_used = 0.0;
        self.accumulator += FUEL_UNITS_PER_FISSION_EVENT * raw_for_fuel_use / fertility_modifier;

        // The rod's own share, then the moderator cells along the plane.
        self.fuel_heat += ENERGY_PER_RADIATION_UNIT * effective
            / (f64::from(design.fuel_rods) * ENERGY_PER_CENTIGRADE_PER_UNIT_VOLUME);
        let mut environment = 0.0;
        for (steps, cells) in design
            .moderation
            .lengths
            .iter()
            .zip(design.moderation.cells.iter())
        {
            let mut intensity = effective * 0.25;
            let mut hard = hardness;
            for moderator in cells.iter().take(usize::from(*steps).min(4)) {
                let absorbed = intensity * moderator.absorption * (1.0 - hard);
                intensity = (intensity - absorbed).max(0.0);
                hard /= moderator.moderation;
                environment += moderator.heat_efficiency * absorbed * ENERGY_PER_RADIATION_UNIT;
            }
        }
        self.reactor_heat += environment
            / (f64::from(design.interior_volume) * ENERGY_PER_CENTIGRADE_PER_UNIT_VOLUME);
    }

    /// Upstream `transferHeatBetweenFuelAndReactor`.
    fn transfer_fuel_heat(&mut self, design: &Design) {
        let difference = self.fuel_heat - self.reactor_heat;
        if difference <= 0.01 {
            return;
        }
        let energy = difference * design.moderation.fuel_to_reactor;
        let fuel_volume = f64::from(design.fuel_rods) * ENERGY_PER_CENTIGRADE_PER_UNIT_VOLUME;
        let reactor_volume =
            f64::from(design.interior_volume) * ENERGY_PER_CENTIGRADE_PER_UNIT_VOLUME;
        self.fuel_heat = (self.fuel_heat * fuel_volume - energy) / fuel_volume;
        self.reactor_heat = (self.reactor_heat * reactor_volume + energy) / reactor_volume;
    }

    /// Upstream `transferHeatBetweenReactorAndCoolant`, passive mode.
    fn generate(&mut self, design: &Design, out: &mut Tick) {
        let difference = self.reactor_heat - AMBIENT_HEAT;
        if difference <= 0.01 {
            return;
        }
        let energy = difference * design.reactor_to_coolant * PASSIVE_COOLING_TRANSFER_EFFICIENCY;
        let generated =
            energy * PASSIVE_COOLING_POWER_EFFICIENCY * design.variant.generation_efficiency();
        let capacity = f64::from(design.energy_capacity());
        self.energy = (self.energy + generated).min(capacity);
        out.energy_generated = generated;
        let reactor_volume =
            f64::from(design.interior_volume) * ENERGY_PER_CENTIGRADE_PER_UNIT_VOLUME;
        self.reactor_heat = (self.reactor_heat * reactor_volume - energy) / reactor_volume;
    }

    /// Upstream `performPassiveHeatLoss`.
    fn passive_loss(&mut self, design: &Design) {
        let difference = self.reactor_heat - AMBIENT_HEAT;
        if difference <= 0.000_001 {
            return;
        }
        let lost = 1.0_f64.max(difference * design.heat_loss);
        let reactor_volume =
            f64::from(design.interior_volume) * ENERGY_PER_CENTIGRADE_PER_UNIT_VOLUME;
        let energy = (self.reactor_heat * reactor_volume - lost).max(0.0);
        self.reactor_heat = energy / reactor_volume;
    }
}

/// What one cell of a reactor holds, as the glue maps block ids to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Casing,
    /// A shell window (`ReactorPartType.Glass`): an ordinary connected part
    /// like casing for the parts count and capacity, but exterior-only (the
    /// interior admits only moderator blocks upstream) and never a valid
    /// fuel-assembly base (only `Casing` ends an assembly).
    Glass,
    Controller,
    FuelRod,
    ControlRod,
    AccessPort,
    PowerTap,
    /// A shell part that charges FE items in its input slot
    /// (`ReactorPartType.ChargingPortFE`): an ordinary connected part for the
    /// parts count and capacity, exterior-only like glass, and listed among
    /// upstream's attached power taps (`_attachedPowerTaps`).
    ChargingPortFE,
}

/// A formed reactor's block layout, straight from the world scan.
#[derive(Clone, Debug, PartialEq)]
pub struct Shape {
    pub min: [i32; 3],
    pub max: [i32; 3],
    /// Every connected part, the shell and the rods (upstream's `getPartsCount`).
    pub parts: u32,
    pub fuel_rods: u32,
    pub control_rods: u32,
    pub ports: Vec<[i32; 3]>,
    pub taps: Vec<[i32; 3]>,
    /// Every charging port of the shell, whose input slots the master tick
    /// charges from the buffer.
    pub charging_ports: Vec<[i32; 3]>,
    /// Every glass block of the shell (upstream has no list for them, but naming
    /// them is how a test and the status readout can say a panel is present).
    pub glass: Vec<[i32; 3]>,
    /// Every controller of the shell. A reactor may have several (the shell is
    /// made of them as readily as of casing); upstream still simulates the one
    /// assembled machine once, on its master.
    pub controllers: Vec<[i32; 3]>,
    /// How many interior cells hold a solid moderator block.
    pub moderator_cells: u32,
    /// The crossed moderator sequence per direction (tightest rod first) and
    /// the adjacent-cell conductivity sum over every rod.
    pub moderation: Moderation,
    /// The variant whose blocks the shell is made of (upstream
    /// `isPartCompatible` refuses the other variant's parts).
    pub variant: ReactorVariant,
}

impl Shape {
    /// The controller the machine's tick runs on: the lowest coordinate of the box.
    ///
    /// Upstream gives the assembled multiblock exactly one simulation
    /// (`MultiblockReactor.updateServer` runs one `ReactorLogic.update` per
    /// assembled machine), however many controller blocks its shell holds.
    /// Choosing the master by position makes that choice stable across reloads
    /// and makes one scan answer every controller of the machine — the rule
    /// the energizer already runs ([`EnergizerShape::master_controller`]).
    #[must_use]
    pub fn master_controller(&self) -> Option<[i32; 3]> {
        self.controllers.iter().copied().min()
    }

    /// Whether the controller at `pos` owns this machine's one tick: only the
    /// master ticks, every other controller of the same machine runs nothing.
    #[must_use]
    pub fn owns_tick(&self, pos: [i32; 3]) -> bool {
        self.master_controller() == Some(pos)
    }
}

/// Why a shape is not a reactor. The text is what a player is told.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShapeError {
    TooFewParts,
    NotABox,
    HoleInTheShell,
    InsideIsNotEmpty,
    NoController,
    NoControlRods,
    NoFuelRods,
    ControlRodNotOnAFace,
    ControlRodsOnDifferentFaces,
    AssemblyDoesNotEndOnCasing,
    RodWithoutAssembly,
    LooseFuelRod,
}

impl std::fmt::Display for ShapeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            ShapeError::TooFewParts => "too few parts",
            ShapeError::NotABox => {
                "a reactor must be 3 blocks or more on each side, within its variant's maximum"
            }
            ShapeError::HoleInTheShell => "the shell has a hole in it",
            ShapeError::InsideIsNotEmpty => {
                "the inside must be air, fuel rods, control rods or moderator blocks"
            }
            ShapeError::NoController => "a reactor needs a controller",
            ShapeError::NoControlRods => "a reactor needs at least one control rod",
            ShapeError::NoFuelRods => "a reactor needs at least one fuel rod",
            ShapeError::ControlRodNotOnAFace => "a control rod must sit on an outer face",
            ShapeError::ControlRodsOnDifferentFaces => "all control rods must be on the same face",
            ShapeError::AssemblyDoesNotEndOnCasing => "a fuel rod assembly must end on a casing",
            ShapeError::RodWithoutAssembly => "a control rod has no fuel rod under it",
            ShapeError::LooseFuelRod => "every fuel rod must sit under a control rod",
        })
    }
}

impl std::error::Error for ShapeError {}

/// Cells a flood fill may walk before it calls a shape absurd. The basic
/// bound is the historical 1024; a reinforced box can hold at most
/// 32×48×32 parts, so its walk may reach that volume.
const MAX_SHAPE_CELLS: usize = 1024;
/// The least (`minParts`, a 3×3×3 box).
const MIN_SIDE: i32 = 3;

/// Upstream's `isMachineWhole` over a block reader: a flood fill from the
/// controller, then one box, a closed shell, control rods on one face and a
/// fuel-rod column under every one of them. The basic variant.
///
/// # Errors
/// The first check that fails, as `ShapeError`.
pub fn check_shape(
    at: impl Fn([i32; 3]) -> Option<Part>,
    moderator_at: impl Fn([i32; 3]) -> Option<Moderator>,
    origin: [i32; 3],
) -> Result<Shape, ShapeError> {
    check_shape_variant(at, moderator_at, origin, ReactorVariant::Basic)
}

/// Like [`check_shape`], for the given variant: the per-axis maxima are the
/// variant's (`ReactorVariant::max_sizes`, config defaults applied), and the
/// flood-fill cell cap grows with the box the variant allows. The glue's
/// block reader already refuses the other variant's blocks (upstream
/// `isPartCompatible`), so a mixed shell reads as a hole here.
///
/// # Errors
/// The first check that fails, as `ShapeError`.
pub fn check_shape_variant(
    at: impl Fn([i32; 3]) -> Option<Part>,
    moderator_at: impl Fn([i32; 3]) -> Option<Moderator>,
    origin: [i32; 3],
    variant: ReactorVariant,
) -> Result<Shape, ShapeError> {
    let max_side = variant.max_sizes();
    let max_cells = MAX_SHAPE_CELLS.max(
        max_side
            .iter()
            .map(|side| usize::try_from(*side).unwrap_or(usize::MAX))
            .product(),
    );
    let mut cells: Vec<[i32; 3]> = vec![origin];
    let mut seen: std::collections::HashSet<[i32; 3]> = std::collections::HashSet::from([origin]);
    let mut min = origin;
    let mut max = origin;
    let mut index = 0;
    while index < cells.len() {
        let pos = cells[index];
        index += 1;
        for side in 0..6 {
            let next = step(pos, side);
            if seen.contains(&next) || at(next).is_none() {
                continue;
            }
            // Reject the bounds during the walk, not after it: a player-built group
            // of many parts (a wall of controllers) is not a reactor, and letting
            // the fill reach the cell cap first makes every block of that group
            // scan hundreds of cells before the box test says no.
            for axis in 0..3 {
                min[axis] = min[axis].min(next[axis]);
                max[axis] = max[axis].max(next[axis]);
                if max[axis] - min[axis] + 1 > max_side[axis] {
                    return Err(ShapeError::NotABox);
                }
            }
            seen.insert(next);
            cells.push(next);
            if cells.len() > max_cells {
                return Err(ShapeError::TooFewParts);
            }
        }
    }
    if cells.len() < 7 {
        return Err(ShapeError::TooFewParts);
    }
    let size = [
        max[0] - min[0] + 1,
        max[1] - min[1] + 1,
        max[2] - min[2] + 1,
    ];
    if size
        .iter()
        .zip(max_side.iter())
        .any(|(length, limit)| !(MIN_SIDE..=*limit).contains(length))
    {
        return Err(ShapeError::NotABox);
    }

    let mut control_rods = Vec::new();
    let mut fuel_rods = Vec::new();
    let mut ports = Vec::new();
    let mut taps = Vec::new();
    let mut charging_ports = Vec::new();
    let mut glass = Vec::new();
    let mut controllers = Vec::new();
    let mut moderator_cells = 0u32;
    for x in min[0]..=max[0] {
        for y in min[1]..=max[1] {
            for z in min[2]..=max[2] {
                let pos = [x, y, z];
                // Strictly inside on all three axes: air or a rod. Everything
                // else (faces, edges, corners) is the shell and must be a part.
                let inside = x > min[0]
                    && x < max[0]
                    && y > min[1]
                    && y < max[1]
                    && z > min[2]
                    && z < max[2];
                if inside {
                    match at(pos) {
                        None | Some(Part::FuelRod) | Some(Part::ControlRod) => {
                            // A solid moderator block is interior filler, not a
                            // part (upstream isBlockGoodForInterior): count it,
                            // and read its place in the crossed sequences below.
                            if at(pos).is_none() && moderator_at(pos).is_some() {
                                moderator_cells += 1;
                            }
                        }
                        Some(_) => return Err(ShapeError::InsideIsNotEmpty),
                    }
                } else if at(pos).is_none() {
                    return Err(ShapeError::HoleInTheShell);
                }
                match at(pos) {
                    Some(Part::FuelRod) => fuel_rods.push(pos),
                    Some(Part::ControlRod) => control_rods.push(pos),
                    Some(Part::AccessPort) => ports.push(pos),
                    Some(Part::PowerTap) => taps.push(pos),
                    Some(Part::ChargingPortFE) => charging_ports.push(pos),
                    Some(Part::Glass) => glass.push(pos),
                    Some(Part::Controller) => controllers.push(pos),
                    _ => {}
                }
            }
        }
    }
    if controllers.is_empty() {
        return Err(ShapeError::NoController);
    }
    if control_rods.is_empty() {
        return Err(ShapeError::NoControlRods);
    }
    if fuel_rods.is_empty() {
        return Err(ShapeError::NoFuelRods);
    }
    let faces = control_rods
        .iter()
        .map(|pos| shell_face(*pos, min, max).ok_or(ShapeError::ControlRodNotOnAFace))
        .collect::<Result<Vec<_>, ShapeError>>()?;
    let first = faces.first().copied().ok_or(ShapeError::NoControlRods)?;
    if faces.iter().any(|face| *face != first) {
        return Err(ShapeError::ControlRodNotOnAFace);
    }
    if faces.iter().any(|face| *face != first) {
        return Err(ShapeError::ControlRodsOnDifferentFaces);
    }
    let inward = inward_step(first);
    let mut rods_in_assemblies = 0u32;
    for rod in &control_rods {
        let mut cursor = *rod;
        let mut found = 0u32;
        loop {
            cursor = step(cursor, inward);
            match at(cursor) {
                Some(Part::FuelRod) => found += 1,
                Some(Part::Casing) => break,
                _ => return Err(ShapeError::AssemblyDoesNotEndOnCasing),
            }
        }
        if found == 0 {
            return Err(ShapeError::RodWithoutAssembly);
        }
        rods_in_assemblies += found;
    }
    if rods_in_assemblies != fuel_rods.len() as u32 {
        return Err(ShapeError::LooseFuelRod);
    }

    // The crossed moderator sequence per direction comes from the tightest
    // rod (the port's recorded aggregation): walk that rod's cells to the
    // face and read each cell's moderator, air where none is registered —
    // interior air, a fuel rod cell and the shell step all read air in this
    // port's calibrated model. The fuel-to-reactor coefficient sums the
    // adjacent cell's conductivity over every rod and direction, upstream's
    // FuelRodsMap rule.
    const DIRECTIONS: [[i32; 3]; 4] = [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]];
    let at_step = |from: [i32; 3], direction: usize, steps: i32| {
        let delta = DIRECTIONS[direction];
        [
            from[0] + delta[0] * steps,
            from[1] + delta[1] * steps,
            from[2] + delta[2] * steps,
        ]
    };
    let moderator_of = |pos: [i32; 3]| moderator_at(pos).unwrap_or(MODERATOR_AIR);
    let mut moderation = Moderation {
        lengths: [IRRADIATION_TTL; 4],
        cells: [[MODERATOR_AIR; 4]; 4],
        fuel_to_reactor: 0.0,
    };
    let mut tightest = [u8::MAX; 4];
    for rod in &fuel_rods {
        let reach = [
            (max[0] - rod[0]).clamp(0, i32::from(IRRADIATION_TTL)),
            (rod[0] - min[0]).clamp(0, i32::from(IRRADIATION_TTL)),
            (max[2] - rod[2]).clamp(0, i32::from(IRRADIATION_TTL)),
            (rod[2] - min[2]).clamp(0, i32::from(IRRADIATION_TTL)),
        ];
        for direction in 0..4 {
            let steps = reach[direction];
            let adjacent = at_step(*rod, direction, 1);
            moderation.fuel_to_reactor += moderator_of(adjacent).conductivity;
            if (steps as u8) < tightest[direction] {
                tightest[direction] = steps as u8;
                moderation.lengths[direction] = steps as u8;
                let mut sequence = [MODERATOR_AIR; 4];
                for (index, cell) in sequence
                    .iter_mut()
                    .take(usize::try_from(steps).unwrap_or(0).min(4))
                    .enumerate()
                {
                    *cell = moderator_of(at_step(*rod, direction, index as i32 + 1));
                }
                moderation.cells[direction] = sequence;
            }
        }
    }
    Ok(Shape {
        min,
        max,
        parts: cells.len() as u32,
        fuel_rods: fuel_rods.len() as u32,
        control_rods: control_rods.len() as u32,
        ports,
        taps,
        charging_ports,
        glass,
        controllers,
        moderator_cells,
        moderation,
        variant,
    })
}

/// `Direction` 0..6 in `horizon_core`'s order: down, up, north, south, west, east.
fn step(pos: [i32; 3], side: usize) -> [i32; 3] {
    let delta = [
        [0, -1, 0],
        [0, 1, 0],
        [0, 0, -1],
        [0, 0, 1],
        [-1, 0, 0],
        [1, 0, 0],
    ][side];
    [pos[0] + delta[0], pos[1] + delta[1], pos[2] + delta[2]]
}

/// The opposite of a `step` index.
fn inward_step(side: usize) -> usize {
    [1, 0, 3, 2, 5, 4][side]
}

/// The face of the box a shell position sits on, in `step` order, if exactly one.
fn shell_face(pos: [i32; 3], min: [i32; 3], max: [i32; 3]) -> Option<usize> {
    let mut faces = Vec::new();
    if pos[1] == min[1] {
        faces.push(0);
    }
    if pos[1] == max[1] {
        faces.push(1);
    }
    if pos[2] == min[2] {
        faces.push(2);
    }
    if pos[2] == max[2] {
        faces.push(3);
    }
    if pos[0] == min[0] {
        faces.push(4);
    }
    if pos[0] == max[0] {
        faces.push(5);
    }
    if faces.len() == 1 { faces.pop() } else { None }
}

// ---------------------------------------------------------------------------
// The energizer: a storage multiblock (upstream `MultiBlockEnergizer`)
// ---------------------------------------------------------------------------

/// FE held per block of interior volume (upstream `EnergizerVariant`:
/// `WideAmount.MAX_VALUE / (32 - 2)³`, an unsigned 64-bit amount).
pub const CAPACITY_PER_BLOCK: u64 = u64::MAX / 27_000;
/// The energizer's charger rate (upstream `EnergizerVariant.getChargerMaxRate`,
/// identical in 2.4.9 and 2.4.27): it returns
/// `getMaxEnergyExtractionRate().doubleValue()`, and that rate is
/// `WideAmount.MAX_VALUE` — so the energizer charges an item with no finite
/// per-tick cap (the buffer and the item's own receive limit are the only
/// bounds). Upstream never calls the getter (zero callers in 2.4.27; the
/// charging port's own transfer rate is likewise `MAX_VALUE`); the port
/// applies the gate rate as the per-port cap, saturated to `u32` because the
/// item-energy capability moves whole FE in a `u32`.
pub const ENERGIZER_CHARGER_RATE: u32 = u32::MAX;
/// The energizer's largest side (upstream `MULTIBLOCK_MAX_SIZE`).
pub const ENERGIZER_MAX_SIDE: i32 = 32;
/// The fewest shell parts a whole energizer has (upstream `getMinimumPartsCount`).
pub const ENERGIZER_MIN_PARTS: u32 = 26;
/// The most cells a whole 32³ energizer can hold.
const MAX_ENERGIZER_CELLS: usize = 32 * 32 * 32;

/// A power port's direction: what a neighbour may do through it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IoDirection {
    /// A neighbour may push FE in (upstream's default).
    Input,
    /// A neighbour may pull FE out.
    Output,
}

impl IoDirection {
    /// The other direction.
    #[must_use]
    pub fn toggled(self) -> Self {
        match self {
            Self::Input => Self::Output,
            Self::Output => Self::Input,
        }
    }
}

impl std::fmt::Display for IoDirection {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Input => "input",
            Self::Output => "output",
        })
    }
}

/// One cell of an energizer's box, as the glue maps block ids to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnergizerPart {
    /// The shell.
    Casing,
    /// The interior's storage.
    Cell,
    /// The machine.
    Controller,
    /// The FE face.
    PowerPort,
    /// The item charger face (`EnergizerPartType.ChargingPortFE`): a shell
    /// part on the master tick, like the reactor's charging port.
    ChargingPort,
    /// The readout face (`EnergizerPartType.StatusDisplay`): a plain shell
    /// part with no tick, container or capability of its own.
    StatusDisplay,
}

/// Why a box is not an energizer. The text is what a player is told.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnergizerShapeError {
    TooFewParts,
    NotABox,
    HoleInTheShell,
    CellOnTheShell,
    InteriorIsNotEmpty,
    NoController,
}

impl std::fmt::Display for EnergizerShapeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::TooFewParts => "too few parts",
            Self::NotABox => "an energizer must be 3 to 32 blocks on each side",
            Self::HoleInTheShell => "the shell has a hole in it",
            Self::CellOnTheShell => "an energy cell belongs in the interior",
            Self::InteriorIsNotEmpty => "the interior must be filled with energy cells",
            Self::NoController => "an energizer needs a controller",
        })
    }
}

impl std::error::Error for EnergizerShapeError {}

/// A formed energizer's layout, straight from the world scan.
#[derive(Clone, Debug, PartialEq)]
pub struct EnergizerShape {
    pub min: [i32; 3],
    pub max: [i32; 3],
    /// Shell parts: casing, controllers and power ports (cells are not parts).
    pub parts: u32,
    pub cells: u32,
    pub interior_volume: u32,
    pub controllers: Vec<[i32; 3]>,
    pub ports: Vec<[i32; 3]>,
    /// The shell's charging ports, served by the master tick's charge pass.
    pub charging_ports: Vec<[i32; 3]>,
    /// The shell's status displays: plain parts that read the machine.
    pub status_displays: Vec<[i32; 3]>,
}

impl EnergizerShape {
    /// The controller the machine's tick runs on: the lowest coordinate of the box.
    ///
    /// A machine may have several controllers (the shell is made of them as readily
    /// as of casing), and upstream gives the assembled multiblock exactly one master.
    /// Choosing it by position makes that choice stable across reloads and makes one
    /// scan answer every controller of the machine.
    #[must_use]
    pub fn master_controller(&self) -> Option<[i32; 3]> {
        self.controllers.iter().copied().min()
    }

    /// Whether `pos` is a power port of *this* formation.
    ///
    /// A port speaks for the machine only while the machine's current shape contains
    /// it: after a rebuild that leaves it outside, the saved controller coordinates
    /// it remembers are not membership.
    #[must_use]
    pub fn contains_port(&self, pos: [i32; 3]) -> bool {
        self.ports.contains(&pos)
    }

    /// Whether `pos` is a charging port of *this* formation, by the same
    /// membership rule as [`Self::contains_port`].
    #[must_use]
    pub fn contains_charging_port(&self, pos: [i32; 3]) -> bool {
        self.charging_ports.contains(&pos)
    }

    /// Whether `pos` is a status display of *this* formation, by the same
    /// membership rule as [`Self::contains_port`].
    #[must_use]
    pub fn contains_status_display(&self, pos: [i32; 3]) -> bool {
        self.status_displays.contains(&pos)
    }
}

/// A formed energizer's geometry: what the machine needs, nothing more.
#[derive(Clone, Debug, PartialEq)]
pub struct EnergizerDesign {
    pub parts: u32,
    pub cells: u32,
    pub interior_volume: u32,
}

impl EnergizerDesign {
    /// A box of `size` (outer lengths) whose interior is `cells` cells.
    ///
    /// # Errors
    /// `NotABox` outside 3..=32 per side, `TooFewParts` under 26 shell
    /// parts, and `InteriorIsNotEmpty` when the cells do not fill the interior.
    pub fn try_new(size: [u32; 3], parts: u32, cells: u32) -> Result<Self, EnergizerShapeError> {
        if size.iter().any(|side| !(3..=32).contains(side)) {
            return Err(EnergizerShapeError::NotABox);
        }
        if parts < ENERGIZER_MIN_PARTS {
            return Err(EnergizerShapeError::TooFewParts);
        }
        let interior_volume = (size[0] - 2) * (size[1] - 2) * (size[2] - 2);
        if cells != interior_volume {
            return Err(EnergizerShapeError::InteriorIsNotEmpty);
        }
        Ok(Self {
            parts,
            cells,
            interior_volume,
        })
    }

    /// Upstream: `storageCapacityPerBlock × internal volume`.
    #[must_use]
    pub fn capacity(&self) -> u64 {
        CAPACITY_PER_BLOCK.saturating_mul(u64::from(self.interior_volume))
    }
}

/// Upstream's `isMachineWhole` for an energizer: a flood fill over the parts,
/// one box 3..32 on each side, a shell of parts, an interior of cells, and at
/// least one controller.
///
/// # Errors
/// The first check that fails, as `EnergizerShapeError`.
pub fn check_energizer_shape(
    at: impl Fn([i32; 3]) -> Option<EnergizerPart>,
    origin: [i32; 3],
) -> Result<EnergizerShape, EnergizerShapeError> {
    let mut cells: Vec<[i32; 3]> = vec![origin];
    let mut seen: std::collections::HashSet<[i32; 3]> = std::collections::HashSet::from([origin]);
    let mut min = origin;
    let mut max = origin;
    let mut index = 0;
    while index < cells.len() {
        let pos = cells[index];
        index += 1;
        for side in 0..6 {
            let next = step(pos, side);
            if seen.contains(&next) || at(next).is_none() {
                continue;
            }
            // Reject an oversized group during the walk, as the reactor does: a
            // wall of casings must not make every block scan the whole group.
            for axis in 0..3 {
                min[axis] = min[axis].min(next[axis]);
                max[axis] = max[axis].max(next[axis]);
                if max[axis] - min[axis] + 1 > ENERGIZER_MAX_SIDE {
                    return Err(EnergizerShapeError::NotABox);
                }
            }
            seen.insert(next);
            cells.push(next);
            if cells.len() > MAX_ENERGIZER_CELLS {
                return Err(EnergizerShapeError::TooFewParts);
            }
        }
    }
    let size = [
        max[0] - min[0] + 1,
        max[1] - min[1] + 1,
        max[2] - min[2] + 1,
    ];
    if size
        .iter()
        .any(|length| !(3..=ENERGIZER_MAX_SIDE).contains(length))
    {
        return Err(EnergizerShapeError::NotABox);
    }

    let mut parts = 0u32;
    let mut cell_count = 0u32;
    let mut controllers = Vec::new();
    let mut ports = Vec::new();
    let mut charging_ports = Vec::new();
    let mut status_displays = Vec::new();
    for x in min[0]..=max[0] {
        for y in min[1]..=max[1] {
            for z in min[2]..=max[2] {
                let pos = [x, y, z];
                let inside = x > min[0]
                    && x < max[0]
                    && y > min[1]
                    && y < max[1]
                    && z > min[2]
                    && z < max[2];
                let part = at(pos);
                if inside {
                    if part != Some(EnergizerPart::Cell) {
                        return Err(EnergizerShapeError::InteriorIsNotEmpty);
                    }
                    cell_count += 1;
                } else {
                    match part {
                        None => return Err(EnergizerShapeError::HoleInTheShell),
                        Some(EnergizerPart::Cell) => {
                            return Err(EnergizerShapeError::CellOnTheShell);
                        }
                        Some(EnergizerPart::Controller) => {
                            parts += 1;
                            controllers.push(pos);
                        }
                        Some(EnergizerPart::PowerPort) => {
                            parts += 1;
                            ports.push(pos);
                        }
                        Some(EnergizerPart::ChargingPort) => {
                            parts += 1;
                            charging_ports.push(pos);
                        }
                        Some(EnergizerPart::StatusDisplay) => {
                            parts += 1;
                            status_displays.push(pos);
                        }
                        Some(EnergizerPart::Casing) => parts += 1,
                    }
                }
            }
        }
    }
    if parts < ENERGIZER_MIN_PARTS {
        return Err(EnergizerShapeError::TooFewParts);
    }
    if controllers.is_empty() {
        return Err(EnergizerShapeError::NoController);
    }
    Ok(EnergizerShape {
        min,
        max,
        parts,
        cells: cell_count,
        interior_volume: (size[0] - 2) as u32 * (size[1] - 2) as u32 * (size[2] - 2) as u32,
        controllers,
        ports,
        charging_ports,
        status_displays,
    })
}

/// An energizer's saved state: what upstream keeps in the controller's NBT.
#[derive(Clone, Debug, PartialEq)]
pub struct Energizer {
    pub active: bool,
    /// Stored FE; upstream's buffer is an unsigned 64-bit amount.
    pub energy: u64,
}

impl Default for Energizer {
    fn default() -> Self {
        Self::new()
    }
}

impl Energizer {
    #[must_use]
    pub fn new() -> Self {
        Self {
            active: false,
            energy: 0,
        }
    }

    /// Adds FE while the machine is on, bounded by its capacity. Returns what
    /// was accepted.
    pub fn insert(&mut self, design: &EnergizerDesign, amount: u64) -> u64 {
        self.insert_within(design.capacity(), amount)
    }

    /// [`Self::insert`] for a caller that has the controller's saved capacity
    /// rather than a design (the power port's capability).
    pub fn insert_within(&mut self, capacity: u64, amount: u64) -> u64 {
        if !self.active {
            return 0;
        }
        let taken = amount.min(capacity.saturating_sub(self.energy));
        self.energy += taken;
        taken
    }

    /// Takes FE out while the machine is on. Returns what was given.
    pub fn extract(&mut self, _design: &EnergizerDesign, amount: u64) -> u64 {
        self.extract_within(amount)
    }

    /// [`Self::extract`] without a design: taking FE out needs no capacity.
    pub fn extract_within(&mut self, amount: u64) -> u64 {
        if !self.active {
            return 0;
        }
        let given = amount.min(self.energy);
        self.energy -= given;
        given
    }

    /// What one charging port may offer an item this tick: upstream
    /// distributes the stored buffer while the machine is active
    /// (`MultiBlockEnergizer.updateServer`), and the variant's charger rate
    /// ([`ENERGIZER_CHARGER_RATE`], the gate's `WideAmount.MAX_VALUE`)
    /// bounds the offer. An off machine offers nothing, as it takes and
    /// gives nothing.
    #[must_use]
    pub fn charge_offer(&self) -> u32 {
        if !self.active {
            return 0;
        }
        if self.energy > u64::from(ENERGIZER_CHARGER_RATE) {
            ENERGIZER_CHARGER_RATE
        } else {
            self.energy as u32
        }
    }

    /// Switches the energizer on or off; returns the new state.
    pub fn toggle(&mut self) -> bool {
        self.active = !self.active;
        self.active
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The book's first reactor: 3×3×3, one fuel rod in the 1×1×1 interior,
    /// one control rod on the top face.
    fn first_reactor() -> Design {
        Design::try_new([3, 3, 3], 27, 1, 1, [1, 1, 1, 1]).expect("the book's first reactor forms")
    }

    fn run(reactor: &mut Reactor, design: &Design, ticks: u32) {
        for _ in 0..ticks {
            reactor.tick(design);
        }
    }

    type Cells = std::collections::HashMap<[i32; 3], Part>;

    /// The book's first reactor at (0..2)³: casing shell, controller on the west
    /// face, access port east, power tap north, one fuel rod inside, one control
    /// rod on the top face above it.
    fn book_reactor() -> Cells {
        let mut cells = Cells::new();
        for x in 0..=2 {
            for y in 0..=2 {
                for z in 0..=2 {
                    let shell = x == 0 || x == 2 || y == 0 || y == 2 || z == 0 || z == 2;
                    cells.insert([x, y, z], if shell { Part::Casing } else { Part::FuelRod });
                }
            }
        }
        cells.insert([0, 1, 1], Part::Controller);
        cells.insert([2, 1, 1], Part::AccessPort);
        cells.insert([1, 1, 0], Part::PowerTap);
        cells.insert([1, 2, 1], Part::ControlRod);
        cells
    }

    fn shape_of(cells: &Cells) -> Result<Shape, ShapeError> {
        let cells = cells.clone();
        check_shape(move |pos| cells.get(&pos).copied(), |_| None, [0, 1, 1])
    }

    /// 5×5×5 with a 3×3×3 air interior: casing shell, a three-rod column under
    /// the top-face control rod, the controller on the west face.
    fn big_reactor() -> Cells {
        let mut cells = Cells::new();
        for x in 0..=4 {
            for y in 0..=4 {
                for z in 0..=4 {
                    let shell = x == 0 || x == 4 || y == 0 || y == 4 || z == 0 || z == 4;
                    if shell {
                        cells.insert([x, y, z], Part::Casing);
                    }
                }
            }
        }
        cells.insert([0, 2, 2], Part::Controller);
        for y in 1..=3 {
            cells.insert([2, y, 2], Part::FuelRod);
        }
        cells.insert([2, 4, 2], Part::ControlRod);
        cells
    }

    #[test]
    fn the_book_reactor_forms() {
        let cells = book_reactor();
        let shape = shape_of(&cells).expect("the book's first reactor forms");
        assert_eq!(shape.parts, 27, "26 shell blocks and the fuel rod");
        assert_eq!((shape.fuel_rods, shape.control_rods), (1, 1));
        assert_eq!(shape.moderation.lengths, [1, 1, 1, 1]);
        assert_eq!(shape.ports, vec![[2, 1, 1]]);
        assert_eq!(shape.taps, vec![[1, 1, 0]]);
        assert_eq!((shape.min, shape.max), ([0, 0, 0], [2, 2, 2]));
    }

    #[test]
    fn a_controller_on_an_edge_still_finds_the_tap() {
        // The energizer's output port stands against the reactor's controller, so
        // the controller sits on the south-east edge. The box, the tap and the
        // access port must all still be found from there.
        let mut cells = book_reactor();
        cells.insert([0, 1, 1], Part::Casing);
        cells.insert([2, 1, 0], Part::Controller);
        let cells = cells.clone();
        let shape = check_shape(move |pos| cells.get(&pos).copied(), |_| None, [2, 1, 0])
            .expect("an edge controller still forms the reactor");
        assert_eq!(shape.taps, vec![[1, 1, 0]]);
        assert_eq!(shape.ports, vec![[2, 1, 1]]);
        assert_eq!(shape.parts, 27);
    }

    #[test]
    fn a_two_controller_reactor_has_one_master_and_ticks_once() {
        // The book's reactor with a second controller in its shell (the edge at
        // [2, 1, 0]): upstream simulates the assembled machine once, so exactly
        // one of the two controllers owns the tick and the other runs nothing.
        let mut cells = book_reactor();
        cells.insert([2, 1, 0], Part::Controller);
        let shape = shape_of(&cells).expect("a two-controller reactor still forms");
        assert_eq!(
            shape.controllers,
            vec![[0, 1, 1], [2, 1, 0]],
            "both controllers of the shell are named"
        );
        assert_eq!(
            shape.master_controller(),
            Some([0, 1, 1]),
            "the master is the lowest controller coordinate"
        );
        assert!(shape.owns_tick([0, 1, 1]), "the master owns the tick");
        assert!(
            !shape.owns_tick([2, 1, 0]),
            "the second controller must not tick the simulation again"
        );
        assert!(
            !shape.owns_tick([1, 1, 1]),
            "the fuel rod is no controller at all"
        );
        // The single-tick rule end to end: dispatch one tick per controller per
        // level tick through `owns_tick`, and the machine must land on the
        // one-simulation trajectory (126.8 FE/t, 0.028 mB/t), not double it.
        let design = first_reactor();
        let mut reactor = Reactor::new();
        reactor.insert_ingots(&design, 4);
        reactor.toggle();
        for _ in 0..300 {
            for controller in &shape.controllers {
                if shape.owns_tick(*controller) {
                    reactor.tick(&design);
                }
            }
        }
        let before = reactor.energy;
        for _ in 0..100 {
            for controller in &shape.controllers {
                if shape.owns_tick(*controller) {
                    reactor.tick(&design);
                }
            }
        }
        let average = (reactor.energy - before) / 100.0;
        assert!(
            (average - 126.796_188).abs() < 0.05,
            "two controllers averaged {average} FE/t, not one simulation"
        );
        assert_eq!(
            (reactor.fuel, reactor.waste),
            (3_989, 11),
            "two controllers burned one simulation's fuel (0.028 mB/t)"
        );
    }

    #[test]
    fn a_reactor_with_air_inside_forms() {
        // The interior air is not a part, so the box holds 98 shell blocks and
        // three rods: 101 parts, not 125. A 5×5×5 must still form.
        let shape = shape_of(&big_reactor()).expect("a 5x5x5 with an air interior forms");
        assert_eq!(shape.parts, 101);
        assert_eq!(shape.fuel_rods, 3);
        assert_eq!(shape.moderation.lengths, [2, 2, 2, 2]);
        let design =
            Design::try_new([5, 5, 5], 101, 3, 1, shape.moderation.lengths).expect("forms");
        assert_eq!(
            design.energy_capacity(),
            101 * 10_000 * 8 / 10,
            "partEnergyCapacity x parts x 0.8"
        );
    }

    #[test]
    fn a_hole_in_the_shell_is_refused() {
        let mut cells = book_reactor();
        cells.remove(&[0, 1, 0]);
        assert_eq!(shape_of(&cells), Err(ShapeError::HoleInTheShell));
    }

    #[test]
    fn a_box_with_no_fuel_rod_is_refused() {
        let mut cells = book_reactor();
        cells.remove(&[1, 1, 1]);
        assert_eq!(shape_of(&cells), Err(ShapeError::NoFuelRods));
    }

    #[test]
    fn a_group_too_wide_to_be_a_reactor_is_rejected_during_the_walk() {
        // A player-placed wall of controllers: every block of a 20 x 20 plane is a
        // part, so one controller's fill would walk the whole group before the
        // post-walk box test. The span check must refuse it as soon as one axis
        // passes MAX_SIDE, so a group of controllers cannot make each controller
        // scan hundreds of cells every tick.
        let walked = std::cell::Cell::new(0usize);
        let at = |pos: [i32; 3]| {
            walked.set(walked.get() + 1);
            (pos[1] == 0 && (0..20).contains(&pos[0]) && (0..20).contains(&pos[2]))
                .then_some(Part::Casing)
        };
        assert_eq!(
            check_shape(at, |_| None, [0, 0, 0]),
            Err(ShapeError::NotABox)
        );
        let visited = walked.get();
        assert!(
            visited <= 64,
            "walked {visited} cells before rejecting a too-wide group"
        );
    }

    #[test]
    fn a_control_rod_off_the_face_is_refused() {
        let mut cells = big_reactor();
        cells.insert([3, 2, 2], Part::ControlRod);
        assert_eq!(shape_of(&cells), Err(ShapeError::ControlRodNotOnAFace));
    }

    #[test]
    fn a_box_without_a_controller_is_refused() {
        let mut cells = book_reactor();
        cells.insert([0, 1, 1], Part::Casing);
        assert_eq!(shape_of(&cells), Err(ShapeError::NoController));
    }

    #[test]
    fn a_loose_fuel_rod_is_refused() {
        let mut cells = big_reactor();
        cells.insert([1, 2, 2], Part::FuelRod);
        assert_eq!(shape_of(&cells), Err(ShapeError::LooseFuelRod));
    }

    #[test]
    fn a_glass_shell_panel_counts_as_parts_and_keeps_the_casing_capacity() {
        // Gate (evidence/bigreactors/glass/gate-glass.log): ReactorPartType.Glass
        // is an ordinary connected part (Content.java:234-235), and the buffer is
        // sized by getPartsCount() over every connected part
        // (MultiblockReactor.java:834-838), so a glass panel in the shell keeps
        // 27 parts, the 216,000 FE basic capacity and the 126.796188 FE/t steady
        // state predicted before this slice.
        let mut cells = book_reactor();
        for x in 0..=2 {
            cells.insert([x, 1, 2], Part::Glass);
        }
        let shape = shape_of(&cells).expect("a 3x3x3 with a glass side panel forms");
        assert_eq!(shape.parts, 27, "26 shell blocks and the fuel rod");
        assert_eq!(shape.glass, vec![[0, 1, 2], [1, 1, 2], [2, 1, 2]]);
        let design = Design::try_new_variant(
            [3, 3, 3],
            shape.parts,
            shape.fuel_rods,
            shape.control_rods,
            shape.moderation,
            ReactorVariant::Basic,
        )
        .expect("the glass-panelled reactor designs");
        assert_eq!(design.energy_capacity(), 216_000);
        let mut reactor = Reactor::new();
        reactor.insert_ingots(&design, 4);
        reactor.toggle();
        run(&mut reactor, &design, 300);
        let before = reactor.energy;
        run(&mut reactor, &design, 100);
        let average = (reactor.energy - before) / 100.0;
        assert!(
            (average - 126.796_188).abs() < 0.05,
            "glass shell averaged {average} FE/t, not the casing steady state"
        );
        assert_eq!((reactor.fuel, reactor.waste), (3_989, 11));
    }

    #[test]
    fn reinforced_glass_counts_as_parts_and_keeps_the_reinforced_capacity() {
        // The same gate for the reinforced variant: 30,000 x 27 x 1.0 = 810,000
        // FE and the predicted reinforced steady state (158.495235 FE/t).
        let mut cells = book_reactor();
        for x in 0..=2 {
            cells.insert([x, 1, 2], Part::Glass);
        }
        let cells = cells.clone();
        let shape = check_shape_variant(
            move |pos| cells.get(&pos).copied(),
            |_| None,
            [0, 1, 1],
            ReactorVariant::Reinforced,
        )
        .expect("a reinforced 3x3x3 with a glass panel forms");
        assert_eq!(shape.parts, 27);
        assert_eq!(shape.glass.len(), 3);
        let design = Design::try_new_variant(
            [3, 3, 3],
            shape.parts,
            shape.fuel_rods,
            shape.control_rods,
            shape.moderation,
            ReactorVariant::Reinforced,
        )
        .expect("the reinforced glass reactor designs");
        assert_eq!(design.energy_capacity(), 810_000);
        let mut reactor = Reactor::new();
        reactor.insert_ingots(&design, 4);
        reactor.toggle();
        run(&mut reactor, &design, 300);
        let before = reactor.energy;
        run(&mut reactor, &design, 100);
        let average = (reactor.energy - before) / 100.0;
        assert!(
            (average - 158.495_235).abs() < 0.05,
            "reinforced glass averaged {average} FE/t, not the reinforced steady state"
        );
    }

    #[test]
    fn glass_in_the_interior_is_refused() {
        // MultiblockReactor.isBlockGoodForInterior accepts only registered
        // moderator blocks inside; a reactor glass part there is not one.
        let mut cells = big_reactor();
        cells.insert([1, 2, 1], Part::Glass);
        assert_eq!(shape_of(&cells), Err(ShapeError::InsideIsNotEmpty));
    }

    #[test]
    fn the_variant_charger_rates_come_from_the_gate() {
        // ReactorVariant.java (2.4.27, the reactor line): Basic
        // .setMaxChargerRate(250), Reinforced .setMaxChargerRate(25_000).
        // The jar-tag 2.4.9 reinforced value (5_000) is the recorded
        // discrepancy in the gate log this slice does not follow.
        assert_eq!(ReactorVariant::Basic.charger_rate(), 250);
        assert_eq!(ReactorVariant::Reinforced.charger_rate(), 25_000);
        assert_eq!(BASIC_CHARGER_RATE, 250);
        assert_eq!(REINFORCED_CHARGER_RATE, 25_000);
        // The per-tick offer is the variant rate, capped by what the buffer holds.
        assert_eq!(ReactorVariant::Basic.charge_offer(1_000.9), 250);
        assert_eq!(ReactorVariant::Basic.charge_offer(100.9), 100);
        assert_eq!(ReactorVariant::Basic.charge_offer(0.0), 0);
        assert_eq!(ReactorVariant::Reinforced.charge_offer(99_999.0), 25_000);
        assert_eq!(ReactorVariant::Reinforced.charge_offer(-1.0), 0);
    }

    #[test]
    fn a_charging_port_counts_as_a_part_and_keeps_the_casing_capacity() {
        // Gate: ChargingPortFE is an ordinary connected part counted by
        // getPartsCount (and listed among the attached power taps), so a
        // shell block swapped in for the tap keeps 27 parts and the
        // unchanged capacities (216,000 basic / 810,000 reinforced).
        let mut cells = book_reactor();
        cells.insert([1, 1, 0], Part::ChargingPortFE);
        let shape = shape_of(&cells).expect("a 3x3x3 with a charging port forms");
        assert_eq!(shape.parts, 27);
        assert_eq!(shape.charging_ports, vec![[1, 1, 0]]);
        assert!(shape.taps.is_empty());
        let design = Design::try_new_variant(
            [3, 3, 3],
            shape.parts,
            shape.fuel_rods,
            shape.control_rods,
            shape.moderation,
            ReactorVariant::Basic,
        )
        .expect("the charging-port reactor designs");
        assert_eq!(design.energy_capacity(), 216_000);

        let cells = cells.clone();
        let shape = check_shape_variant(
            move |pos| cells.get(&pos).copied(),
            |_| None,
            [0, 1, 1],
            ReactorVariant::Reinforced,
        )
        .expect("a reinforced 3x3x3 with a charging port forms");
        assert_eq!(shape.parts, 27);
        assert_eq!(shape.charging_ports, vec![[1, 1, 0]]);
        let design = Design::try_new_variant(
            [3, 3, 3],
            shape.parts,
            shape.fuel_rods,
            shape.control_rods,
            shape.moderation,
            ReactorVariant::Reinforced,
        )
        .expect("the reinforced charging-port reactor designs");
        assert_eq!(design.energy_capacity(), 810_000);
    }

    #[test]
    fn charging_port_in_the_interior_is_refused() {
        // Exterior-only, as glass: the interior admits only moderator blocks.
        let mut cells = big_reactor();
        cells.insert([1, 2, 1], Part::ChargingPortFE);
        assert_eq!(shape_of(&cells), Err(ShapeError::InsideIsNotEmpty));
    }

    #[test]
    fn charging_port_as_the_fuel_assembly_base_is_refused() {
        // Only a Casing part ends a fuel assembly (validateFuelAssembly).
        let mut cells = book_reactor();
        cells.insert([1, 0, 1], Part::ChargingPortFE);
        assert_eq!(
            shape_of(&cells),
            Err(ShapeError::AssemblyDoesNotEndOnCasing)
        );
    }

    #[test]
    fn glass_as_the_fuel_assembly_base_is_refused() {
        // MultiblockReactor.validateFuelAssembly: only a Casing part ends a fuel
        // assembly (the part type is compared against Casing, glass included in
        // the refusal), so glass under the fuel rod does not form.
        let mut cells = book_reactor();
        cells.insert([1, 0, 1], Part::Glass);
        assert_eq!(
            shape_of(&cells),
            Err(ShapeError::AssemblyDoesNotEndOnCasing)
        );
    }

    #[test]
    fn a_rod_column_that_stops_in_the_air_is_refused() {
        let mut cells = big_reactor();
        cells.remove(&[2, 1, 2]);
        assert_eq!(
            shape_of(&cells),
            Err(ShapeError::AssemblyDoesNotEndOnCasing)
        );
    }

    #[test]
    fn a_new_reactor_is_off_and_cold() {
        let design = first_reactor();
        let reactor = Reactor::new();
        assert!(!reactor.active);
        assert_eq!(reactor.fuel, 0);
        assert_eq!(reactor.waste, 0);
        assert!(reactor.fuel_heat.abs() < f64::EPSILON);
        assert!((reactor.reactor_heat - AMBIENT_HEAT).abs() < f64::EPSILON);
        assert_eq!((reactor.energy as i32), 0);
        assert_eq!(design.energy_capacity(), 216_000);
        assert_eq!(design.fuel_capacity(), 4_000);
    }

    #[test]
    fn the_reinforced_variant_constants_match_the_jar() {
        // ReactorVariant.java:44-57 (Reinforced) vs :33-42 (Basic), with the
        // config defaults gated first: maxReactorSize 32, maxReactorHeight 48
        // (config/Reactor.java:39,46), so Reinforced's Builder.create(1000)
        // resolves to min(32,1000) x min(48,1000) x min(32,1000).
        assert_eq!(ReactorVariant::Basic.part_energy_capacity(), 10_000);
        assert_eq!(ReactorVariant::Basic.generation_efficiency(), 0.8);
        assert_eq!(ReactorVariant::Basic.max_extraction_rate(), 50_000);
        assert_eq!(ReactorVariant::Basic.max_sizes(), [5, 5, 5]);
        assert_eq!(ReactorVariant::Reinforced.part_energy_capacity(), 30_000);
        assert_eq!(ReactorVariant::Reinforced.generation_efficiency(), 1.0);
        assert_eq!(ReactorVariant::Reinforced.max_extraction_rate(), 50_000_000);
        assert_eq!(ReactorVariant::Reinforced.max_sizes(), [32, 48, 32]);
        assert_eq!(
            REINFORCED_PART_ENERGY_CAPACITY,
            ReactorVariant::Reinforced.part_energy_capacity()
        );
        assert_eq!(
            REINFORCED_GENERATION_EFFICIENCY,
            ReactorVariant::Reinforced.generation_efficiency()
        );
        assert_eq!(
            REINFORCED_MAX_EXTRACTION_RATE,
            ReactorVariant::Reinforced.max_extraction_rate()
        );
    }

    #[test]
    fn reinforced_3x3x3_at_4000mb_predicts_the_steady_rate_and_burn() {
        // Independent transcription (predict-reinforced.py, computed before
        // this code): sanity leg reproduces the basic 126.796188 FE/t; the
        // reinforced leg (efficiency 1.0 in generateEnergy, heat trajectory
        // unchanged because the transferred energy is subtracted in full)
        // gives 158.495235 FE/t over ticks 301-400, fuel 3989 / waste 11,
        // heats 426.3003 / 2084.8012, capacity 30000 x 27 x 1.0 = 810000.
        let design = Design::try_new_variant(
            [3, 3, 3],
            27,
            1,
            1,
            Moderation::air([1, 1, 1, 1], 1),
            ReactorVariant::Reinforced,
        )
        .expect("the reinforced book reactor forms");
        assert_eq!(design.variant, ReactorVariant::Reinforced);
        assert_eq!(design.energy_capacity(), 810_000);
        assert_eq!(design.fuel_capacity(), 4_000);
        let mut reactor = Reactor::new();
        reactor.insert_ingots(&design, 4);
        reactor.toggle();
        run(&mut reactor, &design, 300);
        let before = reactor.energy;
        run(&mut reactor, &design, 100);
        let average = (reactor.energy - before) / 100.0;
        assert!(
            (average - 158.495_235).abs() < 0.05,
            "reinforced steady rate {average} FE/t, predicted 158.495235"
        );
        assert_eq!(
            (reactor.fuel, reactor.waste),
            (3_989, 11),
            "reinforced burn after 400 ticks (efficiency does not change fuel use)"
        );
        assert!(
            (reactor.reactor_heat - 426.3003).abs() < 0.05,
            "reactor heat {}, predicted 426.3003",
            reactor.reactor_heat
        );
        assert!(
            (reactor.fuel_heat - 2084.8012).abs() < 0.05,
            "fuel heat {}, predicted 2084.8012",
            reactor.fuel_heat
        );
    }

    #[test]
    fn a_six_wide_shell_forms_only_as_reinforced() {
        // 6x3x3: interior is the x=1..4,y=1,z=1 line; one fuel rod under the
        // top-face control rod, the rest air. Basic caps at 5 (Builder.create(5));
        // Reinforced caps at the config defaults 32/48/32.
        let mut cells = Cells::new();
        for x in 0..=5 {
            for y in 0..=2 {
                for z in 0..=2 {
                    let shell = x == 0 || x == 5 || y == 0 || y == 2 || z == 0 || z == 2;
                    if shell {
                        cells.insert([x, y, z], Part::Casing);
                    }
                }
            }
        }
        cells.insert([0, 1, 1], Part::Controller);
        cells.insert([1, 1, 1], Part::FuelRod);
        cells.insert([1, 2, 1], Part::ControlRod);
        assert_eq!(
            check_shape_variant(
                |pos: [i32; 3]| cells.get(&pos).copied(),
                |_| None,
                [0, 1, 1],
                ReactorVariant::Basic
            ),
            Err(ShapeError::NotABox),
            "basic rejects a 6-wide shell during the walk"
        );
        let shape = check_shape_variant(
            |pos: [i32; 3]| cells.get(&pos).copied(),
            |_| None,
            [0, 1, 1],
            ReactorVariant::Reinforced,
        )
        .expect("reinforced accepts a 6-wide shell (config max 32)");
        assert_eq!(shape.variant, ReactorVariant::Reinforced);
        assert_eq!(shape.parts, 51, "50 shell blocks and the fuel rod");
        assert_eq!((shape.fuel_rods, shape.control_rods), (1, 1));
    }

    #[test]
    fn one_ingot_is_a_thousand_millibuckets_and_the_rod_caps_the_tank() {
        let design = first_reactor();
        let mut reactor = Reactor::new();
        assert_eq!(reactor.insert_ingots(&design, 1), 1);
        assert_eq!(reactor.fuel, 1_000);
        assert_eq!(reactor.insert_ingots(&design, 9), 3, "4 ingots per rod");
        assert_eq!(reactor.fuel, 4_000);
        assert_eq!(reactor.insert_ingots(&design, 1), 0);
        assert_eq!(reactor.insert_ingots(&design, -4), 0);
    }

    #[test]
    fn an_inactive_reactor_burns_no_fuel_and_makes_no_energy() {
        let design = first_reactor();
        let mut reactor = Reactor::new();
        reactor.insert_ingots(&design, 4);
        run(&mut reactor, &design, 100);
        assert_eq!(reactor.fuel, 4_000);
        assert_eq!(reactor.waste, 0);
        assert_eq!((reactor.energy as i32), 0);
    }

    #[test]
    fn a_reactor_with_no_fuel_makes_no_energy() {
        let design = first_reactor();
        let mut reactor = Reactor::new();
        reactor.toggle();
        run(&mut reactor, &design, 100);
        assert_eq!((reactor.energy as i32), 0);
        assert_eq!(reactor.waste, 0);
        assert!((reactor.reactor_heat - AMBIENT_HEAT).abs() < f64::EPSILON);
    }

    #[test]
    fn the_first_tick_makes_half_a_fe() {
        let design = first_reactor();
        let mut reactor = Reactor::new();
        reactor.insert_ingots(&design, 4);
        reactor.toggle();
        let tick = reactor.tick(&design);
        assert!(
            (tick.energy_generated - 0.550_594).abs() < 1e-4,
            "first tick generated {}",
            tick.energy_generated
        );
        assert!((reactor.energy - 0.550_594).abs() < 1e-4);
        assert!((reactor.fuel_heat - 57.634_212).abs() < 1e-3);
        assert!((reactor.reactor_heat - 21.674_137).abs() < 1e-3);
    }

    #[test]
    fn the_reference_trajectory_matches_the_upstream_formulas() {
        let design = first_reactor();
        let mut reactor = Reactor::new();
        reactor.insert_ingots(&design, 4);
        reactor.toggle();
        run(&mut reactor, &design, 40);
        assert!(
            (reactor.energy - 1_557.820_795).abs() < 0.5,
            "40 ticks: {} FE",
            reactor.energy
        );
        assert_eq!((reactor.fuel, reactor.waste), (3_999, 1));
        run(&mut reactor, &design, 60);
        assert!(
            (reactor.energy - 8_026.375_571).abs() < 0.5,
            "100 ticks: {} FE",
            reactor.energy
        );
        assert_eq!((reactor.fuel, reactor.waste), (3_998, 2));
    }

    #[test]
    fn a_steady_reactor_makes_about_127_fe_a_tick() {
        let design = first_reactor();
        let mut reactor = Reactor::new();
        reactor.insert_ingots(&design, 4);
        reactor.toggle();
        run(&mut reactor, &design, 300);
        let before = reactor.energy;
        run(&mut reactor, &design, 100);
        let average = (reactor.energy - before) / 100.0;
        assert!(
            (average - 126.796_188).abs() < 0.05,
            "steady state averaged {average} FE/t"
        );
        assert_eq!(
            (reactor.fuel, reactor.waste),
            (3_989, 11),
            "0.028 mB/t of fuel"
        );
        assert!(
            (reactor.reactor_heat - 426.187_937).abs() < 0.5,
            "reactor heat {}",
            reactor.reactor_heat
        );
    }

    /// A 5x3x5 reactor: one vertical fuel rod at the centre of a 3x1x3
    /// interior, the other eight interior cells a moderator (or air).
    fn moderator_cells() -> (Cells, std::collections::HashMap<[i32; 3], Moderator>) {
        let mut cells = Cells::new();
        for x in 0..=4 {
            for y in 0..=2 {
                for z in 0..=4 {
                    let shell = x == 0 || x == 4 || y == 0 || y == 2 || z == 0 || z == 4;
                    if shell {
                        cells.insert([x, y, z], Part::Casing);
                    }
                }
            }
        }
        cells.insert([0, 1, 2], Part::Controller);
        cells.insert([4, 1, 2], Part::AccessPort);
        cells.insert([2, 1, 0], Part::PowerTap);
        cells.insert([2, 1, 2], Part::FuelRod);
        cells.insert([2, 2, 2], Part::ControlRod);
        let mut moderators = std::collections::HashMap::new();
        for x in 1..=3 {
            for z in 1..=3 {
                if [x, z] != [2, 2] {
                    moderators.insert([x, 1, z], MODERATOR_IRON_BLOCK);
                }
            }
        }
        (cells, moderators)
    }

    #[test]
    fn iron_moderators_in_the_crossed_cells_replace_air() {
        // Upstream ReactorLogic.java:395-411 walks the four perpendicular
        // directions cell by cell; MultiblockReactor.java:422-429 applies the
        // crossed cell's own absorption/moderation/heat-efficiency, and
        // ReactorFuelRodEntity.java:60-97 gives the adjacent cell's
        // conductivity to the fuel->reactor coefficient. The scan must read
        // the moderator per crossed cell: iron first, then the shell step
        // (air in this port's calibrated model), lengths unchanged.
        let (cells, moderators) = moderator_cells();
        let cells = cells.clone();
        let moderators = moderators.clone();
        let shape = check_shape(
            move |pos| cells.get(&pos).copied(),
            move |pos| moderators.get(&pos).copied(),
            [0, 1, 2],
        )
        .expect("a 5x3x5 with iron interior moderators forms");
        assert_eq!(shape.moderation.lengths, [2, 2, 2, 2], "reach to each face");
        for direction in 0..4 {
            assert_eq!(
                shape.moderation.cells[direction][0], MODERATOR_IRON_BLOCK,
                "direction {direction} crosses iron first"
            );
            assert_eq!(
                shape.moderation.cells[direction][1], MODERATOR_AIR,
                "direction {direction} then crosses the shell step as air"
            );
        }
        assert!(
            (shape.moderation.fuel_to_reactor - 2.4).abs() < 1e-9,
            "four iron faces at 0.6 conductivity, not four air faces at 0.05: {}",
            shape.moderation.fuel_to_reactor
        );
        assert_eq!(shape.moderator_cells, 8, "eight interior iron blocks");
        // The same geometry air-only keeps the calibrated air values.
        let (cells, _) = moderator_cells();
        let cells = cells.clone();
        let shape = check_shape(move |pos| cells.get(&pos).copied(), |_| None, [0, 1, 2])
            .expect("the same reactor with an air interior forms");
        assert_eq!(shape.moderator_cells, 0);
        assert!(
            (shape.moderation.fuel_to_reactor - 0.2).abs() < 1e-9,
            "air faces keep the 0.05 conductivity: {}",
            shape.moderation.fuel_to_reactor
        );
        for direction in 0..4 {
            assert_eq!(shape.moderation.cells[direction][0], MODERATOR_AIR);
        }
    }

    #[test]
    fn iron_moderators_predict_the_steady_rate_and_fuel_burn() {
        // Predicted by an independent transcription of the tick with the iron
        // constants (ReactorGameData.java:98) in every crossed cell and the
        // iron conductivity on every fuel-rod face — before this code existed
        // (evidence predict-moderators.out). Not the air rate with a factor:
        // the fuel cools, the hardness penalties ease, and the pressure of
        // absorbed radiation on the environment changes with it.
        let moderation = Moderation {
            lengths: [2, 2, 2, 2],
            cells: [[
                MODERATOR_IRON_BLOCK,
                MODERATOR_AIR,
                MODERATOR_AIR,
                MODERATOR_AIR,
            ]; 4],
            fuel_to_reactor: 2.4,
        };
        let design = Design::try_new_moderated([5, 3, 5], 67, 1, 1, moderation)
            .expect("the moderated 5x3x5 forms");
        let mut reactor = Reactor::new();
        reactor.insert_ingots(&design, 4);
        reactor.toggle();
        run(&mut reactor, &design, 300);
        let before = reactor.energy;
        run(&mut reactor, &design, 100);
        let average = (reactor.energy - before) / 100.0;
        assert!(
            (average - 296.269_006).abs() < 0.05,
            "iron moderators averaged {average} FE/t, not the predicted 296.27"
        );
        assert_eq!(
            (reactor.fuel, reactor.waste),
            (3_989, 11),
            "fuel burn is driven by the raw intensity, unchanged by moderators"
        );
        assert!(
            (reactor.reactor_heat - 217.199).abs() < 1.0,
            "reactor heat {}",
            reactor.reactor_heat
        );
        assert!(
            (reactor.fuel_heat - 403.172).abs() < 1.0,
            "fuel heat {} (iron faces carry the heat away)",
            reactor.fuel_heat
        );
    }

    #[test]
    fn air_in_the_moderator_geometry_predicts_its_own_rate() {
        // The control leg's prediction: the same 5x3x5 geometry, air interior.
        let design =
            Design::try_new([5, 3, 5], 67, 1, 1, [2, 2, 2, 2]).expect("the air 5x3x5 forms");
        let mut reactor = Reactor::new();
        reactor.insert_ingots(&design, 4);
        reactor.toggle();
        run(&mut reactor, &design, 300);
        let before = reactor.energy;
        run(&mut reactor, &design, 100);
        let average = (reactor.energy - before) / 100.0;
        assert!(
            (average - 145.804_304).abs() < 0.05,
            "air in the 5x3x5 averaged {average} FE/t, not the predicted 145.80"
        );
        assert_eq!((reactor.fuel, reactor.waste), (3_989, 11));
        assert!(
            (reactor.reactor_heat - 117.069).abs() < 1.0,
            "reactor heat {}",
            reactor.reactor_heat
        );
        assert!(
            (reactor.fuel_heat - 1_943.424).abs() < 1.0,
            "fuel heat {}",
            reactor.fuel_heat
        );
    }

    #[test]
    fn swapping_air_for_iron_moves_the_rate_to_the_moderator_prediction() {
        // The in-game leg's scenario: run air-only to steady state, then put
        // iron in the crossed cells and measure after re-warmup. Predicted
        // window (ticks 701-800 of the sequence) 295.37 FE/t, fuel 3978/22.
        let air = Design::try_new([5, 3, 5], 67, 1, 1, [2, 2, 2, 2]).expect("the air 5x3x5 forms");
        let moderation = Moderation {
            lengths: [2, 2, 2, 2],
            cells: [[
                MODERATOR_IRON_BLOCK,
                MODERATOR_AIR,
                MODERATOR_AIR,
                MODERATOR_AIR,
            ]; 4],
            fuel_to_reactor: 2.4,
        };
        let iron = Design::try_new_moderated([5, 3, 5], 67, 1, 1, moderation)
            .expect("the iron 5x3x5 forms");
        let mut reactor = Reactor::new();
        reactor.insert_ingots(&air, 4);
        reactor.toggle();
        run(&mut reactor, &air, 400);
        assert_eq!(
            (reactor.fuel, reactor.waste),
            (3_989, 11),
            "the air leg burned its predicted fuel before the swap"
        );
        run(&mut reactor, &iron, 300);
        let before = reactor.energy;
        run(&mut reactor, &iron, 100);
        let average = (reactor.energy - before) / 100.0;
        assert!(
            (average - 295.366_970).abs() < 0.05,
            "after the swap the reactor averaged {average} FE/t, not the predicted 295.37"
        );
        assert_eq!(
            (reactor.fuel, reactor.waste),
            (3_978, 22),
            "800 ticks of burn in total, moderator or not"
        );
        assert!(
            (reactor.reactor_heat - 216.594).abs() < 1.0,
            "reactor heat {}",
            reactor.reactor_heat
        );
        assert!(
            (reactor.fuel_heat - 401.998).abs() < 1.0,
            "fuel heat {}",
            reactor.fuel_heat
        );
    }

    #[test]
    fn insertion_defaults_to_retracted_and_clamps_to_0_100() {
        let mut reactor = Reactor::new();
        assert_eq!(reactor.insertion, 0, "a new reactor's rods are retracted");
        assert!(
            (reactor.insertion_factor() - 1.0).abs() < f64::EPSILON,
            "0% insertion leaves radiation whole"
        );
        assert_eq!(reactor.set_insertion(50), 50);
        assert_eq!(reactor.insertion, 50);
        assert!(
            (reactor.insertion_factor() - 0.5).abs() < f64::EPSILON,
            "50% insertion halves the factor"
        );
        assert_eq!(
            reactor.set_insertion(150),
            100,
            "upstream clamps at the machine"
        );
        assert_eq!(reactor.insertion, 100);
        assert!(
            reactor.insertion_factor().abs() < f64::EPSILON,
            "100% insertion leaves no radiation"
        );
        assert_eq!(reactor.set_insertion(-5), 0);
        assert_eq!(reactor.insertion, 0);
    }

    #[test]
    fn fifty_percent_insertion_predicts_the_steady_rate_and_fuel_burn() {
        // Upstream ReactorLogic.java:364-368 scales BOTH the scaled intensity and
        // the raw intensity (fuel use) by (100-insertion)/100. At 50% the heat
        // penalties ease as the reactor cools, so the steady rate is the pinned
        // 90.29 FE/t — not half of 126.8 — and the burn halves with the raw term.
        let design = first_reactor();
        let mut reactor = Reactor::new();
        reactor.insert_ingots(&design, 4);
        reactor.toggle();
        reactor.set_insertion(50);
        run(&mut reactor, &design, 300);
        let before = reactor.energy;
        run(&mut reactor, &design, 100);
        let average = (reactor.energy - before) / 100.0;
        assert!(
            (average - 90.291_175).abs() < 0.05,
            "50% insertion averaged {average} FE/t, not the predicted 90.29"
        );
        assert_eq!(
            (reactor.fuel, reactor.waste),
            (3_995, 5),
            "50% insertion burns half the raw fuel (5 mB in 400 ticks, not 11)"
        );
        assert!(
            (reactor.reactor_heat - 309.402).abs() < 0.5,
            "reactor heat {}",
            reactor.reactor_heat
        );
        assert!(
            (reactor.fuel_heat - 1_485.53).abs() < 0.5,
            "fuel heat {}",
            reactor.fuel_heat
        );
    }

    #[test]
    fn full_insertion_stops_fuel_use_while_stored_heat_radiates() {
        let design = first_reactor();
        let mut reactor = Reactor::new();
        reactor.insert_ingots(&design, 4);
        reactor.toggle();
        reactor.set_insertion(50);
        run(&mut reactor, &design, 400);
        let (fuel, waste, energy) = (reactor.fuel, reactor.waste, reactor.energy);
        reactor.set_insertion(100);
        run(&mut reactor, &design, 100);
        let after_first = reactor.energy;
        assert_eq!(
            (reactor.fuel, reactor.waste),
            (fuel, waste),
            "100% insertion burns no fuel"
        );
        run(&mut reactor, &design, 100);
        assert_eq!(
            (reactor.fuel, reactor.waste),
            (fuel, waste),
            "100% insertion still burns no fuel after 200 ticks"
        );
        assert!(
            reactor.energy > energy,
            "stored heat kept radiating as FE: {energy} -> {}",
            reactor.energy
        );
        assert!(
            reactor.energy - after_first < 2_000.0,
            "the second hundred ticks made {} FE, not a decaying tail",
            reactor.energy - after_first
        );
        assert!(
            (reactor.energy - 37_505.643).abs() < 1.0,
            "energy after 200 ticks at 100% is {}",
            reactor.energy
        );
        assert!(
            reactor.reactor_heat < 50.0 && reactor.fuel_heat < 150.0,
            "heats fell to reactor {} / fuel {}",
            reactor.reactor_heat,
            reactor.fuel_heat
        );
    }

    #[test]
    fn returning_to_zero_insertion_reproduces_the_reference_rate() {
        let design = first_reactor();
        let mut reactor = Reactor::new();
        reactor.insert_ingots(&design, 4);
        reactor.toggle();
        reactor.set_insertion(50);
        run(&mut reactor, &design, 400);
        reactor.set_insertion(0);
        run(&mut reactor, &design, 200);
        let before = reactor.energy;
        run(&mut reactor, &design, 100);
        let average = (reactor.energy - before) / 100.0;
        assert!(
            (average - 126.750_611).abs() < 0.05,
            "back at 0% insertion averaged {average} FE/t, not the reference rate"
        );
        assert_eq!(
            (reactor.fuel, reactor.waste),
            (3_987, 13),
            "0% insertion burns at the reference rate again"
        );
        assert!(
            (reactor.reactor_heat - 426.171).abs() < 0.5,
            "reactor heat {}",
            reactor.reactor_heat
        );
    }

    #[test]
    fn switching_off_stops_the_fuel_but_stored_heat_still_makes_energy() {
        let design = first_reactor();
        let mut reactor = Reactor::new();
        reactor.insert_ingots(&design, 4);
        reactor.toggle();
        run(&mut reactor, &design, 200);
        let fuel = reactor.fuel;
        let before = reactor.energy;
        reactor.toggle();
        assert!(!reactor.active);
        run(&mut reactor, &design, 20);
        assert_eq!(reactor.fuel, fuel, "an off reactor burns no fuel");
        assert!(
            reactor.energy > before,
            "stored heat kept generating: {} -> {}",
            before,
            reactor.energy
        );
        assert!(reactor.reactor_heat < 426.0, "the heat soaked away");
    }

    #[test]
    fn the_buffer_stops_at_its_capacity() {
        let design = first_reactor();
        let mut reactor = Reactor::new();
        reactor.insert_ingots(&design, 4);
        reactor.toggle();
        run(&mut reactor, &design, 4_000);
        assert_eq!(
            (reactor.energy as i32),
            design.energy_capacity(),
            "the buffer clamps at partEnergyCapacity × parts × efficiency"
        );
    }

    #[test]
    fn a_rod_with_no_moderator_path_makes_less_energy() {
        // Every horizontal cell around the rod is a block entity in upstream:
        // radiation crosses nothing, so only conduction heats the reactor.
        let blocked = Design::try_new([3, 3, 3], 27, 1, 1, [0, 0, 0, 0]).expect("forms");
        let open = first_reactor();
        let mut without = Reactor::new();
        let mut with = Reactor::new();
        without.insert_ingots(&blocked, 4);
        with.insert_ingots(&open, 4);
        without.toggle();
        with.toggle();
        run(&mut without, &blocked, 400);
        run(&mut with, &open, 400);
        assert!(without.fuel_heat > 0.0, "the fuel still heats up");
        assert!(
            without.energy < with.energy,
            "moderated {} FE vs unmoderated {} FE",
            with.energy,
            without.energy
        );
        assert!(
            without.energy > 0.0,
            "conduction alone still makes some power"
        );
    }

    #[test]
    fn a_shape_without_rods_is_refused() {
        assert_eq!(
            Design::try_new([3, 3, 3], 26, 1, 0, [1, 1, 1, 1]),
            Err(DesignError::NoControlRods)
        );
        assert_eq!(
            Design::try_new([3, 3, 3], 26, 0, 1, [1, 1, 1, 1]),
            Err(DesignError::NoFuelRods)
        );
        assert_eq!(
            Design::try_new([2, 3, 3], 18, 1, 1, [1, 1, 1, 1]),
            Err(DesignError::NoFuelRods),
            "a 2-wide box has no interior"
        );
    }

    #[test]
    fn a_bigger_box_makes_more_power_per_rod() {
        let small = first_reactor();
        let big = Design::try_new([5, 5, 5], 99, 1, 1, [2, 2, 2, 2]).expect("forms");
        let mut a = Reactor::new();
        let mut b = Reactor::new();
        a.insert_ingots(&small, 4);
        b.insert_ingots(&big, 4);
        a.toggle();
        b.toggle();
        run(&mut a, &small, 400);
        run(&mut b, &big, 400);
        assert!(
            b.energy > a.energy * 1.05,
            "5x5x5 {} FE vs 3x3x3 {} FE",
            b.energy,
            a.energy
        );
    }

    // -----------------------------------------------------------------------
    // The energizer
    // -----------------------------------------------------------------------

    type ECells = std::collections::HashMap<[i32; 3], EnergizerPart>;

    /// The book's first energizer: a 3×3×3 casing shell, one energy cell in the
    /// 1×1×1 interior, the controller on the west face and the power port east.
    fn book_energizer() -> ECells {
        let mut cells = ECells::new();
        for x in 0..=2 {
            for y in 0..=2 {
                for z in 0..=2 {
                    let shell = x == 0 || x == 2 || y == 0 || y == 2 || z == 0 || z == 2;
                    cells.insert(
                        [x, y, z],
                        if shell {
                            EnergizerPart::Casing
                        } else {
                            EnergizerPart::Cell
                        },
                    );
                }
            }
        }
        cells.insert([0, 1, 1], EnergizerPart::Controller);
        cells.insert([2, 1, 1], EnergizerPart::PowerPort);
        cells
    }

    /// A 5×5×5 with a 3×3×3 interior of 27 cells.
    fn big_energizer() -> ECells {
        let mut cells = ECells::new();
        for x in 0..=4 {
            for y in 0..=4 {
                for z in 0..=4 {
                    let shell = x == 0 || x == 4 || y == 0 || y == 4 || z == 0 || z == 4;
                    cells.insert(
                        [x, y, z],
                        if shell {
                            EnergizerPart::Casing
                        } else {
                            EnergizerPart::Cell
                        },
                    );
                }
            }
        }
        cells.insert([0, 2, 2], EnergizerPart::Controller);
        cells.insert([4, 2, 2], EnergizerPart::PowerPort);
        cells
    }

    fn energizer_shape_of(cells: &ECells) -> Result<EnergizerShape, EnergizerShapeError> {
        let cells = cells.clone();
        check_energizer_shape(move |pos| cells.get(&pos).copied(), [0, 1, 1])
    }

    fn book_design() -> EnergizerDesign {
        EnergizerDesign::try_new([3, 3, 3], 26, 1).expect("the book's first energizer forms")
    }

    #[test]
    fn the_book_energizer_forms() {
        let shape = energizer_shape_of(&book_energizer()).expect("the book's energizer forms");
        assert_eq!(shape.parts, 26, "26 shell blocks, the cell is not a part");
        assert_eq!(shape.cells, 1);
        assert_eq!(shape.interior_volume, 1);
        assert_eq!(shape.controllers, vec![[0, 1, 1]]);
        assert_eq!(shape.ports, vec![[2, 1, 1]]);
        assert_eq!((shape.min, shape.max), ([0, 0, 0], [2, 2, 2]));
        let design = EnergizerDesign::try_new([3, 3, 3], shape.parts, shape.cells)
            .expect("the scanned shape is a design");
        assert_eq!(design.capacity(), CAPACITY_PER_BLOCK);
        assert_eq!(CAPACITY_PER_BLOCK, 683_212_743_470_724);
    }

    #[test]
    fn a_larger_energizer_holds_one_cell_per_interior_block() {
        let shape = energizer_shape_of(&big_energizer()).expect("a 5x5x5 energizer forms");
        assert_eq!(shape.parts, 98, "125 blocks less the 27 cells");
        assert_eq!(shape.cells, 27);
        assert_eq!(shape.interior_volume, 27);
        let design = EnergizerDesign::try_new([5, 5, 5], shape.parts, shape.cells).expect("forms");
        assert_eq!(design.capacity(), CAPACITY_PER_BLOCK * 27);
    }

    #[test]
    fn the_largest_energizer_reaches_the_upstream_capacity() {
        let parts = 32 * 32 * 32 - 30 * 30 * 30;
        let design = EnergizerDesign::try_new([32, 32, 32], parts, 27_000).expect("forms");
        assert_eq!(design.capacity(), CAPACITY_PER_BLOCK * 27_000);
        assert!(
            design.capacity() > 18_000_000_000_000_000_000,
            "a 32x32x32 energizer uses the whole unsigned 64-bit range"
        );
    }

    #[test]
    fn an_energizer_with_air_inside_is_refused() {
        let mut cells = book_energizer();
        cells.remove(&[1, 1, 1]);
        assert_eq!(
            energizer_shape_of(&cells),
            Err(EnergizerShapeError::InteriorIsNotEmpty)
        );
    }

    #[test]
    fn a_cell_on_the_shell_is_refused() {
        let mut cells = book_energizer();
        cells.insert([0, 0, 0], EnergizerPart::Cell);
        assert_eq!(
            energizer_shape_of(&cells),
            Err(EnergizerShapeError::CellOnTheShell)
        );
    }

    #[test]
    fn an_energizer_with_a_hole_in_the_shell_is_refused() {
        let mut cells = book_energizer();
        cells.remove(&[0, 1, 0]);
        assert_eq!(
            energizer_shape_of(&cells),
            Err(EnergizerShapeError::HoleInTheShell)
        );
    }

    #[test]
    fn an_energizer_without_a_controller_is_refused() {
        let mut cells = book_energizer();
        cells.insert([0, 1, 1], EnergizerPart::Casing);
        assert_eq!(
            energizer_shape_of(&cells),
            Err(EnergizerShapeError::NoController)
        );
    }

    #[test]
    fn a_two_wide_box_is_refused() {
        let mut cells = ECells::new();
        for x in 0..=1 {
            for y in 0..=1 {
                for z in 0..=1 {
                    cells.insert([x, y, z], EnergizerPart::Casing);
                }
            }
        }
        assert_eq!(
            energizer_shape_of(&cells),
            Err(EnergizerShapeError::NotABox)
        );
    }

    #[test]
    fn a_group_too_wide_to_be_an_energizer_is_rejected_during_the_walk() {
        // A 40×40 wall of casings: the span check must refuse it once one axis
        // passes 32, not walk the whole 1,600-block group first.
        let walked = std::cell::Cell::new(0usize);
        let at = |pos: [i32; 3]| {
            walked.set(walked.get() + 1);
            (pos[1] == 0 && (0..40).contains(&pos[0]) && (0..40).contains(&pos[2]))
                .then_some(EnergizerPart::Casing)
        };
        assert_eq!(
            check_energizer_shape(at, [0, 0, 0]),
            Err(EnergizerShapeError::NotABox)
        );
        let visited = walked.get();
        assert!(
            visited <= 2_000,
            "read {visited} positions before rejecting a 40x40 wall; the whole \
             wall and its neighbours would be over 4,000"
        );
    }

    #[test]
    fn a_new_energizer_is_off_and_empty() {
        let energizer = Energizer::new();
        assert!(!energizer.active);
        assert_eq!(energizer.energy, 0);
    }

    #[test]
    fn an_off_energizer_takes_and_gives_nothing() {
        let design = book_design();
        let mut energizer = Energizer::new();
        assert_eq!(energizer.insert(&design, 1_000), 0);
        assert_eq!(energizer.energy, 0);
        energizer.energy = 500;
        assert_eq!(energizer.extract(&design, 1_000), 0);
        assert_eq!(energizer.energy, 500);
    }

    #[test]
    fn an_on_energizer_fills_to_its_capacity_and_stops() {
        let design = book_design();
        let mut energizer = Energizer::new();
        energizer.toggle();
        assert_eq!(energizer.insert(&design, u64::MAX), design.capacity());
        assert_eq!(energizer.energy, design.capacity());
        assert_eq!(energizer.insert(&design, 1), 0, "the buffer is full");
    }

    #[test]
    fn an_on_energizer_gives_no_more_than_it_holds() {
        let design = book_design();
        let mut energizer = Energizer::new();
        energizer.toggle();
        energizer.insert(&design, 500);
        assert_eq!(energizer.extract(&design, 1_000), 500);
        assert_eq!(energizer.energy, 0);
        assert_eq!(energizer.extract(&design, 1), 0);
    }

    #[test]
    fn a_zero_amount_changes_nothing() {
        let design = book_design();
        let mut energizer = Energizer::new();
        energizer.toggle();
        assert_eq!(energizer.insert(&design, 0), 0);
        assert_eq!(energizer.extract(&design, 0), 0);
        assert_eq!(energizer.energy, 0);
    }

    /// Gate (energizerport): `EnergizerVariant.getChargerMaxRate()` returns
    /// `WideAmount.MAX_VALUE.doubleValue()` in both 2.4.9 and 2.4.27, so the
    /// energizer's charger rate is uncapped upstream; the port saturates it to
    /// `u32::MAX`. The offer is the buffer held, capped by that rate, and an
    /// inactive machine offers nothing (`updateServer` distributes only while
    /// active).
    #[test]
    fn the_energizer_charger_rate_is_the_gate_max_value() {
        assert_eq!(ENERGIZER_CHARGER_RATE, u32::MAX);
        let mut energizer = Energizer::new();
        energizer.energy = 600_000;
        assert_eq!(
            energizer.charge_offer(),
            0,
            "an off energizer charges nothing"
        );
        energizer.toggle();
        assert_eq!(energizer.charge_offer(), 600_000);
        energizer.energy = u64::from(u32::MAX) + 5;
        assert_eq!(energizer.charge_offer(), u32::MAX);
        energizer.energy = 0;
        assert_eq!(energizer.charge_offer(), 0);
    }

    /// Gate: a charging port is an exterior shell part (`onPartAdded` joins it
    /// to the output ports), so a 3x3x3 with one in place of a casing block
    /// still holds 26 shell parts, one cell, and the unchanged capacity.
    #[test]
    fn an_energizer_with_a_charging_port_in_its_shell_keeps_the_book_capacity() {
        let mut cells = book_energizer();
        cells.insert([1, 2, 1], EnergizerPart::ChargingPort);
        let shape = energizer_shape_of(&cells).expect("the charging-port shell forms");
        assert_eq!(shape.parts, 26, "the charging port counts as a shell part");
        assert_eq!(shape.cells, 1);
        assert_eq!(shape.charging_ports, vec![[1, 2, 1]]);
        assert!(shape.contains_charging_port([1, 2, 1]));
        assert!(!shape.contains_charging_port([2, 1, 1]));
        let design = EnergizerDesign::try_new([3, 3, 3], shape.parts, shape.cells)
            .expect("the scanned shape is a design");
        assert_eq!(design.capacity(), CAPACITY_PER_BLOCK);
    }

    /// Gate: the interior is cells only (`isBlockGoodForInterior`), so a
    /// charging port inside the shell refuses the formation.
    #[test]
    fn a_charging_port_in_the_energizer_interior_is_refused() {
        let mut cells = book_energizer();
        cells.insert([1, 1, 1], EnergizerPart::ChargingPort);
        assert_eq!(
            energizer_shape_of(&cells),
            Err(EnergizerShapeError::InteriorIsNotEmpty)
        );
    }

    /// Gate: the status display is connected exterior shell part
    /// (`isPartCompatible`, a plain `AbstractEnergizerEntity` with no tick),
    /// so a 3x3x3 with one in place of a casing block still holds 26 shell
    /// parts, one cell, and the unchanged capacity.
    #[test]
    fn an_energizer_with_a_status_display_in_its_shell_keeps_the_book_capacity() {
        let mut cells = book_energizer();
        cells.insert([1, 2, 1], EnergizerPart::StatusDisplay);
        let shape = energizer_shape_of(&cells).expect("the status-display shell forms");
        assert_eq!(shape.parts, 26, "the status display counts as a shell part");
        assert_eq!(shape.cells, 1);
        assert_eq!(shape.status_displays, vec![[1, 2, 1]]);
        assert!(shape.contains_status_display([1, 2, 1]));
        assert!(!shape.contains_status_display([2, 1, 1]));
        let design = EnergizerDesign::try_new([3, 3, 3], shape.parts, shape.cells)
            .expect("the scanned shape is a design");
        assert_eq!(design.capacity(), CAPACITY_PER_BLOCK);
    }

    /// Gate: the interior is cells only (`isBlockGoodForInterior`), so a
    /// status display inside the shell refuses the formation.
    #[test]
    fn a_status_display_in_the_energizer_interior_is_refused() {
        let mut cells = book_energizer();
        cells.insert([1, 1, 1], EnergizerPart::StatusDisplay);
        assert_eq!(
            energizer_shape_of(&cells),
            Err(EnergizerShapeError::InteriorIsNotEmpty)
        );
    }

    #[test]
    fn insert_within_uses_the_saved_capacity() {
        let mut energizer = Energizer::new();
        energizer.toggle();
        assert_eq!(energizer.insert_within(100, 150), 100);
        assert_eq!(energizer.energy, 100);
        assert_eq!(energizer.extract_within(30), 30);
        assert_eq!(energizer.energy, 70);
    }

    #[test]
    fn the_power_port_direction_toggles() {
        assert_eq!(IoDirection::Input.toggled(), IoDirection::Output);
        assert_eq!(IoDirection::Output.toggled(), IoDirection::Input);
        assert_eq!(IoDirection::Input.to_string(), "input");
        assert_eq!(IoDirection::Output.to_string(), "output");
    }

    // -----------------------------------------------------------------------
    // Review 2026-11-21: one master per machine, membership on access, part fuel
    // -----------------------------------------------------------------------

    #[test]
    fn a_machine_has_one_master_controller_by_position() {
        let one = energizer_shape_of(&book_energizer()).expect("the book's energizer forms");
        assert_eq!(one.master_controller(), Some([0, 1, 1]));

        // A shell built out of several controllers: the lowest coordinate is the
        // master, whatever order the scan found them in.
        let mut cells = big_energizer();
        cells.insert([0, 0, 0], EnergizerPart::Controller);
        cells.insert([4, 4, 4], EnergizerPart::Controller);
        cells.insert([4, 0, 4], EnergizerPart::Controller);
        let many = energizer_shape_of(&cells).expect("a shell of controllers still forms");
        assert_eq!(many.controllers.len(), 4);
        assert_eq!(
            many.master_controller(),
            Some([0, 0, 0]),
            "the master must be the lowest controller coordinate"
        );
    }

    /// The reviewer's finding (3): a port answered from saved controller
    /// coordinates plus a `formed` bit, so after a machine was rebuilt smaller the
    /// detached port still reached the energy buffer. Membership is the current
    /// formation's port list, and a smaller rebuild does not contain the old port.
    #[test]
    fn a_port_is_a_member_only_of_the_formation_that_contains_it() {
        let big = energizer_shape_of(&big_energizer()).expect("the 5x5x5 forms");
        let old_port = [4, 2, 2];
        assert!(big.contains_port(old_port), "the 5x5x5 has its port");

        // Rebuilt smaller around the same controller: the 3x3x3 corner at the
        // controller (0, 2, 2), with its own port at (2, 2, 2).
        let mut small = ECells::new();
        for x in 0..=2 {
            for y in 0..=2 {
                for z in 2..=4 {
                    small.insert([x, y, z], EnergizerPart::Casing);
                }
            }
        }
        small.insert([0, 2, 2], EnergizerPart::Controller);
        small.insert([1, 1, 3], EnergizerPart::Cell);
        small.insert([2, 2, 2], EnergizerPart::PowerPort);
        let small = check_energizer_shape(move |pos| small.get(&pos).copied(), [0, 2, 2])
            .expect("the smaller rebuild forms");
        assert_eq!(small.master_controller(), big.master_controller());
        assert!(
            !small.contains_port(old_port),
            "a port the smaller rebuild left outside must not answer for it"
        );
        assert!(small.contains_port([2, 2, 2]), "the new port answers");
    }

    /// The reviewer's finding (4): the tank took the whole stack even when only part
    /// of it fit, and the rest was destroyed. A take is whole ingots only.
    #[test]
    fn the_tank_takes_only_the_whole_ingots_it_has_room_for() {
        let design = first_reactor();
        assert_eq!(design.fuel_capacity(), 4_000);
        let mut reactor = Reactor::new();
        assert_eq!(
            reactor.ingots_that_fit(&design),
            4,
            "an empty 3x3x3 takes four ingots"
        );
        reactor.fuel = 3_000;
        assert_eq!(
            reactor.ingots_that_fit(&design),
            1,
            "1,000 mB of room is one ingot"
        );
        reactor.fuel = 3_500;
        assert_eq!(
            reactor.ingots_that_fit(&design),
            0,
            "500 mB is not a whole ingot, so none is taken"
        );
        reactor.fuel = 4_000;
        assert_eq!(
            reactor.ingots_that_fit(&design),
            0,
            "a full tank takes none"
        );
    }
}
