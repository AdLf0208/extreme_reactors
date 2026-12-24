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

/// The water coolant's boiling point in °C (`ReactorGameData.registerCoolantsAndVapors`
/// registers `"water"` with `100.0f`).
pub const COOLANT_WATER_BOILING_POINT: f64 = 100.0;
/// FE needed to vaporize one mB of water (`Coolant.getEnthalpyOfVaporization`, 4.0:
/// "Thermal Expansion converts 1 mB steam into 2 RF of work in a steam turbine, so we
/// assume it's 50% efficient").
pub const COOLANT_WATER_ENTHALPY: f64 = 4.0;
/// FE one mB of steam carries (`FluidsRegistry.registerVapor("steam", 10.0f, ...)`):
/// the turbine's lift torque is steam mB × this.
pub const VAPOR_STEAM_ENERGY_DENSITY: f32 = 10.0;
/// The water coolant tank per part (`ReactorVariant.Reinforced.setPartFluidCapacity(1000)`);
/// the basic variant sets none, so its tank is 0 (its shell has no fluid port either).
pub const REINFORCED_PART_FLUID_CAPACITY: i32 = 1_000;
/// The water/steam tank cap (`setMaxFluidCapacity(200000)`).
pub const REINFORCED_MAX_FLUID_CAPACITY: i32 = 200_000;
/// Fraction of the vaporized liquid that becomes steam
/// (`setVaporGenerationEfficiency(0.85f)`); the basic variant sets none (0.0).
pub const REINFORCED_VAPOR_GENERATION_EFFICIENCY: f64 = 0.85;
/// Water one creative water generator adds to the coolant tank per tick
/// (upstream `ReactorCreativeWaterGenerator.onMultiblockServerTick`:
/// `handler.fill(new FluidStack(Fluids.WATER, 1000), EXECUTE)`).
pub const CREATIVE_WATER_PER_TICK: i32 = 1_000;

/// One of the mod's world fluids: a fluid that exists in the world, with the
/// block and the filled bucket the pin registers beside it.
///
/// The jar registers ten (`Content.Fluids`): the six reactants, the three
/// moderator fluids and steam. `tint` is what its fluid type gives water's
/// textures: `ReactorFluidType.of` prefixes `0xff000000` to the colour
/// (`Reactants.getColour` for the reactants, the literal at each moderator's
/// registration), and steam's plain `FluidType` has none (`Content.java:812`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FluidFamily {
    /// The fluid path under `bigreactors:`.
    pub name: &'static str,
    /// `0xAARRGGBB` tint, or `None` for no tint.
    pub tint: Option<u32>,
}

impl FluidFamily {
    /// The fluid's registry id, `bigreactors:<name>`. The world block has the
    /// same id: the pin derives it from the fluid (`FluidLook::world_block`),
    /// where the jar names its block `<name>_fluid`.
    pub fn fluid_id(self) -> String {
        format!("bigreactors:{}", self.name)
    }

    /// The filled bucket's item id, `<fluid>_bucket` (what `WorldFluid`'s
    /// `bucket` registers); its empty bucket is the crafting remainder.
    pub fn bucket_id(self) -> String {
        format!("bigreactors:{}_bucket", self.name)
    }
}

/// The jar's ten world fluids with their fluid-type tints: the six reactants
/// first, then the three moderator fluids, then steam.
pub const FLUID_FAMILY: [FluidFamily; 10] = [
    FluidFamily {
        name: "yellorium",
        tint: Some(0xFFC6BA54),
    },
    FluidFamily {
        name: "cyanite",
        tint: Some(0xFF5387B7),
    },
    FluidFamily {
        name: "blutonium",
        tint: Some(0xFF17179C),
    },
    FluidFamily {
        name: "magentite",
        tint: Some(0xFFE41DE4),
    },
    FluidFamily {
        name: "verderium",
        tint: Some(0xFF00FF00),
    },
    FluidFamily {
        name: "rossinite",
        tint: Some(0xFFFF0000),
    },
    FluidFamily {
        name: "cryomisi",
        tint: Some(0xFFF5002D),
    },
    FluidFamily {
        name: "tangerium",
        tint: Some(0xFFCF463B),
    },
    FluidFamily {
        name: "redfrigium",
        tint: Some(0xFFFCB3C1),
    },
    FluidFamily {
        name: "steam",
        tint: None,
    },
];

/// The world fluid a `<name>_bucket` item belongs to, if it is one of the
/// mod's buckets.
pub fn fluid_of_bucket(item: &str) -> Option<FluidFamily> {
    let name = item.strip_prefix("bigreactors:")?.strip_suffix("_bucket")?;
    FLUID_FAMILY
        .iter()
        .copied()
        .find(|fluid| fluid.name == name)
}

#[cfg(test)]
mod fluid_family_tests {
    use super::*;

    #[test]
    fn the_ten_world_fluids_are_the_jars_with_their_exact_tints() {
        let names: Vec<&str> = FLUID_FAMILY.iter().map(|fluid| fluid.name).collect();
        assert_eq!(
            names,
            [
                "yellorium",
                "cyanite",
                "blutonium",
                "magentite",
                "verderium",
                "rossinite",
                "cryomisi",
                "tangerium",
                "redfrigium",
                "steam"
            ]
        );
        let tints: Vec<Option<u32>> = FLUID_FAMILY.iter().map(|fluid| fluid.tint).collect();
        assert_eq!(
            tints,
            [
                Some(0xFFC6BA54),
                Some(0xFF5387B7),
                Some(0xFF17179C),
                Some(0xFFE41DE4),
                Some(0xFF00FF00),
                Some(0xFFFF0000),
                Some(0xFFF5002D),
                Some(0xFFCF463B),
                Some(0xFFFCB3C1),
                None
            ]
        );
    }

    #[test]
    fn every_world_fluid_has_its_bucket_and_the_round_trip_holds() {
        for fluid in FLUID_FAMILY {
            let bucket = fluid.bucket_id();
            assert_eq!(bucket, format!("bigreactors:{}_bucket", fluid.name));
            assert_eq!(fluid_of_bucket(&bucket), Some(fluid), "{bucket}");
        }
        let ids: Vec<String> = FLUID_FAMILY.iter().map(|fluid| fluid.fluid_id()).collect();
        assert_eq!(ids[0], "bigreactors:yellorium");
        assert_eq!(ids[9], "bigreactors:steam");
    }

    #[test]
    fn steam_is_untinted_and_every_coloured_fluid_is_opaque() {
        let steam = fluid_of_bucket("bigreactors:steam_bucket").expect("steam");
        assert_eq!(steam.tint, None);
        for fluid in FLUID_FAMILY.iter().filter(|fluid| fluid.name != "steam") {
            let tint = fluid.tint.expect("a reactant or moderator tint");
            assert_eq!(tint >> 24, 0xFF, "{}", fluid.name);
        }
    }

    #[test]
    fn a_foreign_bucket_is_not_one_of_ours() {
        for item in [
            "minecraft:water_bucket",
            "minecraft:bucket",
            "bigreactors:bucket",
            "bigreactors:yellorium",
            "bigreactors:yellorium_bucket_extra",
            "other:yellorium_bucket",
        ] {
            assert_eq!(fluid_of_bucket(item), None, "{item}");
        }
    }
}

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

    /// Tank capacity per part (`getPartFluidCapacity`): the basic variant never
    /// sets one (Java default 0), the reinforced sets 1,000.
    #[must_use]
    pub fn part_fluid_capacity(self) -> i32 {
        match self {
            Self::Basic => 0,
            Self::Reinforced => REINFORCED_PART_FLUID_CAPACITY,
        }
    }

    /// The tank cap (`getMaxFluidCapacity`): 200,000 mB on the reinforced variant.
    #[must_use]
    pub fn max_fluid_capacity(self) -> i32 {
        match self {
            Self::Basic => 0,
            Self::Reinforced => REINFORCED_MAX_FLUID_CAPACITY,
        }
    }

    /// Fraction of vaporized liquid that becomes steam
    /// (`getVaporGenerationEfficiency`): 0.85 on the reinforced variant.
    #[must_use]
    pub fn vapor_generation_efficiency(self) -> f64 {
        match self {
            Self::Basic => 0.0,
            Self::Reinforced => REINFORCED_VAPOR_GENERATION_EFFICIENCY,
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
/// The fluid access port's two tanks (fuel in, waste out), in mB:
/// `ReactorFluidAccessPortEntity.TANK_CAPACITY =
/// 2 * ReactorFuelRodEntity.FUEL_CAPACITY_PER_FUEL_ROD` (8,000, two rods' worth
/// per tank).
pub const FLUID_ACCESS_TANK_CAPACITY: i32 = 2 * FUEL_CAPACITY_PER_FUEL_ROD;

/// One cyanite ingot is 1,000 mB of waste (upstream
/// `STANDARD_SOLID_REACTANT_AMOUNT`: the solid reactant standard).
pub const WASTE_PER_INGOT: i32 = FUEL_PER_INGOT;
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
    /// Whether the shell holds a fluid port: upstream's `OperationalMode.Active`
    /// (`MultiblockReactor.onMachineAssembled`: "if any coolant ports is present
    /// we are in active mode"). Active mode turns heat into steam instead of FE.
    pub active_cooling: bool,
    /// The water/steam tank: `clamp(outerVolume x getPartFluidCapacity(), 0,
    /// getMaxFluidCapacity())` (`resizeFluidContainer`; outerVolume = shell parts).
    pub fluid_capacity: u32,
    /// The variant's `getVaporGenerationEfficiency` (0.85 reinforced).
    pub vapor_efficiency: f64,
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
        Self::try_new_cooled(
            size,
            parts,
            fuel_rods,
            control_rods,
            moderation,
            variant,
            false,
        )
    }

    /// Like [`Self::try_new_variant`], with whether the shell holds a fluid port
    /// (active cooling) decided by the scan.
    ///
    /// # Errors
    /// `NoControlRods` / `NoFuelRods` when the shape cannot react at all.
    pub fn try_new_cooled(
        size: [u32; 3],
        parts: u32,
        fuel_rods: u32,
        control_rods: u32,
        moderation: Moderation,
        variant: ReactorVariant,
        active_cooling: bool,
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
        let raw_capacity = i64::from(parts) * i64::from(variant.part_fluid_capacity());
        let fluid_capacity = raw_capacity
            .clamp(0, i64::from(variant.max_fluid_capacity()))
            .try_into()
            .unwrap_or(0);
        Ok(Self {
            parts,
            fuel_rods,
            control_rods,
            interior_volume: x * y * z,
            moderation,
            variant,
            active_cooling,
            fluid_capacity,
            vapor_efficiency: variant.vapor_generation_efficiency(),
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
    /// Steam put into the gas tank this tick, in mB (active cooling only).
    pub steam_made: f64,
    /// Water taken from the liquid tank this tick, in mB (active cooling only).
    pub liquid_used: f64,
}

/// Upstream's `WasteEjectionSetting`: whether the reactor ejects waste every
/// tick (`Automatic`, the default) or only when forced (`Manual`; the redstone
/// port's `inputEjectWaste` pulse calls `ejectWaste` regardless).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WasteEjection {
    #[default]
    Automatic,
    Manual,
}

impl WasteEjection {
    /// The name upstream saves (`WasteEjectionSetting.name()`).
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Automatic => "Automatic",
            Self::Manual => "Manual",
        }
    }

    /// The setting a name names (case-insensitive, for the command).
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        [Self::Automatic, Self::Manual]
            .into_iter()
            .find(|mode| mode.name().eq_ignore_ascii_case(name))
    }

    /// Whether the refuel cycle ejects waste on its own.
    #[must_use]
    pub const fn is_automatic(self) -> bool {
        matches!(self, Self::Automatic)
    }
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
    /// Water in the liquid tank, in mB (`fluidcontainer` liquid).
    pub liquid: i32,
    /// Steam in the gas tank, in mB (`fluidcontainer` gas).
    pub gas: i32,
    /// Upstream's `wasteeject` setting (`WasteEjectionSetting`, Automatic).
    pub waste_ejection: WasteEjection,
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
            liquid: 0,
            gas: 0,
            waste_ejection: WasteEjection::Automatic,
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

    /// Whole cyanite ingots this tank can hand to an output slot offering
    /// `output_room` ingots of space (`ReactantHelper.ejectReactant` upstream:
    /// nothing below one ingot, nothing into a full slot, nothing beside an
    /// incompatible item — `output_accepts` false).
    #[must_use]
    pub fn waste_ingots(&self, output_room: i32, output_accepts: bool) -> i32 {
        if !output_accepts || output_room <= 0 {
            return 0;
        }
        (self.waste / WASTE_PER_INGOT).min(output_room).max(0)
    }

    /// Ejects `ingots` whole ingots of waste, clamped to what the tank holds;
    /// returns the ingots actually ejected. The sub-ingot remainder stays.
    pub fn eject_waste(&mut self, ingots: i32) -> i32 {
        let ejected = ingots.max(0).min(self.waste / WASTE_PER_INGOT).max(0);
        self.waste -= ejected * WASTE_PER_INGOT;
        ejected
    }

    /// Upstream `ReactantHelper.refuelFluid`: a fluid access port's fuel tank
    /// feeds the reactor's fuel tank, 1 mB of fluid fuel being 1 mB of fuel,
    /// bounded by the reactor tank's room. `available` is what the port holds;
    /// returns the mB the reactor took (the caller drains that from the port).
    pub fn pull_fuel_fluid(&mut self, design: &Design, available: i32) -> i32 {
        if available <= 0 {
            return 0;
        }
        let room = (design.fuel_capacity() - self.fuel).max(0);
        let taken = available.min(room);
        self.fuel += taken;
        taken
    }

    /// Upstream's waste ejection into a fluid access port in output mode
    /// (`ReactantHelper.ejectReactant` with the port's waste tank): the
    /// reactor's waste moves into the tank's `room`, 1 mB of waste being
    /// 1 mB of fluid. Returns the mB moved.
    pub fn emit_waste_fluid(&mut self, room: i32) -> i32 {
        let moved = room.max(0).min(self.waste.max(0));
        self.waste -= moved;
        moved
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
        if design.active_cooling {
            // Upstream `transferHeatBetweenReactorAndCoolant`, active branch: the
            // heat vaporizes coolant instead of making FE.
            self.cool(design, &mut out);
        } else {
            self.generate(design, &mut out);
        }
        self.passive_loss(design);
        out
    }

    /// Water room in the liquid tank of a shared `capacity` pool.
    #[must_use]
    pub fn liquid_room(&self, capacity: u32) -> i32 {
        let total = i64::from(self.liquid.max(0)) + i64::from(self.gas.max(0));
        let room = i64::from(capacity) - total;
        room.clamp(0, i64::from(i32::MAX)) as i32
    }

    /// Steam room in the gas tank of a shared `capacity` pool.
    #[must_use]
    pub fn gas_room(&self, capacity: u32) -> i32 {
        self.liquid_room(capacity)
    }

    /// Puts water in the liquid tank; returns what fits.
    pub fn insert_liquid(&mut self, capacity: u32, amount: i32) -> i32 {
        let taken = amount.max(0).min(self.liquid_room(capacity));
        self.liquid += taken;
        taken
    }

    /// Takes steam out of the gas tank; returns what was there.
    pub fn take_gas(&mut self, amount: i32) -> i32 {
        let taken = amount.max(0).min(self.gas.max(0));
        self.gas -= taken;
        taken
    }

    /// Upstream `ReactorCreativeWaterGenerator.onMultiblockServerTick`: while
    /// the reactor is switched on, every creative water generator in its shell
    /// puts 1,000 mB of water into the coolant tank, bounded by the tank's
    /// shared liquid+gas room. Returns the mB accepted.
    ///
    /// Upstream fills through `getFluidHandler(IoDirection::Input)`, which a
    /// passive reactor does not have (`MultiblockReactor.java:194` returns
    /// empty unless the operational mode is active), so its generator is inert
    /// without a fluid port. This port fills the tank in either mode (recorded
    /// deviation); the active-mode path is the same fill.
    pub fn creative_water_tick(&mut self, design: &Design, generators: usize) -> i32 {
        if !self.active || generators == 0 {
            return 0;
        }
        let per_tick = i32::try_from(generators)
            .unwrap_or(i32::MAX)
            .saturating_mul(CREATIVE_WATER_PER_TICK);
        self.insert_liquid(design.fluid_capacity, per_tick)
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

    /// Upstream `ReactorLogic.transferHeatBetweenReactorAndCoolant` + `FluidContainer.absorbHeat`,
    /// active mode: heat first boils the water (the coolant temperature is capped at the
    /// 100 °C boiling point while any liquid is present), and the absorbed heat vaporizes
    /// water 1:1 into steam at 4 FE/mB, times the variant's 0.85 efficiency.
    fn cool(&mut self, design: &Design, out: &mut Tick) {
        let coolant_temperature = if self.liquid > 0 {
            self.reactor_heat.min(COOLANT_WATER_BOILING_POINT)
        } else {
            self.reactor_heat
        };
        let difference = self.reactor_heat - coolant_temperature;
        if difference <= 0.01 {
            return;
        }
        let mut absorbed = difference * design.reactor_to_coolant;
        if self.liquid > 0 {
            let vapor_room = self.gas_room(design.fluid_capacity);
            let liquid_vaporizable = self.liquid.min(vapor_room);
            let by_energy = (absorbed / COOLANT_WATER_ENTHALPY) as i32;
            let liquid_vaporized = liquid_vaporizable.min(by_energy.max(0));
            let steam_generated = (f64::from(liquid_vaporized) * design.vapor_efficiency) as i32;
            if liquid_vaporized >= 1 {
                self.liquid -= liquid_vaporized;
                self.gas += steam_generated;
                absorbed =
                    (absorbed - f64::from(liquid_vaporized) * COOLANT_WATER_ENTHALPY).max(0.0);
                out.steam_made = f64::from(steam_generated);
                out.liquid_used = f64::from(liquid_vaporized);
            }
        }
        let reactor_volume =
            f64::from(design.interior_volume) * ENERGY_PER_CENTIGRADE_PER_UNIT_VOLUME;
        self.reactor_heat = (self.reactor_heat * reactor_volume - absorbed) / reactor_volume;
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
    /// The active fluid port (`ReactorFluidPortEntity`): its presence is what
    /// puts the reactor in active (steam) mode upstream.
    FluidPort,
    /// The redstone port (`ReactorRedstonePortEntity`): its own sensor setting,
    /// driving the block's redstone answer and the machine from a signal.
    RedstonePort,
    /// The creative water generator (`ReactorCreativeWaterGenerator`): a
    /// reinforced-only shell part that tops the coolant tank up while the
    /// reactor is on.
    CreativeWaterGenerator,
    /// The fluid access port (`ReactorFluidAccessPortEntity`): a shell part
    /// whose own tanks feed the reactor's fuel and receive its waste. The jar
    /// carries the reinforced one only.
    FluidAccessPort,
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
    /// Every active fluid port of the shell: its presence switches the reactor
    /// to active cooling (steam), upstream `OperationalMode.Active`.
    pub fluid_ports: Vec<[i32; 3]>,
    /// Every redstone port of the shell (`ReactorRedstonePortEntity`): each one
    /// keeps its own sensor setting and answers the block's redstone hooks.
    pub redstone_ports: Vec<[i32; 3]>,
    /// Every creative water generator of the shell
    /// (`ReactorCreativeWaterGenerator`): each one tops the coolant tank up
    /// on the master tick while the reactor is on.
    pub creative_water_generators: Vec<[i32; 3]>,
    /// Every fluid access port of the shell (`ReactorFluidAccessPortEntity`):
    /// an input one feeds the reactor's fuel from its tank, an output one
    /// receives the reactor's waste.
    pub fluid_access_ports: Vec<[i32; 3]>,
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

    /// Whether `pos` is a part the machine answers for: a controller or one of
    /// the functional ports whose capability calls reach the master's state.
    #[must_use]
    pub fn in_formation(&self, pos: [i32; 3]) -> bool {
        self.controllers.contains(&pos)
            || self.ports.contains(&pos)
            || self.taps.contains(&pos)
            || self.charging_ports.contains(&pos)
            || self.fluid_ports.contains(&pos)
            || self.redstone_ports.contains(&pos)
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
    let mut fluid_ports = Vec::new();
    let mut redstone_ports = Vec::new();
    let mut creative_water_generators = Vec::new();
    let mut fluid_access_ports = Vec::new();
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
                    Some(Part::FluidPort) => fluid_ports.push(pos),
                    Some(Part::RedstonePort) => redstone_ports.push(pos),
                    Some(Part::CreativeWaterGenerator) => creative_water_generators.push(pos),
                    Some(Part::FluidAccessPort) => fluid_access_ports.push(pos),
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
        fluid_ports,
        redstone_ports,
        creative_water_generators,
        fluid_access_ports,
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

// ---------------------------------------------------------------------------
// The reprocessor (`multiblock/reprocessor/MultiblockReprocessor`)
// ---------------------------------------------------------------------------

/// The machine's fixed box (`MultiblockReprocessor.getMaximumXSize` 3,
/// `getMaximumYSize` 2 + `INTERNAL_HEIGHT` 5, `getMaximumZSize` 3; the minima
/// equal the maxima).
pub const REPROCESSOR_SIZE: [i32; 3] = [3, 7, 3];
/// `MultiblockReprocessor.TICKS`: one operation takes 40 processed ticks.
pub const REPROCESSOR_TICKS: u32 = 40;
/// `MultiblockReprocessor.TICK_ENERGY_COST`: 25 FE a processed tick, 1,000 an
/// operation.
pub const REPROCESSOR_TICK_ENERGY: i32 = 25;
/// `FLUID_CAPACITY = INTERNAL_HEIGHT * FluidHelper.BUCKET_VOLUME`.
pub const REPROCESSOR_FLUID_CAPACITY: u32 = 5_000;
/// `ENERGY_CAPACITY = INTERNAL_HEIGHT * 1000`.
pub const REPROCESSOR_ENERGY_CAPACITY: i32 = 5_000;

/// The eight blocks of the shell (`ReprocessorPartType`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ReprocessorPart {
    Casing,
    Glass,
    Controller,
    WasteInjector,
    FluidInjector,
    OutputPort,
    PowerPort,
    Collector,
}

impl ReprocessorPart {
    /// The parts the machine's state or capabilities are reached through: a
    /// formation scan speaks for all of them, so a capability call is a cache
    /// hit (the shell's plain casing and glass need no answer).
    #[must_use]
    pub fn is_functional(self) -> bool {
        matches!(
            self,
            Self::Controller
                | Self::WasteInjector
                | Self::FluidInjector
                | Self::OutputPort
                | Self::PowerPort
        )
    }
}

/// A formed reprocessor's layout, straight from the world scan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReprocessorShape {
    pub min: [i32; 3],
    pub max: [i32; 3],
    pub controller: [i32; 3],
    pub waste_injector: [i32; 3],
    pub fluid_injector: [i32; 3],
    pub output_port: [i32; 3],
    pub power_port: [i32; 3],
    pub collector: [i32; 3],
    pub glass: u32,
}

impl ReprocessorShape {
    /// The one controller is the machine's state owner, as the reactor's master
    /// is (`master_controller`).
    #[must_use]
    pub fn master_controller(&self) -> [i32; 3] {
        self.controller
    }

    /// The box's size on each axis.
    #[must_use]
    pub fn size(&self) -> [i32; 3] {
        [
            self.max[0] - self.min[0] + 1,
            self.max[1] - self.min[1] + 1,
            self.max[2] - self.min[2] + 1,
        ]
    }

    /// Whether `pos` is a part the machine answers for.
    #[must_use]
    pub fn in_formation(&self, pos: [i32; 3]) -> bool {
        pos == self.controller
            || pos == self.waste_injector
            || pos == self.fluid_injector
            || pos == self.output_port
            || pos == self.power_port
            || pos == self.collector
    }
}

/// Why a shape is not a reprocessor. The text is what a player is told.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReprocessorShapeError {
    NotABox,
    HoleInTheShell,
    InsideIsNotEmpty,
    NoController,
    NoWasteInjector,
    NoFluidInjector,
    NoOutputPort,
    NoPowerPort,
    NoCollector,
    TooManyControllers,
    TooManyWasteInjectors,
    TooManyFluidInjectors,
    TooManyOutputPorts,
    TooManyPowerPorts,
    TooManyCollectors,
    CollectorNotOnTheBottom,
}

impl std::fmt::Display for ReprocessorShapeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::NotABox => "a reprocessor must be 3 x 7 x 3 blocks",
            Self::HoleInTheShell => "the shell has a hole in it",
            Self::InsideIsNotEmpty => "the interior must be air",
            Self::NoController => "a reprocessor needs a controller",
            Self::NoWasteInjector => "a reprocessor needs a waste injector",
            Self::NoFluidInjector => "a reprocessor needs a fluid injector",
            Self::NoOutputPort => "a reprocessor needs an output port",
            Self::NoPowerPort => "a reprocessor needs a power port",
            Self::NoCollector => "a reprocessor needs a collector",
            Self::TooManyControllers => "a reprocessor takes one controller, not several",
            Self::TooManyWasteInjectors => "a reprocessor takes one waste injector, not several",
            Self::TooManyFluidInjectors => "a reprocessor takes one fluid injector, not several",
            Self::TooManyOutputPorts => "a reprocessor takes one output port, not several",
            Self::TooManyPowerPorts => "a reprocessor takes one power port, not several",
            Self::TooManyCollectors => "a reprocessor takes one collector, not several",
            Self::CollectorNotOnTheBottom => {
                "the collector belongs on the reprocessor's bottom face"
            }
        })
    }
}

impl std::error::Error for ReprocessorShapeError {}

/// The reprocessor around `origin`: exactly the jar's fixed box, the shell of
/// parts, an air interior and one each of the six required parts
/// (`MultiblockReprocessor.isMachineWhole`).
///
/// # Errors
/// The first check that fails, as [`ReprocessorShapeError`].
pub fn check_reprocessor_shape(
    at: impl Fn([i32; 3]) -> Option<ReprocessorPart>,
    origin: [i32; 3],
) -> Result<ReprocessorShape, ReprocessorShapeError> {
    if at(origin).is_none() {
        return Err(ReprocessorShapeError::NotABox);
    }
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
            for axis in 0..3 {
                min[axis] = min[axis].min(next[axis]);
                max[axis] = max[axis].max(next[axis]);
                if max[axis] - min[axis] + 1 > REPROCESSOR_SIZE[axis] {
                    return Err(ReprocessorShapeError::NotABox);
                }
            }
            seen.insert(next);
            cells.push(next);
        }
    }
    let size = [
        max[0] - min[0] + 1,
        max[1] - min[1] + 1,
        max[2] - min[2] + 1,
    ];
    if size != REPROCESSOR_SIZE {
        return Err(ReprocessorShapeError::NotABox);
    }

    let mut counts = std::collections::HashMap::<ReprocessorPart, u32>::new();
    let mut found = std::collections::HashMap::<ReprocessorPart, [i32; 3]>::new();
    let mut glass = 0u32;
    for x in min[0]..=max[0] {
        for y in min[1]..=max[1] {
            for z in min[2]..=max[2] {
                let pos = [x, y, z];
                let shell = x == min[0]
                    || x == max[0]
                    || y == min[1]
                    || y == max[1]
                    || z == min[2]
                    || z == max[2];
                match (shell, at(pos)) {
                    (true, Some(part)) => {
                        *counts.entry(part).or_insert(0) += 1;
                        found.insert(part, pos);
                        if part == ReprocessorPart::Glass {
                            glass += 1;
                        }
                    }
                    (true, None) => return Err(ReprocessorShapeError::HoleInTheShell),
                    (false, Some(_)) => return Err(ReprocessorShapeError::InsideIsNotEmpty),
                    (false, None) => {}
                }
            }
        }
    }
    let exactly_one =
        |part: ReprocessorPart, none: ReprocessorShapeError, many: ReprocessorShapeError| {
            match counts.get(&part).copied().unwrap_or(0) {
                0 => Err(none),
                1 => Ok(found[&part]),
                _ => Err(many),
            }
        };
    let controller = exactly_one(
        ReprocessorPart::Controller,
        ReprocessorShapeError::NoController,
        ReprocessorShapeError::TooManyControllers,
    )?;
    let waste_injector = exactly_one(
        ReprocessorPart::WasteInjector,
        ReprocessorShapeError::NoWasteInjector,
        ReprocessorShapeError::TooManyWasteInjectors,
    )?;
    let fluid_injector = exactly_one(
        ReprocessorPart::FluidInjector,
        ReprocessorShapeError::NoFluidInjector,
        ReprocessorShapeError::TooManyFluidInjectors,
    )?;
    let output_port = exactly_one(
        ReprocessorPart::OutputPort,
        ReprocessorShapeError::NoOutputPort,
        ReprocessorShapeError::TooManyOutputPorts,
    )?;
    let power_port = exactly_one(
        ReprocessorPart::PowerPort,
        ReprocessorShapeError::NoPowerPort,
        ReprocessorShapeError::TooManyPowerPorts,
    )?;
    let collector = exactly_one(
        ReprocessorPart::Collector,
        ReprocessorShapeError::NoCollector,
        ReprocessorShapeError::TooManyCollectors,
    )?;
    if collector[1] != min[1] {
        return Err(ReprocessorShapeError::CollectorNotOnTheBottom);
    }
    Ok(ReprocessorShape {
        min,
        max,
        controller,
        waste_injector,
        fluid_injector,
        output_port,
        power_port,
        collector,
        glass,
    })
}

/// One processing row of the jar's `bigreactors:reprocessor` recipe type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReprocessorRecipe {
    pub waste: &'static str,
    pub waste_count: u32,
    pub fluid: &'static str,
    pub fluid_amount: u32,
    pub result: &'static str,
    pub result_count: u32,
}

/// All five rows of the jar's `bigreactors:reprocessor` recipe type
/// (`data/bigreactors/recipe/reprocessor/*.json`): cyanite->blutonium
/// (water), blutonium->ludicrite (cyanite fluid), ludicrite->ridiculite
/// (magentite fluid), ridiculite->inanite (rossinite fluid) and
/// benitoite->insanite (rossinite fluid, 2,000 mB, 16 crystals). Every row is
/// 40 ticks at 25 FE/tick (1,000 FE).
pub const REPROCESSOR_RECIPES: &[ReprocessorRecipe] = &[
    ReprocessorRecipe {
        waste: "bigreactors:cyanite_ingot",
        waste_count: 2,
        fluid: "minecraft:water",
        fluid_amount: 1_000,
        result: "bigreactors:blutonium_ingot",
        result_count: 1,
    },
    ReprocessorRecipe {
        waste: "bigreactors:blutonium_ingot",
        waste_count: 2,
        fluid: "bigreactors:cyanite",
        fluid_amount: 1_000,
        result: "bigreactors:ludicrite_ingot",
        result_count: 1,
    },
    ReprocessorRecipe {
        waste: "bigreactors:ludicrite_ingot",
        waste_count: 2,
        fluid: "bigreactors:magentite",
        fluid_amount: 1_000,
        result: "bigreactors:ridiculite_ingot",
        result_count: 1,
    },
    ReprocessorRecipe {
        waste: "bigreactors:ridiculite_ingot",
        waste_count: 2,
        fluid: "bigreactors:rossinite",
        fluid_amount: 1_000,
        result: "bigreactors:inanite_ingot",
        result_count: 1,
    },
    ReprocessorRecipe {
        waste: "bigreactors:benitoite_crystal",
        waste_count: 16,
        fluid: "bigreactors:rossinite",
        fluid_amount: 2_000,
        result: "bigreactors:insanite_ingot",
        result_count: 1,
    },
];

/// What one processed tick did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReprocessorStep {
    /// Nothing ran: the machine is off, has no matching recipe, no energy or
    /// no room for the product.
    Idle,
    /// A tick was spent: 25 FE left and the operation advanced.
    Processing,
    /// The operation completed on this tick: the glue consumes the ingredients
    /// and stores the result.
    Done(&'static ReprocessorRecipe),
}

/// The machine's state: on/off, its FE buffer, its one input tank and the
/// operation in progress. Upstream keeps the same values on the assembled
/// `MultiblockReprocessor`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reprocessor {
    pub active: bool,
    pub energy: i32,
    pub fluid_id: Option<String>,
    pub fluid_amount: u32,
    pub progress: u32,
}

impl Reprocessor {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The row the inputs match, if any: the waste stack holds enough of the
    /// ingredient and the tank holds enough of its fluid.
    #[must_use]
    pub fn matching_recipe(
        &self,
        waste_item: &str,
        waste_count: u32,
    ) -> Option<&'static ReprocessorRecipe> {
        REPROCESSOR_RECIPES.iter().find(|recipe| {
            recipe.waste == waste_item
                && waste_count >= recipe.waste_count
                && self.fluid_id.as_deref() == Some(recipe.fluid)
                && self.fluid_amount >= recipe.fluid_amount
        })
    }

    /// Whether some row takes this fluid (`isValidIngredient(FluidStack)`).
    #[must_use]
    pub fn accepts_fluid(id: &str) -> bool {
        REPROCESSOR_RECIPES.iter().any(|recipe| recipe.fluid == id)
    }

    /// Puts `amount` of fluid `id` into the tank: what went in. Another fluid
    /// or a fluid no row takes is refused, and the tank caps at
    /// [`REPROCESSOR_FLUID_CAPACITY`].
    pub fn insert_fluid(&mut self, id: &str, amount: u32) -> u32 {
        if amount == 0 || !Self::accepts_fluid(id) {
            return 0;
        }
        if self.fluid_id.as_deref().is_some_and(|held| held != id) {
            return 0;
        }
        let room = REPROCESSOR_FLUID_CAPACITY.saturating_sub(self.fluid_amount);
        let taken = amount.min(room);
        if taken > 0 {
            self.fluid_id = Some(id.to_owned());
            self.fluid_amount += taken;
        }
        taken
    }

    /// Takes the recipe's fluid out on completion.
    fn consume_fluid(&mut self, amount: u32) {
        self.fluid_amount = self.fluid_amount.saturating_sub(amount);
        if self.fluid_amount == 0 {
            self.fluid_id = None;
        }
    }

    /// Puts FE into the buffer: what went in.
    pub fn insert_energy(&mut self, amount: u32) -> u32 {
        let room = (REPROCESSOR_ENERGY_CAPACITY - self.energy).max(0) as u32;
        let taken = amount.min(room);
        self.energy += i32::try_from(taken).unwrap_or(i32::MAX);
        taken
    }

    /// Switches the machine on or off; returns the new state.
    pub fn toggle(&mut self) -> bool {
        self.active = !self.active;
        self.active
    }

    /// One server tick: advance the matched operation while the machine is on,
    /// it has energy and its product has room.
    pub fn tick(&mut self, waste_item: Option<(&str, u32)>, output_room: bool) -> ReprocessorStep {
        if !self.active {
            return ReprocessorStep::Idle;
        }
        let Some(recipe) = waste_item.and_then(|(item, count)| self.matching_recipe(item, count))
        else {
            // Upstream drops the held recipe when its ingredients change.
            self.progress = 0;
            return ReprocessorStep::Idle;
        };
        if self.energy < REPROCESSOR_TICK_ENERGY || !output_room {
            return ReprocessorStep::Idle;
        }
        self.energy -= REPROCESSOR_TICK_ENERGY;
        self.progress += 1;
        if self.progress < REPROCESSOR_TICKS {
            return ReprocessorStep::Processing;
        }
        self.progress = 0;
        self.consume_fluid(recipe.fluid_amount);
        ReprocessorStep::Done(recipe)
    }
}

// The fluidizer (`multiblock/fluidizer/MultiblockFluidizer`)
// ---------------------------------------------------------------------------

/// The smallest fluidizer (`getMinimumXSize`/`YSize`/`ZSize` = 3).
pub const FLUIDIZER_MIN_SIDE: i32 = 3;
/// The largest fluidizer per axis: `config/Fluidizer.java` defaults
/// `maxFluidizerSize`/`maxFluidizerHeight` to 16 (`getMaximumXSize` etc.).
pub const FLUIDIZER_MAX_SIDE: i32 = 16;
/// The least number of parts an assembled machine has
/// (`getMinimumNumberOfPartsForAssembledMachine` 26: a 3x3x3 shell).
pub const FLUIDIZER_MIN_PARTS: u32 = 26;
/// `MultiblockFluidizer.ENERGY_CAPACITY`: 50,000 FE.
pub const FLUIDIZER_ENERGY_CAPACITY: i32 = 50_000;
/// The buffer's `maxReceive` (`new WideEnergyBuffer(..., 1000)`): the most one
/// insert call moves.
pub const FLUIDIZER_ENERGY_RECEIVE: i32 = 1_000;
/// `onMachineAssembled`: the output tank holds `internal volume x 4000` mB.
pub const FLUIDIZER_TANK_PER_BLOCK: u32 = 4_000;
/// `config/Fluidizer.energyPerRecipeTick` default 25 FE.
pub const FLUIDIZER_TICK_ENERGY: i32 = 25;
/// `IFluidizerRecipe.Type.Solid.getTicks()`: 40.
pub const FLUIDIZER_SOLID_TICKS: u32 = 40;
/// `IFluidizerRecipe.Type.SolidMixing/FluidMixing.getTicks()`: 80.
pub const FLUIDIZER_MIXING_TICKS: u32 = 80;
/// `FluidizerFluidInjectorEntity.MAX_CAPACITY`: 8,000 mB per injector.
pub const FLUIDIZER_INJECTOR_CAPACITY: u32 = 8_000;

/// The seven blocks of the shell (`FluidizerPartType`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FluidizerPart {
    Casing,
    Glass,
    Controller,
    SolidInjector,
    FluidInjector,
    OutputPort,
    PowerPort,
}

impl FluidizerPart {
    /// The parts the machine's state or capabilities are reached through.
    #[must_use]
    pub fn is_functional(self) -> bool {
        matches!(
            self,
            Self::Controller
                | Self::SolidInjector
                | Self::FluidInjector
                | Self::OutputPort
                | Self::PowerPort
        )
    }
}

/// Which recipe holder the shell's injectors select
/// (`MultiblockFluidizer.onMachineAssembled`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FluidizerInjectors {
    /// No valid arrangement (an unformed machine).
    None,
    /// One solid injector: the solid rows.
    Solid,
    /// Two solid injectors: the solid mixing rows.
    SolidMixing,
    /// Two fluid injectors: the fluid mixing rows.
    FluidMixing,
}

/// A formed fluidizer's layout, straight from the world scan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FluidizerShape {
    pub min: [i32; 3],
    pub max: [i32; 3],
    pub controllers: Vec<[i32; 3]>,
    pub solid_injectors: Vec<[i32; 3]>,
    pub fluid_injectors: Vec<[i32; 3]>,
    pub output_ports: Vec<[i32; 3]>,
    pub power_ports: Vec<[i32; 3]>,
    pub glass: u32,
}

impl FluidizerShape {
    /// The box's size on each axis.
    #[must_use]
    pub fn size(&self) -> [i32; 3] {
        [
            self.max[0] - self.min[0] + 1,
            self.max[1] - self.min[1] + 1,
            self.max[2] - self.min[2] + 1,
        ]
    }

    /// The interior cells (`getBoundingBox().getInternalVolume()`).
    #[must_use]
    pub fn interior_volume(&self) -> u32 {
        let size = self.size();
        let interior = |axis: usize| u32::try_from(size[axis] - 2).unwrap_or(0);
        interior(0)
            .saturating_mul(interior(1))
            .saturating_mul(interior(2))
    }

    /// The output tank's capacity: interior volume x 4,000 mB.
    #[must_use]
    pub fn tank_capacity(&self) -> u32 {
        self.interior_volume()
            .saturating_mul(FLUIDIZER_TANK_PER_BLOCK)
    }

    /// The master controller: the lowest coordinate, as the reactor's master.
    #[must_use]
    pub fn master_controller(&self) -> Option<[i32; 3]> {
        self.controllers.iter().min().copied()
    }

    /// Whether `pos` is the master controller that owns the machine's tick.
    #[must_use]
    pub fn owns_tick(&self, pos: [i32; 3]) -> bool {
        self.master_controller() == Some(pos)
    }

    /// Whether `pos` is a part the machine answers for.
    #[must_use]
    pub fn in_formation(&self, pos: [i32; 3]) -> bool {
        self.controllers.contains(&pos)
            || self.solid_injectors.contains(&pos)
            || self.fluid_injectors.contains(&pos)
            || self.output_ports.contains(&pos)
            || self.power_ports.contains(&pos)
    }

    /// The recipe holder the injector counts select.
    #[must_use]
    pub fn injectors(&self) -> FluidizerInjectors {
        match (self.solid_injectors.len(), self.fluid_injectors.len()) {
            (1, 0) => FluidizerInjectors::Solid,
            (2, 0) => FluidizerInjectors::SolidMixing,
            (0, 2) => FluidizerInjectors::FluidMixing,
            _ => FluidizerInjectors::None,
        }
    }
}

/// Why a shape is not a fluidizer. The text is what a player is told.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FluidizerShapeError {
    NotABox,
    HoleInTheShell,
    InsideIsNotEmpty,
    NoController,
    TooManyControllers,
    NoOutputPort,
    NoPowerPort,
    InvalidInjectors,
}

impl std::fmt::Display for FluidizerShapeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::NotABox => "a fluidizer must be a 3..16 block box",
            Self::HoleInTheShell => "the shell has a hole in it",
            Self::InsideIsNotEmpty => "the interior must be air",
            Self::NoController => "a fluidizer needs a controller",
            Self::TooManyControllers => "a fluidizer takes one controller, not several",
            Self::NoOutputPort => "a fluidizer needs an output port",
            Self::NoPowerPort => "a fluidizer needs a power port",
            Self::InvalidInjectors => {
                "a fluidizer needs one or two solid injectors or two fluid injectors"
            }
        })
    }
}

impl std::error::Error for FluidizerShapeError {}

/// The fluidizer around `origin`, by upstream's `isMachineWhole`: a 3..16 box
/// whose shell is all parts, whose interior is air, with one controller, at
/// least one output port and power port, and the injector rule.
///
/// # Errors
/// The first check that fails, as [`FluidizerShapeError`].
pub fn check_fluidizer_shape(
    at: impl Fn([i32; 3]) -> Option<FluidizerPart>,
    origin: [i32; 3],
) -> Result<FluidizerShape, FluidizerShapeError> {
    if at(origin).is_none() {
        return Err(FluidizerShapeError::NotABox);
    }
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
            for axis in 0..3 {
                min[axis] = min[axis].min(next[axis]);
                max[axis] = max[axis].max(next[axis]);
                if max[axis] - min[axis] + 1 > FLUIDIZER_MAX_SIDE {
                    return Err(FluidizerShapeError::NotABox);
                }
            }
            seen.insert(next);
            cells.push(next);
        }
    }
    let size = [
        max[0] - min[0] + 1,
        max[1] - min[1] + 1,
        max[2] - min[2] + 1,
    ];
    if size.iter().any(|&side| side < FLUIDIZER_MIN_SIDE) {
        return Err(FluidizerShapeError::NotABox);
    }
    let mut shape = FluidizerShape {
        min,
        max,
        controllers: Vec::new(),
        solid_injectors: Vec::new(),
        fluid_injectors: Vec::new(),
        output_ports: Vec::new(),
        power_ports: Vec::new(),
        glass: 0,
    };
    let mut parts = 0u32;
    for x in min[0]..=max[0] {
        for y in min[1]..=max[1] {
            for z in min[2]..=max[2] {
                let pos = [x, y, z];
                let shell = x == min[0]
                    || x == max[0]
                    || y == min[1]
                    || y == max[1]
                    || z == min[2]
                    || z == max[2];
                match (shell, at(pos)) {
                    (true, Some(part)) => {
                        parts += 1;
                        match part {
                            FluidizerPart::Casing => {}
                            FluidizerPart::Glass => shape.glass += 1,
                            FluidizerPart::Controller => shape.controllers.push(pos),
                            FluidizerPart::SolidInjector => shape.solid_injectors.push(pos),
                            FluidizerPart::FluidInjector => shape.fluid_injectors.push(pos),
                            FluidizerPart::OutputPort => shape.output_ports.push(pos),
                            FluidizerPart::PowerPort => shape.power_ports.push(pos),
                        }
                    }
                    (true, None) => return Err(FluidizerShapeError::HoleInTheShell),
                    (false, Some(_)) => return Err(FluidizerShapeError::InsideIsNotEmpty),
                    (false, None) => {}
                }
            }
        }
    }
    if parts < FLUIDIZER_MIN_PARTS {
        return Err(FluidizerShapeError::NotABox);
    }
    match shape.controllers.len() {
        0 => return Err(FluidizerShapeError::NoController),
        1 => {}
        _ => return Err(FluidizerShapeError::TooManyControllers),
    }
    if shape.output_ports.is_empty() {
        return Err(FluidizerShapeError::NoOutputPort);
    }
    if shape.power_ports.is_empty() {
        return Err(FluidizerShapeError::NoPowerPort);
    }
    if shape.injectors() == FluidizerInjectors::None {
        return Err(FluidizerShapeError::InvalidInjectors);
    }
    Ok(shape)
}

/// The three recipe kinds (`IFluidizerRecipe.Type`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FluidizerRecipeKind {
    Solid,
    SolidMixing,
    FluidMixing,
}

impl FluidizerRecipeKind {
    /// How many processed ticks one operation takes.
    #[must_use]
    pub fn ticks(self) -> u32 {
        match self {
            Self::Solid => FLUIDIZER_SOLID_TICKS,
            Self::SolidMixing | Self::FluidMixing => FLUIDIZER_MIXING_TICKS,
        }
    }
}

/// One row of the jar's fluidizer recipe data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FluidizerRecipe {
    pub kind: FluidizerRecipeKind,
    /// The first ingredient: an item id for the solid kinds, a fluid id for
    /// the fluid mixing kind.
    pub input_one: &'static str,
    pub input_one_amount: u32,
    /// The second ingredient of a mixing kind.
    pub input_two: Option<(&'static str, u32)>,
    pub result_fluid: &'static str,
    pub result_amount: u32,
}

impl FluidizerRecipe {
    /// `ceil(result mB / 1000)` (`IFluidizerRecipe.getEnergyUsageMultiplier`).
    #[must_use]
    pub fn energy_multiplier(self) -> u32 {
        self.result_amount.div_ceil(1_000)
    }

    /// `energyPerRecipeTick` (25) x the multiplier.
    #[must_use]
    pub fn energy_per_tick(self) -> i32 {
        FLUIDIZER_TICK_ENERGY.saturating_mul(i32::try_from(self.energy_multiplier()).unwrap_or(1))
    }

    /// The processed ticks of this row's kind.
    #[must_use]
    pub fn ticks(self) -> u32 {
        self.kind.ticks()
    }
}

/// The eight solid rows carried from the jar (`fluidizer/solid/`): an ingot
/// makes 1,000 mB of its fluid, a block 9,000.
pub const FLUIDIZER_SOLID_RECIPES: &[FluidizerRecipe] = &[
    solid_row("bigreactors:cyanite_ingot", "bigreactors:cyanite", 1_000),
    solid_row("bigreactors:cyanite_block", "bigreactors:cyanite", 9_000),
    solid_row(
        "bigreactors:magentite_ingot",
        "bigreactors:magentite",
        1_000,
    ),
    solid_row(
        "bigreactors:magentite_block",
        "bigreactors:magentite",
        9_000,
    ),
    solid_row(
        "bigreactors:blutonium_ingot",
        "bigreactors:blutonium",
        1_000,
    ),
    solid_row(
        "bigreactors:blutonium_block",
        "bigreactors:blutonium",
        9_000,
    ),
    solid_row(
        "bigreactors:yellorium_ingot",
        "bigreactors:yellorium",
        1_000,
    ),
    solid_row(
        "bigreactors:yellorium_block",
        "bigreactors:yellorium",
        9_000,
    ),
];

const fn solid_row(item: &'static str, fluid: &'static str, amount: u32) -> FluidizerRecipe {
    FluidizerRecipe {
        kind: FluidizerRecipeKind::Solid,
        input_one: item,
        input_one_amount: 1,
        input_two: None,
        result_fluid: fluid,
        result_amount: amount,
    }
}

/// The four distinct solid mixing rows (`fluidizer/solidmixing/`; the jar lists
/// each pair in both orders, which an unordered match covers). The fluid mixing
/// rows are not carried: no fluid container item exists in this port for the
/// mod's own fluids, so nothing could feed the fluid injectors in game.
pub const FLUIDIZER_MIXING_RECIPES: &[FluidizerRecipe] = &[
    mixing_row(
        "minecraft:redstone",
        "minecraft:snow_block",
        "bigreactors:cryomisi",
        500,
    ),
    mixing_row(
        "bigreactors:anglesite_crystal",
        "minecraft:ender_pearl",
        "bigreactors:tangerium",
        500,
    ),
    mixing_row(
        "bigreactors:yellorium_ingot",
        "bigreactors:blutonium_ingot",
        "bigreactors:verderium",
        2_000,
    ),
    mixing_row(
        "bigreactors:yellorium_block",
        "bigreactors:blutonium_block",
        "bigreactors:verderium",
        18_000,
    ),
];

const fn mixing_row(
    one: &'static str,
    two: &'static str,
    fluid: &'static str,
    amount: u32,
) -> FluidizerRecipe {
    FluidizerRecipe {
        kind: FluidizerRecipeKind::SolidMixing,
        input_one: one,
        input_one_amount: 1,
        input_two: Some((two, 1)),
        result_fluid: fluid,
        result_amount: amount,
    }
}

/// What one processed tick did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FluidizerStep {
    /// Nothing ran: off, no matching recipe, no energy or no tank room.
    Idle,
    /// A tick was spent: the energy left and the operation advanced.
    Processing,
    /// The operation completed: the result is in the tank.
    Done(&'static FluidizerRecipe),
}

/// The machine's state: on/off, FE buffer, output tank and the operation in
/// progress (upstream keeps the same values on the assembled controller).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Fluidizer {
    pub active: bool,
    pub energy: i32,
    pub fluid_id: Option<String>,
    pub fluid_amount: u32,
    pub progress: u32,
}

impl Fluidizer {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The output tank's capacity for an interior of `interior_volume` cells.
    #[must_use]
    pub fn tank_capacity(interior_volume: u32) -> u32 {
        interior_volume.saturating_mul(FLUIDIZER_TANK_PER_BLOCK)
    }

    /// The room left in the tank.
    #[must_use]
    pub fn tank_room(&self, capacity: u32) -> u32 {
        capacity.saturating_sub(self.fluid_amount)
    }

    /// Whether `amount` of `fluid` can be stored whole.
    #[must_use]
    fn can_store(&self, fluid: &str, amount: u32, capacity: u32) -> bool {
        self.fluid_id.as_deref().is_none_or(|held| held == fluid)
            && self.tank_room(capacity) >= amount
    }

    /// The solid row this item matches and the tank can store.
    #[must_use]
    pub fn matching_solid(
        &self,
        item: &str,
        count: u32,
        capacity: u32,
    ) -> Option<&'static FluidizerRecipe> {
        FLUIDIZER_SOLID_RECIPES.iter().find(|recipe| {
            recipe.input_one == item
                && count >= recipe.input_one_amount
                && self.can_store(recipe.result_fluid, recipe.result_amount, capacity)
        })
    }

    /// The mixing row this pair matches, in either order, and the tank can
    /// store.
    #[must_use]
    pub fn matching_mixing(
        &self,
        one: (&str, u32),
        two: (&str, u32),
        capacity: u32,
    ) -> Option<&'static FluidizerRecipe> {
        FLUIDIZER_MIXING_RECIPES.iter().find(|recipe| {
            let Some((second, second_count)) = recipe.input_two else {
                return false;
            };
            let pair = |a: (&str, u32), b: (&str, u32)| {
                a.0 == recipe.input_one
                    && a.1 >= recipe.input_one_amount
                    && b.0 == second
                    && b.1 >= second_count
            };
            (pair(one, two) || pair(two, one))
                && self.can_store(recipe.result_fluid, recipe.result_amount, capacity)
        })
    }

    /// Puts FE into the buffer: what went in. One call moves at most
    /// [`FLUIDIZER_ENERGY_RECEIVE`], the buffer's `maxReceive`.
    pub fn insert_energy(&mut self, amount: u32) -> u32 {
        let room = (FLUIDIZER_ENERGY_CAPACITY - self.energy).max(0) as u32;
        let taken = amount
            .min(room)
            .min(u32::try_from(FLUIDIZER_ENERGY_RECEIVE).unwrap_or(u32::MAX));
        self.energy += i32::try_from(taken).unwrap_or(i32::MAX);
        taken
    }

    /// Switches the machine on or off; returns the new state.
    pub fn toggle(&mut self) -> bool {
        self.active = !self.active;
        self.active
    }

    /// One server tick: advance the matched operation while the machine is on,
    /// it has energy and its result fits the tank.
    pub fn tick(
        &mut self,
        recipe: Option<&'static FluidizerRecipe>,
        tank_capacity: u32,
    ) -> FluidizerStep {
        if !self.active {
            return FluidizerStep::Idle;
        }
        let Some(recipe) = recipe else {
            self.progress = 0;
            return FluidizerStep::Idle;
        };
        if self.energy < recipe.energy_per_tick()
            || !self.can_store(recipe.result_fluid, recipe.result_amount, tank_capacity)
        {
            return FluidizerStep::Idle;
        }
        self.energy -= recipe.energy_per_tick();
        self.progress += 1;
        if self.progress < recipe.ticks() {
            return FluidizerStep::Processing;
        }
        self.progress = 0;
        self.fluid_id = Some(recipe.result_fluid.to_owned());
        self.fluid_amount += recipe.result_amount;
        FluidizerStep::Done(recipe)
    }
}

#[cfg(test)]
mod fluidizer_tests {

    use super::*;

    type Cells = std::collections::HashMap<[i32; 3], FluidizerPart>;

    /// A box `size` around the origin: every shell cell a part, the interior
    /// empty, the controller on the west face, one solid injector, one output
    /// port and one power port on the other faces.
    fn machine(size: [i32; 3]) -> Cells {
        let mut cells = Cells::new();
        for x in 0..size[0] {
            for y in 0..size[1] {
                for z in 0..size[2] {
                    let shell = x == 0
                        || x == size[0] - 1
                        || y == 0
                        || y == size[1] - 1
                        || z == 0
                        || z == size[2] - 1;
                    if shell {
                        cells.insert([x, y, z], FluidizerPart::Casing);
                    }
                }
            }
        }
        cells.insert([0, 1, 1], FluidizerPart::Controller);
        cells.insert([1, 0, 1], FluidizerPart::SolidInjector);
        cells.insert([1, 1, 0], FluidizerPart::OutputPort);
        cells.insert([1, size[1] - 1, 1], FluidizerPart::PowerPort);
        cells
    }

    fn shape_of(cells: &Cells) -> Result<FluidizerShape, FluidizerShapeError> {
        let cells = cells.clone();
        check_fluidizer_shape(move |pos| cells.get(&pos).copied(), [0, 1, 1])
    }

    #[test]
    fn a_three_cube_forms_with_one_of_each_part_and_its_tank() {
        let shape = shape_of(&machine([3, 3, 3])).expect("the book's smallest fluidizer forms");
        assert_eq!(shape.size(), [3, 3, 3]);
        assert_eq!(shape.interior_volume(), 1);
        assert_eq!(shape.tank_capacity(), 4_000, "interior x 4000 mB");
        assert_eq!(shape.master_controller(), Some([0, 1, 1]));
        assert_eq!(shape.injectors(), FluidizerInjectors::Solid);
        assert!(shape.in_formation([1, 0, 1]));
        assert!(!shape.in_formation([1, 1, 1]), "the interior is no part");
    }

    #[test]
    fn a_five_cube_with_two_solid_injectors_is_the_mixing_machine() {
        let mut cells = machine([5, 5, 5]);
        cells.insert([2, 0, 2], FluidizerPart::SolidInjector);
        let shape = shape_of(&cells).expect("two solid injectors form");
        assert_eq!(shape.interior_volume(), 27);
        assert_eq!(shape.tank_capacity(), 108_000);
        assert_eq!(shape.injectors(), FluidizerInjectors::SolidMixing);
    }

    #[test]
    fn two_fluid_injectors_are_the_fluid_mixing_machine() {
        let mut cells = machine([3, 3, 3]);
        cells.remove(&[1, 0, 1]);
        cells.insert([1, 0, 1], FluidizerPart::FluidInjector);
        cells.insert([2, 1, 1], FluidizerPart::FluidInjector);
        assert_eq!(
            shape_of(&cells)
                .expect("two fluid injectors form")
                .injectors(),
            FluidizerInjectors::FluidMixing
        );
    }

    #[test]
    fn the_injector_rule_is_upstreams() {
        // (0 solid, <2 fluid) invalid; (solid > 0, fluid > 0) invalid; (>2) invalid.
        let mut one_fluid = machine([3, 3, 3]);
        one_fluid.remove(&[1, 0, 1]);
        one_fluid.insert([1, 0, 1], FluidizerPart::FluidInjector);
        assert_eq!(
            shape_of(&one_fluid),
            Err(FluidizerShapeError::InvalidInjectors)
        );
        let mut mixed = machine([3, 3, 3]);
        mixed.insert([2, 1, 1], FluidizerPart::FluidInjector);
        assert_eq!(shape_of(&mixed), Err(FluidizerShapeError::InvalidInjectors));
        let mut three = machine([3, 3, 3]);
        three.insert([1, 2, 0], FluidizerPart::SolidInjector);
        three.insert([2, 0, 1], FluidizerPart::SolidInjector);
        assert_eq!(shape_of(&three), Err(FluidizerShapeError::InvalidInjectors));
        let mut none = machine([3, 3, 3]);
        none.insert([1, 0, 1], FluidizerPart::Casing);
        assert_eq!(shape_of(&none), Err(FluidizerShapeError::InvalidInjectors));
    }

    #[test]
    fn the_shell_and_interior_rules_are_refused() {
        let mut hole = machine([3, 3, 3]);
        hole.remove(&[0, 0, 0]);
        assert_eq!(shape_of(&hole), Err(FluidizerShapeError::HoleInTheShell));
        let mut inside = machine([3, 3, 3]);
        inside.insert([1, 1, 1], FluidizerPart::Casing);
        assert_eq!(
            shape_of(&inside),
            Err(FluidizerShapeError::InsideIsNotEmpty)
        );
        let mut no_controller = machine([3, 3, 3]);
        no_controller.insert([0, 1, 1], FluidizerPart::Casing);
        assert_eq!(
            shape_of(&no_controller),
            Err(FluidizerShapeError::NoController)
        );
        let mut two = machine([3, 3, 3]);
        two.insert([2, 1, 0], FluidizerPart::Controller);
        assert_eq!(shape_of(&two), Err(FluidizerShapeError::TooManyControllers));
        let mut no_output = machine([3, 3, 3]);
        no_output.insert([1, 1, 0], FluidizerPart::Casing);
        assert_eq!(shape_of(&no_output), Err(FluidizerShapeError::NoOutputPort));
        let mut no_power = machine([3, 3, 3]);
        no_power.insert([1, 2, 1], FluidizerPart::Casing);
        assert_eq!(shape_of(&no_power), Err(FluidizerShapeError::NoPowerPort));
    }

    #[test]
    fn a_group_too_wide_or_too_small_is_rejected() {
        let mut wide = machine([3, 3, 17]);
        wide.insert([0, 1, 1], FluidizerPart::Controller);
        assert_eq!(shape_of(&wide), Err(FluidizerShapeError::NotABox));
        let mut flat = machine([3, 3, 3]);
        for x in 0..3 {
            for z in 0..3 {
                flat.remove(&[x, 2, z]);
            }
        }
        assert_eq!(shape_of(&flat), Err(FluidizerShapeError::NotABox));
    }

    #[test]
    fn the_solid_rows_are_the_jars_and_match_their_items() {
        assert_eq!(FLUIDIZER_SOLID_RECIPES.len(), 8);
        let machine = Fluidizer::new();
        assert_eq!(machine.energy, 0);
        let cyanite = machine
            .matching_solid("bigreactors:cyanite_ingot", 1, 4_000)
            .expect("the jar's cyanite row matches");
        assert_eq!(
            (cyanite.result_fluid, cyanite.result_amount),
            ("bigreactors:cyanite", 1_000)
        );
        assert_eq!(cyanite.energy_multiplier(), 1);
        assert_eq!(cyanite.energy_per_tick(), 25);
        let block = machine
            .matching_solid("bigreactors:cyanite_block", 1, 108_000)
            .expect("the block row matches");
        assert_eq!(
            (
                block.result_fluid,
                block.result_amount,
                block.energy_per_tick()
            ),
            ("bigreactors:cyanite", 9_000, 225)
        );
        assert!(
            machine
                .matching_solid("bigreactors:cyanite_ingot", 1, 500)
                .is_none(),
            "no room for the result"
        );
    }

    #[test]
    fn the_mixing_rows_match_either_order() {
        let machine = Fluidizer::new();
        let one = machine
            .matching_mixing(
                ("bigreactors:yellorium_ingot", 1),
                ("bigreactors:blutonium_ingot", 1),
                108_000,
            )
            .expect("verderium matches");
        let two = machine
            .matching_mixing(
                ("bigreactors:blutonium_ingot", 1),
                ("bigreactors:yellorium_ingot", 1),
                108_000,
            )
            .expect("the jar lists both orders");
        assert_eq!(one, two);
        assert_eq!(
            (one.result_fluid, one.result_amount, one.ticks()),
            ("bigreactors:verderium", 2_000, FLUIDIZER_MIXING_TICKS)
        );
        assert!(
            machine
                .matching_mixing(
                    ("bigreactors:yellorium_ingot", 1),
                    ("bigreactors:yellorium_ingot", 1),
                    108_000,
                )
                .is_none()
        );
    }

    #[test]
    fn one_operation_spends_its_energy_and_fills_the_tank() {
        let mut machine = Fluidizer::new();
        assert!(machine.toggle());
        machine.insert_energy(1_000);
        let recipe = machine
            .matching_solid("bigreactors:cyanite_ingot", 1, 4_000)
            .expect("matches");
        for _ in 0..FLUIDIZER_SOLID_TICKS - 1 {
            assert_eq!(machine.tick(Some(recipe), 4_000), FluidizerStep::Processing);
        }
        assert_eq!(
            machine.tick(Some(recipe), 4_000),
            FluidizerStep::Done(recipe)
        );
        assert_eq!(machine.energy, 0, "40 ticks x 25 FE");
        assert_eq!(
            (machine.fluid_id.as_deref(), machine.fluid_amount),
            (Some("bigreactors:cyanite"), 1_000)
        );
        assert_eq!(machine.progress, 0);
    }

    #[test]
    fn a_paused_machine_keeps_its_progress_and_an_off_one_stops() {
        let mut machine = Fluidizer::new();
        assert!(machine.toggle());
        machine.insert_energy(200);
        let recipe = machine
            .matching_solid("bigreactors:cyanite_ingot", 1, 4_000)
            .expect("matches");
        for _ in 0..8 {
            assert_eq!(machine.tick(Some(recipe), 4_000), FluidizerStep::Processing);
        }
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.tick(Some(recipe), 4_000), FluidizerStep::Idle);
        assert_eq!(machine.progress, 8, "no energy pauses, keeps progress");
        machine.insert_energy(25);
        assert_eq!(machine.tick(Some(recipe), 4_000), FluidizerStep::Processing);
        assert!(!machine.toggle());
        assert_eq!(machine.tick(Some(recipe), 4_000), FluidizerStep::Idle);
        assert_eq!(
            machine.tick(Some(recipe), 500),
            FluidizerStep::Idle,
            "no tank room"
        );
    }

    #[test]
    fn the_energy_buffer_takes_one_thousand_a_call_to_fifty_thousand() {
        let mut machine = Fluidizer::new();
        assert_eq!(machine.insert_energy(50_000), 1_000);
        assert_eq!(machine.energy, 1_000);
        for _ in 0..49 {
            machine.insert_energy(50_000);
        }
        assert_eq!(machine.energy, 50_000);
        assert_eq!(machine.insert_energy(1_000), 0, "full");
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
    fn a_creative_water_generator_is_a_shell_part_and_keeps_the_reinforced_capacity() {
        // Content.java (2.4.27) registers
        // reinforced_reactorcreativewatergenerator as a Reinforced reactor
        // part (ReactorPartType.CreativeWaterGenerator); like glass it is an
        // ordinary connected part counted by getPartsCount, so it keeps 27
        // parts and the unchanged 810,000 FE reinforced capacity.
        let mut cells = book_reactor();
        cells.insert([1, 1, 0], Part::CreativeWaterGenerator);
        let cells = cells.clone();
        let shape = check_shape_variant(
            move |pos| cells.get(&pos).copied(),
            |_| None,
            [0, 1, 1],
            ReactorVariant::Reinforced,
        )
        .expect("a reinforced 3x3x3 with a creative water generator forms");
        assert_eq!(shape.parts, 27);
        assert_eq!(shape.creative_water_generators, vec![[1, 1, 0]]);
        let design = Design::try_new_variant(
            [3, 3, 3],
            shape.parts,
            shape.fuel_rods,
            shape.control_rods,
            shape.moderation,
            ReactorVariant::Reinforced,
        )
        .expect("the creative-water reactor designs");
        assert_eq!(design.energy_capacity(), 810_000);
    }

    #[test]
    fn creative_water_generator_in_the_interior_is_refused() {
        // Exterior-only, as glass and the charging ports: the interior admits
        // only moderator blocks.
        let mut cells = big_reactor();
        cells.insert([1, 2, 1], Part::CreativeWaterGenerator);
        assert_eq!(shape_of(&cells), Err(ShapeError::InsideIsNotEmpty));
    }

    #[test]
    fn creative_water_generator_as_the_fuel_assembly_base_is_refused() {
        // validateFuelAssembly: only a Casing part ends an assembly.
        let mut cells = book_reactor();
        cells.insert([1, 0, 1], Part::CreativeWaterGenerator);
        assert_eq!(
            shape_of(&cells),
            Err(ShapeError::AssemblyDoesNotEndOnCasing)
        );
    }

    #[test]
    fn a_creative_water_generator_fills_the_tank_only_while_the_reactor_is_on() {
        // Upstream ReactorCreativeWaterGenerator.onMultiblockServerTick:
        // while (isMachineActive()) handler.fill(WATER, 1000).
        let design = Design::try_new_variant(
            [3, 3, 3],
            27,
            1,
            1,
            Moderation::air([1, 1, 1, 1], 1),
            ReactorVariant::Reinforced,
        )
        .expect("the reinforced book reactor designs");
        assert_eq!(design.fluid_capacity, 27_000);
        let mut reactor = Reactor::new();
        assert_eq!(
            reactor.creative_water_tick(&design, 1),
            0,
            "an off reactor takes no water"
        );
        assert_eq!(reactor.liquid, 0);
        reactor.toggle();
        assert_eq!(reactor.creative_water_tick(&design, 1), 1_000);
        assert_eq!(reactor.liquid, 1_000);
        assert_eq!(
            reactor.creative_water_tick(&design, 2),
            2_000,
            "two generators fill twice a tick"
        );
        assert_eq!(reactor.liquid, 3_000);
    }

    #[test]
    fn the_creative_water_fill_shares_the_tank_with_the_steam() {
        // The liquid and the gas share one capacity (FluidContainer): water
        // only goes into the room the steam leaves.
        let design = Design::try_new_variant(
            [3, 3, 3],
            27,
            1,
            1,
            Moderation::air([1, 1, 1, 1], 1),
            ReactorVariant::Reinforced,
        )
        .expect("the reinforced book reactor designs");
        let mut reactor = Reactor::new();
        reactor.toggle();
        reactor.gas = design.fluid_capacity as i32 - 500;
        assert_eq!(reactor.creative_water_tick(&design, 1), 500);
        assert_eq!(
            reactor.creative_water_tick(&design, 1),
            0,
            "the tank is full"
        );
        assert_eq!(reactor.liquid, 500);
    }

    #[test]
    fn a_basic_reactors_tank_holds_no_creative_water() {
        // The basic variant has no fluid tank (partFluidCapacity 0), so the
        // same fill adds nothing - and the block is reinforced-only anyway.
        let design = first_reactor();
        assert_eq!(design.fluid_capacity, 0);
        let mut reactor = Reactor::new();
        reactor.toggle();
        assert_eq!(reactor.creative_water_tick(&design, 1), 0);
        assert_eq!(reactor.liquid, 0);
    }

    #[test]
    fn a_fluid_access_port_is_a_shell_part_and_keeps_the_reinforced_capacity() {
        // Content.java (2.4.27) registers reinforced_reactorfluidaccessport as
        // a Reinforced reactor part (ReactorPartType.FluidAccessPort); like
        // glass it is an ordinary connected part counted by getPartsCount, so
        // it keeps 27 parts and the unchanged 810,000 FE reinforced capacity.
        let mut cells = book_reactor();
        cells.insert([1, 1, 0], Part::FluidAccessPort);
        let cells = cells.clone();
        let shape = check_shape_variant(
            move |pos| cells.get(&pos).copied(),
            |_| None,
            [0, 1, 1],
            ReactorVariant::Reinforced,
        )
        .expect("a reinforced 3x3x3 with a fluid access port forms");
        assert_eq!(shape.parts, 27);
        assert_eq!(shape.fluid_access_ports, vec![[1, 1, 0]]);
        let design = Design::try_new_variant(
            [3, 3, 3],
            shape.parts,
            shape.fuel_rods,
            shape.control_rods,
            shape.moderation,
            ReactorVariant::Reinforced,
        )
        .expect("the fluid-access reactor designs");
        assert_eq!(design.energy_capacity(), 810_000);
    }

    #[test]
    fn fluid_access_port_in_the_interior_is_refused() {
        // Exterior-only, as glass and the charging ports: the interior admits
        // only moderator blocks.
        let mut cells = big_reactor();
        cells.insert([1, 2, 1], Part::FluidAccessPort);
        assert_eq!(shape_of(&cells), Err(ShapeError::InsideIsNotEmpty));
    }

    #[test]
    fn fluid_access_port_as_the_fuel_assembly_base_is_refused() {
        // validateFuelAssembly: only a Casing part ends an assembly.
        let mut cells = book_reactor();
        cells.insert([1, 0, 1], Part::FluidAccessPort);
        assert_eq!(
            shape_of(&cells),
            Err(ShapeError::AssemblyDoesNotEndOnCasing)
        );
    }

    #[test]
    fn the_access_port_fuel_tank_feeds_the_reactor_up_to_its_room() {
        // ReactantHelper.refuelFluid: 1 mB of fluid fuel is 1 mB of fuel, and
        // the reactor tank's room bounds the move.
        let design = first_reactor();
        let mut reactor = Reactor::new();
        assert_eq!(reactor.pull_fuel_fluid(&design, 1_000), 1_000);
        assert_eq!(reactor.fuel, 1_000);
        assert_eq!(
            reactor.pull_fuel_fluid(&design, 5_000),
            3_000,
            "a 4,000 mB tank takes only the 3,000 mB of room left"
        );
        assert_eq!(reactor.fuel, 4_000);
        assert_eq!(
            reactor.pull_fuel_fluid(&design, 1_000),
            0,
            "the tank is full"
        );
        assert_eq!(reactor.pull_fuel_fluid(&design, -5), 0, "nothing to take");
        assert_eq!(reactor.fuel, 4_000);
    }

    #[test]
    fn the_access_port_waste_tank_takes_only_what_it_has_room_for() {
        // ejectReactant: the port's waste tank room bounds the ejection and
        // the rest of the waste stays in the reactor.
        let mut reactor = Reactor::new();
        reactor.waste = 3_000;
        assert_eq!(reactor.emit_waste_fluid(8_000), 3_000);
        assert_eq!(reactor.waste, 0);
        reactor.waste = 3_000;
        assert_eq!(reactor.emit_waste_fluid(500), 500);
        assert_eq!(reactor.waste, 2_500, "the rest stays for the next ejection");
        assert_eq!(reactor.emit_waste_fluid(0), 0);
        assert_eq!(reactor.emit_waste_fluid(-1), 0);
        assert_eq!(reactor.waste, 2_500);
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
    fn waste_ejects_in_whole_ingots_of_one_thousand_millibuckets() {
        let mut reactor = Reactor::new();
        reactor.waste = 3_500;
        assert_eq!(reactor.waste_ingots(64, true), 3);
        assert_eq!(reactor.eject_waste(3), 3);
        assert_eq!(
            reactor.waste, 500,
            "the sub-ingot remainder stays in the tank"
        );
        assert_eq!(WASTE_PER_INGOT, 1_000);
    }

    #[test]
    fn waste_below_one_ingot_ejects_nothing() {
        let mut reactor = Reactor::new();
        reactor.waste = 999;
        assert_eq!(reactor.waste_ingots(64, true), 0);
        assert_eq!(
            reactor.eject_waste(1),
            0,
            "never more whole ingots than the tank holds"
        );
        assert_eq!(reactor.waste, 999);
    }

    #[test]
    fn a_blocked_output_slot_keeps_all_waste_intact() {
        let mut reactor = Reactor::new();
        reactor.waste = 3_500;
        // A full output slot (room 0) or one holding an incompatible item
        // (accepts false) emits nothing upstream (emitReactant returns 0).
        assert_eq!(reactor.waste_ingots(0, true), 0);
        assert_eq!(reactor.waste_ingots(64, false), 0);
        assert_eq!(reactor.eject_waste(reactor.waste_ingots(64, false)), 0);
        assert_eq!(reactor.waste, 3_500);
    }

    #[test]
    fn ejection_is_clamped_by_the_output_room_and_by_the_tank() {
        let mut reactor = Reactor::new();
        reactor.waste = 4_000;
        assert_eq!(
            reactor.waste_ingots(2, true),
            2,
            "a nearly full output stack caps the eject"
        );
        assert_eq!(reactor.eject_waste(9), 4, "never more than the tank holds");
        assert_eq!(reactor.waste, 0);
        assert_eq!(reactor.eject_waste(-3), 0);
    }

    #[test]
    fn ejection_bounds_the_waste_while_the_reactor_keeps_burning() {
        let design = first_reactor();
        let mut reactor = Reactor::new();
        reactor.insert_ingots(&design, 4);
        reactor.waste = 3_900;
        reactor.toggle();
        let mut ejected = 0_i32;
        for _ in 0..2_000 {
            reactor.tick(&design);
            ejected += reactor.eject_waste(reactor.waste_ingots(64, true));
        }
        assert!(
            ejected >= 3,
            "at least the preloaded ingots left: {ejected}"
        );
        assert!(reactor.fuel < 4_000, "fuel kept burning: {}", reactor.fuel);
        assert_eq!(
            reactor.fuel + reactor.waste + ejected * WASTE_PER_INGOT,
            7_900,
            "fuel converts 1:1 to waste and ejection removes exactly 1000 mB per ingot"
        );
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

    /// The jar's fixed box with every required part once: the gate shape.
    fn reprocessor_grid() -> std::collections::HashMap<[i32; 3], ReprocessorPart> {
        use ReprocessorPart::*;
        let mut grid = std::collections::HashMap::new();
        for x in 0..3 {
            for y in 0..7 {
                for z in 0..3 {
                    let shell = x == 0 || x == 2 || y == 0 || y == 6 || z == 0 || z == 2;
                    if shell {
                        grid.insert([x, y, z], Casing);
                    }
                }
            }
        }
        grid.insert([1, 3, 0], Controller);
        grid.insert([0, 3, 1], WasteInjector);
        grid.insert([2, 3, 1], FluidInjector);
        grid.insert([1, 3, 2], OutputPort);
        grid.insert([0, 2, 1], PowerPort);
        grid.insert([1, 0, 1], Collector);
        grid.insert([0, 4, 0], Glass);
        grid
    }

    fn check_reprocessor(
        grid: &std::collections::HashMap<[i32; 3], ReprocessorPart>,
    ) -> Result<ReprocessorShape, ReprocessorShapeError> {
        check_reprocessor_shape(|pos| grid.get(&pos).copied(), [1, 3, 0])
    }

    #[test]
    fn the_jar_box_forms_with_one_of_each_part() {
        let shape = check_reprocessor(&reprocessor_grid()).expect("the gate box forms");
        assert_eq!(shape.size(), [3, 7, 3]);
        assert_eq!(shape.master_controller(), [1, 3, 0]);
        assert_eq!(shape.collector, [1, 0, 1]);
        assert_eq!(shape.glass, 1);
        assert!(shape.in_formation([2, 3, 1]));
        assert!(!shape.in_formation([0, 0, 0]));
    }

    #[test]
    fn a_reprocessor_that_is_not_its_fixed_box_is_refused() {
        use ReprocessorPart::*;
        // A 3 x 5 x 3 shell: the box is two blocks short at the top.
        let mut grid = std::collections::HashMap::new();
        for x in 0..3 {
            for y in 0..5 {
                for z in 0..3 {
                    if x == 0 || x == 2 || y == 0 || y == 4 || z == 0 || z == 2 {
                        grid.insert([x, y, z], Casing);
                    }
                }
            }
        }
        grid.insert([1, 2, 0], Controller);
        assert_eq!(
            check_reprocessor(&grid),
            Err(ReprocessorShapeError::NotABox)
        );
    }

    #[test]
    fn a_hole_in_the_shell_or_a_block_inside_is_refused() {
        use ReprocessorPart::*;
        let mut holed = reprocessor_grid();
        holed.remove(&[0, 1, 0]);
        assert_eq!(
            check_reprocessor(&holed),
            Err(ReprocessorShapeError::HoleInTheShell)
        );
        let mut filled = reprocessor_grid();
        filled.insert([1, 2, 1], Casing);
        assert_eq!(
            check_reprocessor(&filled),
            Err(ReprocessorShapeError::InsideIsNotEmpty)
        );
    }

    #[test]
    fn every_required_part_is_required_exactly_once() {
        use ReprocessorPart::*;
        let required = [
            (
                Controller,
                ReprocessorShapeError::NoController,
                ReprocessorShapeError::TooManyControllers,
            ),
            (
                WasteInjector,
                ReprocessorShapeError::NoWasteInjector,
                ReprocessorShapeError::TooManyWasteInjectors,
            ),
            (
                FluidInjector,
                ReprocessorShapeError::NoFluidInjector,
                ReprocessorShapeError::TooManyFluidInjectors,
            ),
            (
                OutputPort,
                ReprocessorShapeError::NoOutputPort,
                ReprocessorShapeError::TooManyOutputPorts,
            ),
            (
                PowerPort,
                ReprocessorShapeError::NoPowerPort,
                ReprocessorShapeError::TooManyPowerPorts,
            ),
            (
                Collector,
                ReprocessorShapeError::NoCollector,
                ReprocessorShapeError::TooManyCollectors,
            ),
        ];
        for (part, none, many) in required {
            let mut missing = reprocessor_grid();
            let at = missing
                .iter()
                .find_map(|(pos, held)| (*held == part).then_some(*pos))
                .expect("the gate has it");
            missing.insert(at, Casing);
            assert_eq!(check_reprocessor(&missing), Err(none), "missing {part:?}");
            let mut repeated = reprocessor_grid();
            let spare = repeated
                .iter()
                .find_map(|(pos, held)| (*held == Casing && pos[1] == 0).then_some(*pos))
                .expect("a bottom casing");
            repeated.insert(spare, part);
            assert_eq!(check_reprocessor(&repeated), Err(many), "two {part:?}");
        }
    }

    #[test]
    fn the_collector_belongs_on_the_bottom_face() {
        use ReprocessorPart::*;
        let mut grid = reprocessor_grid();
        grid.insert([1, 0, 1], Casing);
        grid.insert([1, 2, 0], Collector);
        assert_eq!(
            check_reprocessor(&grid),
            Err(ReprocessorShapeError::CollectorNotOnTheBottom)
        );
    }

    #[test]
    fn the_tank_takes_its_one_fluid_up_to_capacity_and_refuses_others() {
        let mut machine = Reprocessor::new();
        assert_eq!(machine.insert_fluid("minecraft:water", 3_000), 3_000);
        assert_eq!(
            machine.insert_fluid("minecraft:water", 3_000),
            2_000,
            "capacity clamps"
        );
        assert_eq!(machine.fluid_amount, REPROCESSOR_FLUID_CAPACITY);
        let mut cyanite = Reprocessor::new();
        assert_eq!(
            cyanite.insert_fluid("bigreactors:cyanite", 1_000),
            1_000,
            "the blutonium -> ludicrite row takes cyanite fluid"
        );
        assert_eq!(
            cyanite.insert_fluid("minecraft:lava", 1_000),
            0,
            "a fluid no carried row takes is refused"
        );
        let mut empty = Reprocessor::new();
        assert_eq!(empty.insert_fluid("minecraft:water", 1_000), 1_000);
        assert_eq!(
            empty.insert_fluid("minecraft:lava", 1_000),
            0,
            "another fluid is refused"
        );
        assert_eq!(empty.fluid_id.as_deref(), Some("minecraft:water"));
    }

    #[test]
    fn the_energy_buffer_caps_at_its_capacity() {
        let mut machine = Reprocessor::new();
        assert_eq!(machine.insert_energy(3_000), 3_000);
        assert_eq!(machine.insert_energy(3_000), 2_000);
        assert_eq!(machine.energy, REPROCESSOR_ENERGY_CAPACITY);
        assert_eq!(machine.insert_energy(1), 0);
    }

    #[test]
    fn one_operation_takes_forty_ticks_and_a_thousand_fe() {
        let mut machine = Reprocessor::new();
        machine.active = true;
        machine.insert_energy(REPROCESSOR_ENERGY_CAPACITY as u32);
        machine.insert_fluid("minecraft:water", 2_000);
        for tick in 1..REPROCESSOR_TICKS {
            assert_eq!(
                machine.tick(Some(("bigreactors:cyanite_ingot", 2)), true),
                ReprocessorStep::Processing,
                "tick {tick}"
            );
        }
        let done = machine.tick(Some(("bigreactors:cyanite_ingot", 2)), true);
        assert_eq!(done, ReprocessorStep::Done(&REPROCESSOR_RECIPES[0]));
        assert_eq!(machine.energy, REPROCESSOR_ENERGY_CAPACITY - 1_000);
        assert_eq!(machine.fluid_amount, 1_000);
        assert_eq!(machine.progress, 0);
    }

    #[test]
    fn an_operation_pauses_without_energy_room_or_ingredients() {
        let mut machine = Reprocessor::new();
        machine.active = true;
        machine.insert_energy(25);
        machine.insert_fluid("minecraft:water", 1_000);
        assert_eq!(
            machine.tick(Some(("bigreactors:cyanite_ingot", 2)), true),
            ReprocessorStep::Processing
        );
        assert_eq!(
            machine.tick(Some(("bigreactors:cyanite_ingot", 2)), true),
            ReprocessorStep::Idle,
            "no energy left"
        );
        assert_eq!(machine.progress, 1, "a pause keeps the progress");
        machine.insert_energy(25);
        assert_eq!(
            machine.tick(Some(("bigreactors:cyanite_ingot", 2)), false),
            ReprocessorStep::Idle,
            "no output room"
        );
        assert_eq!(machine.progress, 1);
        assert_eq!(
            machine.tick(Some(("bigreactors:cyanite_ingot", 1)), true),
            ReprocessorStep::Idle,
            "one ingot is not two"
        );
        assert_eq!(
            machine.progress, 0,
            "changed ingredients drop the held recipe"
        );
    }

    #[test]
    fn an_off_machine_does_nothing() {
        let mut machine = Reprocessor::new();
        machine.insert_energy(100);
        machine.insert_fluid("minecraft:water", 1_000);
        assert_eq!(
            machine.tick(Some(("bigreactors:cyanite_ingot", 2)), true),
            ReprocessorStep::Idle
        );
        assert_eq!(machine.energy, 100);
        assert!(machine.toggle());
        assert!(machine.active);
    }

    #[test]
    fn the_reprocessor_carries_all_five_jar_rows() {
        assert_eq!(REPROCESSOR_RECIPES.len(), 5);
        let rows = [
            (
                "bigreactors:cyanite_ingot",
                2,
                "minecraft:water",
                1_000,
                "bigreactors:blutonium_ingot",
            ),
            (
                "bigreactors:blutonium_ingot",
                2,
                "bigreactors:cyanite",
                1_000,
                "bigreactors:ludicrite_ingot",
            ),
            (
                "bigreactors:ludicrite_ingot",
                2,
                "bigreactors:magentite",
                1_000,
                "bigreactors:ridiculite_ingot",
            ),
            (
                "bigreactors:ridiculite_ingot",
                2,
                "bigreactors:rossinite",
                1_000,
                "bigreactors:inanite_ingot",
            ),
            (
                "bigreactors:benitoite_crystal",
                16,
                "bigreactors:rossinite",
                2_000,
                "bigreactors:insanite_ingot",
            ),
        ];
        for (waste, count, fluid, amount, result) in rows {
            let recipe = REPROCESSOR_RECIPES
                .iter()
                .find(|recipe| recipe.waste == waste)
                .unwrap_or_else(|| panic!("missing reprocessor row for {waste}"));
            assert_eq!(
                (
                    recipe.waste_count,
                    recipe.fluid,
                    recipe.fluid_amount,
                    recipe.result,
                    recipe.result_count
                ),
                (count, fluid, amount, result, 1),
                "{waste}"
            );
            assert!(Reprocessor::accepts_fluid(fluid), "{fluid}");
            let mut machine = Reprocessor::new();
            machine.active = true;
            machine.insert_energy(REPROCESSOR_ENERGY_CAPACITY as u32);
            assert_eq!(machine.insert_fluid(fluid, amount), amount, "{fluid}");
            for tick in 1..REPROCESSOR_TICKS {
                assert_eq!(
                    machine.tick(Some((waste, count)), true),
                    ReprocessorStep::Processing,
                    "{waste} tick {tick}"
                );
            }
            assert_eq!(
                machine.tick(Some((waste, count)), true),
                ReprocessorStep::Done(recipe),
                "{waste}"
            );
            assert_eq!(
                (machine.fluid_amount, machine.energy, machine.progress),
                (0, REPROCESSOR_ENERGY_CAPACITY - 1_000, 0),
                "{waste}"
            );
        }
        assert!(!Reprocessor::accepts_fluid("bigreactors:yellorium"));
        let mut machine = Reprocessor::new();
        assert_eq!(machine.insert_fluid("bigreactors:cyanite", 1_000), 1_000);
        assert!(
            machine
                .matching_recipe("bigreactors:blutonium_ingot", 1)
                .is_none()
        );
        assert!(
            machine
                .matching_recipe("bigreactors:blutonium_ingot", 2)
                .is_some()
        );
        let mut rossinite = Reprocessor::new();
        assert_eq!(
            rossinite.insert_fluid("bigreactors:rossinite", 1_000),
            1_000
        );
        assert!(
            rossinite
                .matching_recipe("bigreactors:benitoite_crystal", 16)
                .is_none()
        );
        assert_eq!(
            rossinite.insert_fluid("bigreactors:rossinite", 1_000),
            1_000
        );
        assert!(
            rossinite
                .matching_recipe("bigreactors:benitoite_crystal", 15)
                .is_none()
        );
        assert!(
            rossinite
                .matching_recipe("bigreactors:benitoite_crystal", 16)
                .is_some()
        );
    }
}

// ---------------------------------------------------------------------------
// The turbine: the multiblock that turns steam into FE (upstream MultiblockTurbine)
// ---------------------------------------------------------------------------

/// The basic variant's largest extent per axis `[x, y, z]`: `Builder.create(5, 10)`
/// (`TurbineVariant.java`: 5 wide and deep, 10 tall; the config defaults 32 only
/// raise it for the reinforced variant).
pub const TURBINE_MAX_SIZES: [i32; 3] = [5, 10, 5];
/// The smallest box the multiblock framework accepts: 3 on every axis.
pub const TURBINE_MIN_SIDE: i32 = 3;
/// `getMinimumNumberOfPartsForAssembledMachine`: 27 (a 3x3x3 shell).
pub const TURBINE_MIN_PARTS: u32 = 27;
/// `TurbineVariant.Basic.setPartEnergyCapacity(10_000)`: FE buffer per part.
pub const TURBINE_PART_ENERGY_CAPACITY: i32 = 10_000;
/// `TurbineVariant.Basic.setEnergyGenerationEfficiency(0.8f)`.
pub const TURBINE_GENERATION_EFFICIENCY: f64 = 0.8;
/// `TurbineVariant.Basic.setMaxEnergyExtractionRate(50_000)`.
pub const TURBINE_MAX_EXTRACTION_RATE: i32 = 50_000;
/// `TurbineVariant.Basic.setMaxPermittedFlow(1000)`: the hard cap on steam a tick.
pub const TURBINE_MAX_PERMITTED_FLOW: i32 = 1_000;
/// `TurbineVariant.Basic.setBaseFluidPerBlade(15)` mB.
pub const TURBINE_BASE_FLUID_PER_BLADE: i32 = 15;
/// `TurbineVariant.Basic.setPartFluidCapacity(250)` mB per shell part.
pub const TURBINE_PART_FLUID_CAPACITY: i32 = 250;
/// `TurbineVariant.Basic.setMaxFluidCapacity(10_000)` mB.
pub const TURBINE_MAX_FLUID_CAPACITY: i32 = 10_000;
/// `TurbineVariant.Basic.setRotorBladeMass(8)` / `setRotorShaftMass(8)`.
pub const TURBINE_ROTOR_BLADE_MASS: i32 = 8;
pub const TURBINE_ROTOR_SHAFT_MASS: i32 = 8;
/// `TurbineVariant.Basic.setRotorDragCoefficient(0.01f)`.
pub const TURBINE_ROTOR_DRAG_COEFFICIENT: f32 = 0.01;
/// `TurbineVariant.Basic.setMaxRotorSpeed(1000.0f)`.
pub const TURBINE_MAX_ROTOR_SPEED: f32 = 1_000.0;
/// `TurbineData.BASE_BLADE_DRAG_COEFFICIENT = 0.00025f`, times the blade area.
pub const TURBINE_BLADE_DRAG_COEFFICIENT: f32 = 0.000_25;
/// `TurbineData.INDUCTOR_BASE_DRAG_COEFFICIENT = 0.1f`.
pub const TURBINE_INDUCTOR_BASE_DRAG: f32 = 0.1;
/// `TurbineVariant.Basic.setMaxChargerRate(500)`: FE a tick one charging
/// port may offer an item.
pub const TURBINE_CHARGER_RATE: i32 = 500;

/// The reinforced turbine's numbers (`TurbineVariant.Reinforced`, upstream
/// `TurbineVariant.java`): the config defaults raise its box to 32 on every
/// axis, every rate scales up and its rotor is heavier.
pub const REINFORCED_TURBINE_MAX_SIZES: [i32; 3] = [32, 32, 32];
/// `setPartEnergyCapacity(20_000)`.
pub const REINFORCED_TURBINE_PART_ENERGY_CAPACITY: i32 = 20_000;
/// `setEnergyGenerationEfficiency(1f)`.
pub const REINFORCED_TURBINE_GENERATION_EFFICIENCY: f64 = 1.0;
/// `setMaxEnergyExtractionRate(50_000_000)`.
pub const REINFORCED_TURBINE_MAX_EXTRACTION_RATE: i32 = 50_000_000;
/// `setMaxChargerRate(25_000)`.
pub const REINFORCED_TURBINE_CHARGER_RATE: i32 = 25_000;
/// `setMaxPermittedFlow(2000)`.
pub const REINFORCED_TURBINE_MAX_PERMITTED_FLOW: i32 = 2_000;
/// `setBaseFluidPerBlade(25)`.
pub const REINFORCED_TURBINE_BASE_FLUID_PER_BLADE: i32 = 25;
/// `setPartFluidCapacity(500)`.
pub const REINFORCED_TURBINE_PART_FLUID_CAPACITY: i32 = 500;
/// `setMaxFluidCapacity(300_000)`.
pub const REINFORCED_TURBINE_MAX_FLUID_CAPACITY: i32 = 300_000;
/// `setRotorBladeMass(10)` / `setRotorShaftMass(10)`.
pub const REINFORCED_TURBINE_ROTOR_BLADE_MASS: i32 = 10;
pub const REINFORCED_TURBINE_ROTOR_SHAFT_MASS: i32 = 10;
/// `setMaxRotorSpeed(2000)`.
pub const REINFORCED_TURBINE_MAX_ROTOR_SPEED: f32 = 2_000.0;

/// A turbine variant (`TurbineVariant`): the block set the shell is made of
/// and the numbers that scale with it. The glue refuses the other variant's
/// parts (`isPartCompatible`), as the reactor's does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TurbineVariant {
    Basic,
    Reinforced,
}

impl TurbineVariant {
    /// The largest box per axis, config defaults applied
    /// (`getMaximumX/Y/ZSize`: 5x10x5 basic, 32x32x32 reinforced).
    #[must_use]
    pub fn max_sizes(self) -> [i32; 3] {
        match self {
            Self::Basic => TURBINE_MAX_SIZES,
            Self::Reinforced => REINFORCED_TURBINE_MAX_SIZES,
        }
    }

    /// `getPartEnergyCapacity`: FE a shell part adds to the buffer.
    #[must_use]
    pub fn part_energy_capacity(self) -> i32 {
        match self {
            Self::Basic => TURBINE_PART_ENERGY_CAPACITY,
            Self::Reinforced => REINFORCED_TURBINE_PART_ENERGY_CAPACITY,
        }
    }

    /// `getEnergyGenerationEfficiency`: scales the energy capacity and the FE a tick.
    #[must_use]
    pub fn generation_efficiency(self) -> f64 {
        match self {
            Self::Basic => TURBINE_GENERATION_EFFICIENCY,
            Self::Reinforced => REINFORCED_TURBINE_GENERATION_EFFICIENCY,
        }
    }

    /// `getMaxEnergyExtractionRate`: the power tap's throughput.
    #[must_use]
    pub fn max_extraction_rate(self) -> i32 {
        match self {
            Self::Basic => TURBINE_MAX_EXTRACTION_RATE,
            Self::Reinforced => REINFORCED_TURBINE_MAX_EXTRACTION_RATE,
        }
    }

    /// `getChargerMaxRate`: FE a tick one charging port may offer an item.
    #[must_use]
    pub fn charger_rate(self) -> i32 {
        match self {
            Self::Basic => TURBINE_CHARGER_RATE,
            Self::Reinforced => REINFORCED_TURBINE_CHARGER_RATE,
        }
    }

    /// `getMaxPermittedFlow`: the hard cap on steam a tick.
    #[must_use]
    pub fn max_permitted_flow(self) -> i32 {
        match self {
            Self::Basic => TURBINE_MAX_PERMITTED_FLOW,
            Self::Reinforced => REINFORCED_TURBINE_MAX_PERMITTED_FLOW,
        }
    }

    /// `getBaseFluidPerBlade`, in mB.
    #[must_use]
    pub fn base_fluid_per_blade(self) -> i32 {
        match self {
            Self::Basic => TURBINE_BASE_FLUID_PER_BLADE,
            Self::Reinforced => REINFORCED_TURBINE_BASE_FLUID_PER_BLADE,
        }
    }

    /// `getPartFluidCapacity`: tank mB a shell part adds.
    #[must_use]
    pub fn part_fluid_capacity(self) -> i32 {
        match self {
            Self::Basic => TURBINE_PART_FLUID_CAPACITY,
            Self::Reinforced => REINFORCED_TURBINE_PART_FLUID_CAPACITY,
        }
    }

    /// `getMaxFluidCapacity`: the tank's cap.
    #[must_use]
    pub fn max_fluid_capacity(self) -> i32 {
        match self {
            Self::Basic => TURBINE_MAX_FLUID_CAPACITY,
            Self::Reinforced => REINFORCED_TURBINE_MAX_FLUID_CAPACITY,
        }
    }

    /// `getRotorBladeMass`.
    #[must_use]
    pub fn rotor_blade_mass(self) -> i32 {
        match self {
            Self::Basic => TURBINE_ROTOR_BLADE_MASS,
            Self::Reinforced => REINFORCED_TURBINE_ROTOR_BLADE_MASS,
        }
    }

    /// `getRotorShaftMass`.
    #[must_use]
    pub fn rotor_shaft_mass(self) -> i32 {
        match self {
            Self::Basic => TURBINE_ROTOR_SHAFT_MASS,
            Self::Reinforced => REINFORCED_TURBINE_ROTOR_SHAFT_MASS,
        }
    }

    /// `getMaxRotorSpeed` (the controller screen's RPM bar; the simulation
    /// itself has no clamp upstream and none here).
    #[must_use]
    pub fn max_rotor_speed(self) -> f32 {
        match self {
            Self::Basic => TURBINE_MAX_ROTOR_SPEED,
            Self::Reinforced => REINFORCED_TURBINE_MAX_ROTOR_SPEED,
        }
    }

    /// `getRotorDragCoefficient`.
    #[must_use]
    pub fn rotor_drag_coefficient(self) -> f32 {
        match self {
            Self::Basic => TURBINE_ROTOR_DRAG_COEFFICIENT,
            Self::Reinforced => TURBINE_ROTOR_DRAG_COEFFICIENT,
        }
    }

    /// The status readout's name (`basic` / `reinforced`).
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Basic => "basic",
            Self::Reinforced => "reinforced",
        }
    }
}

/// One block's role in a turbine, as the glue maps its id.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TurbinePart {
    Casing,
    Glass,
    Controller,
    RotorBearing,
    RotorShaft,
    RotorBlade,
    FluidPort,
    PowerPort,
    ChargingPort,
    RedstonePort,
    CreativeSteamGenerator,
}

impl TurbinePart {
    /// The parts the machine's state or capabilities are reached through.
    #[must_use]
    pub fn is_functional(self) -> bool {
        matches!(
            self,
            Self::Controller
                | Self::FluidPort
                | Self::PowerPort
                | Self::ChargingPort
                | Self::RedstonePort
                | Self::CreativeSteamGenerator
        )
    }

    /// A rotor component: what the rotor walk expects inside the shell.
    #[must_use]
    pub fn is_rotor(self) -> bool {
        matches!(self, Self::RotorShaft | Self::RotorBlade)
    }
}

/// A coil material (`CoilMaterial`): the per-block efficiency, exponential bonus and
/// drag the metal contributes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CoilMaterial {
    pub efficiency: f32,
    pub bonus: f32,
    pub extraction: f32,
}

/// The vanilla coil blocks this port maps by direct id (`TurbineGameData.registerCoils`
/// registers `c:storage_blocks/*` tags; other mods' blocks in those tags are not wired,
/// as with the reactor moderators).
pub const COIL_IRON: CoilMaterial = CoilMaterial {
    efficiency: 1.0,
    bonus: 1.0,
    extraction: 1.0,
};
pub const COIL_GOLD: CoilMaterial = CoilMaterial {
    efficiency: 2.0,
    bonus: 1.0,
    extraction: 1.75,
};
pub const COIL_COPPER: CoilMaterial = CoilMaterial {
    efficiency: 1.2,
    bonus: 1.0,
    extraction: 1.2,
};
pub const COIL_NETHERITE: CoilMaterial = CoilMaterial {
    efficiency: 2.2,
    bonus: 1.02,
    extraction: 1.8,
};

/// What one cell of a turbine is, as the glue reads the world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TurbineCell {
    Part(TurbinePart),
    Coil(CoilMaterial),
    Air,
    /// Any other block: refused inside, a hole on the shell.
    Other,
}

/// Why a shape is not a turbine. The text is what a player is told.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TurbineShapeError {
    NotABox,
    HoleInTheShell,
    InsideIsNotEmpty,
    NoController,
    TooManyControllers,
    NoRotorBearing,
    TooManyRotorBearings,
    BearingNotOnAFace,
    ShaftDoesNotSpanTheTower,
    LooseRotorBlocks,
    LooseRotorBlades,
    BladesAndCoilsIntermixed,
    CoilsNotAdjacentToTheRotor,
    RotorEndIsNotCasing,
}

impl std::fmt::Display for TurbineShapeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::NotABox => "a turbine must be a 3..5 by 3..10 by 3..5 block box",
            Self::HoleInTheShell => "the shell has a hole in it",
            Self::InsideIsNotEmpty => "the interior must be air, rotor parts or coils",
            Self::NoController => "a turbine needs a controller",
            Self::TooManyControllers => "a turbine takes one controller, not several",
            Self::NoRotorBearing => "a turbine needs one rotor bearing",
            Self::TooManyRotorBearings => "a turbine takes one rotor bearing, not several",
            Self::BearingNotOnAFace => "the rotor bearing must sit in the middle of a face",
            Self::ShaftDoesNotSpanTheTower => {
                "the rotor shaft must run the full height from the bearing"
            }
            Self::LooseRotorBlocks => "rotor shaft blocks are not on the rotor",
            Self::LooseRotorBlades => "rotor blades are not on the rotor",
            Self::BladesAndCoilsIntermixed => "blades and coils may not intermix along the rotor",
            Self::CoilsNotAdjacentToTheRotor => "coil blocks must surround the rotor",
            Self::RotorEndIsNotCasing => "the rotor must end against the casing",
        })
    }
}

impl std::error::Error for TurbineShapeError {}

/// A formed turbine's layout, straight from the world scan.
#[derive(Clone, Debug, PartialEq)]
pub struct TurbineShape {
    /// The variant whose blocks the shell is made of.
    pub variant: TurbineVariant,
    pub min: [i32; 3],
    pub max: [i32; 3],
    pub controllers: Vec<[i32; 3]>,
    pub bearings: Vec<[i32; 3]>,
    pub shafts: Vec<[i32; 3]>,
    pub blades: Vec<[i32; 3]>,
    pub coils: Vec<[i32; 3]>,
    pub coil_materials: Vec<CoilMaterial>,
    pub fluid_ports: Vec<[i32; 3]>,
    pub power_ports: Vec<[i32; 3]>,
    pub charging_ports: Vec<[i32; 3]>,
    pub redstone_ports: Vec<[i32; 3]>,
    pub creative_steam_generators: Vec<[i32; 3]>,
    pub glass: u32,
    pub parts: u32,
}

impl TurbineShape {
    /// The box's size on each axis.
    #[must_use]
    pub fn size(&self) -> [i32; 3] {
        [
            self.max[0] - self.min[0] + 1,
            self.max[1] - self.min[1] + 1,
            self.max[2] - self.min[2] + 1,
        ]
    }

    /// The interior cells (`getBoundingBox().getInternalVolume()`).
    #[must_use]
    pub fn interior_volume(&self) -> u32 {
        let size = self.size();
        let inner = |axis: usize| u32::try_from(size[axis] - 2).unwrap_or(0);
        inner(0).saturating_mul(inner(1)).saturating_mul(inner(2))
    }

    /// The shell cells (`outerVolume` in `resizeFluidContainer`).
    #[must_use]
    pub fn outer_volume(&self) -> u32 {
        let size = self.size();
        let total = u32::try_from(size[0])
            .unwrap_or(0)
            .saturating_mul(u32::try_from(size[1]).unwrap_or(0))
            .saturating_mul(u32::try_from(size[2]).unwrap_or(0));
        total.saturating_sub(self.interior_volume())
    }

    /// The master controller: the lowest coordinate, as the reactor's master.
    #[must_use]
    pub fn master_controller(&self) -> Option<[i32; 3]> {
        self.controllers.iter().min().copied()
    }

    /// Whether `pos` is the master controller that owns the machine's tick.
    #[must_use]
    pub fn owns_tick(&self, pos: [i32; 3]) -> bool {
        self.master_controller() == Some(pos)
    }

    /// Whether `pos` is a part the machine answers for.
    #[must_use]
    pub fn in_formation(&self, pos: [i32; 3]) -> bool {
        self.controllers.contains(&pos)
            || self.fluid_ports.contains(&pos)
            || self.power_ports.contains(&pos)
            || self.charging_ports.contains(&pos)
            || self.redstone_ports.contains(&pos)
            || self.creative_steam_generators.contains(&pos)
    }
}

/// Rotate one of the four perpendicular directions a quarter turn around `axis`
/// (upstream `CodeHelper.directionRotateAround`).
fn rotate_around(direction: [i32; 3], axis: usize) -> [i32; 3] {
    match axis {
        0 => [direction[0], -direction[2], direction[1]],
        1 => [-direction[2], direction[1], direction[0]],
        _ => [direction[1], -direction[0], direction[2]],
    }
}

/// The four directions perpendicular to `axis`.
fn perpendicular_directions(axis: usize) -> [[i32; 3]; 4] {
    match axis {
        0 => [[0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]],
        1 => [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]],
        _ => [[0, 1, 0], [0, -1, 0], [1, 0, 0], [-1, 0, 0]],
    }
}

fn add(a: [i32; 3], b: [i32; 3]) -> [i32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// The turbine around `origin`, by upstream's `isMachineWhole`: a 3..5 x 3..10 x 3..5
/// box whose shell is all parts, whose interior is air, rotor parts or coil blocks,
/// with exactly one controller and one rotor bearing, and a rotor that runs from the
/// bearing to the far end of the box with blades and coils around it.
///
/// # Errors
/// The first check that fails, as [`TurbineShapeError`].
pub fn check_turbine_shape(
    cell: impl Fn([i32; 3]) -> TurbineCell,
    origin: [i32; 3],
) -> Result<TurbineShape, TurbineShapeError> {
    check_turbine_shape_variant(cell, origin, TurbineVariant::Basic)
}

/// Like [`check_turbine_shape`], for the given variant: the box maxima are the
/// variant's (`TurbineVariant::max_sizes`, config defaults applied). The glue's
/// block reader already refuses the other variant's parts (upstream
/// `isPartCompatible`).
///
/// # Errors
/// The first check that fails, as [`TurbineShapeError`].
pub fn check_turbine_shape_variant(
    cell: impl Fn([i32; 3]) -> TurbineCell,
    origin: [i32; 3],
    variant: TurbineVariant,
) -> Result<TurbineShape, TurbineShapeError> {
    let max_sizes = variant.max_sizes();
    let is_part = |pos: [i32; 3]| matches!(cell(pos), TurbineCell::Part(_));
    if !is_part(origin) {
        return Err(TurbineShapeError::NotABox);
    }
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
            if seen.contains(&next) || !is_part(next) {
                continue;
            }
            for axis in 0..3 {
                min[axis] = min[axis].min(next[axis]);
                max[axis] = max[axis].max(next[axis]);
                if max[axis] - min[axis] + 1 > max_sizes[axis] {
                    return Err(TurbineShapeError::NotABox);
                }
            }
            seen.insert(next);
            cells.push(next);
        }
    }
    let size = [
        max[0] - min[0] + 1,
        max[1] - min[1] + 1,
        max[2] - min[2] + 1,
    ];
    if size.iter().any(|&side| side < TURBINE_MIN_SIDE) {
        return Err(TurbineShapeError::NotABox);
    }
    let mut shape = TurbineShape {
        variant,
        min,
        max,
        controllers: Vec::new(),
        bearings: Vec::new(),
        shafts: Vec::new(),
        blades: Vec::new(),
        coils: Vec::new(),
        coil_materials: Vec::new(),
        fluid_ports: Vec::new(),
        power_ports: Vec::new(),
        charging_ports: Vec::new(),
        redstone_ports: Vec::new(),
        creative_steam_generators: Vec::new(),
        glass: 0,
        parts: 0,
    };
    // Every shell cell is a part; every interior cell is air, a rotor part or a coil.
    for x in min[0]..=max[0] {
        for y in min[1]..=max[1] {
            for z in min[2]..=max[2] {
                let pos = [x, y, z];
                let shell = x == min[0]
                    || x == max[0]
                    || y == min[1]
                    || y == max[1]
                    || z == min[2]
                    || z == max[2];
                match (shell, cell(pos)) {
                    (true, TurbineCell::Part(part)) => {
                        shape.parts += 1;
                        match part {
                            TurbinePart::Glass => shape.glass += 1,
                            TurbinePart::Controller => shape.controllers.push(pos),
                            TurbinePart::RotorBearing => shape.bearings.push(pos),
                            TurbinePart::FluidPort => shape.fluid_ports.push(pos),
                            TurbinePart::PowerPort => shape.power_ports.push(pos),
                            TurbinePart::ChargingPort => shape.charging_ports.push(pos),
                            TurbinePart::RedstonePort => shape.redstone_ports.push(pos),
                            TurbinePart::CreativeSteamGenerator => {
                                shape.creative_steam_generators.push(pos);
                            }
                            TurbinePart::RotorShaft => shape.shafts.push(pos),
                            TurbinePart::RotorBlade => shape.blades.push(pos),
                            _ => {}
                        }
                    }
                    (true, _) => return Err(TurbineShapeError::HoleInTheShell),
                    (false, TurbineCell::Part(TurbinePart::RotorShaft)) => {
                        shape.parts += 1;
                        shape.shafts.push(pos);
                    }
                    (false, TurbineCell::Part(TurbinePart::RotorBlade)) => {
                        shape.parts += 1;
                        shape.blades.push(pos);
                    }
                    (false, TurbineCell::Part(_)) => {
                        return Err(TurbineShapeError::InsideIsNotEmpty);
                    }
                    (false, TurbineCell::Coil(material)) => {
                        shape.coils.push(pos);
                        shape.coil_materials.push(material);
                    }
                    (false, TurbineCell::Air) => {}
                    (false, TurbineCell::Other) => return Err(TurbineShapeError::InsideIsNotEmpty),
                }
            }
        }
    }
    if shape.parts < TURBINE_MIN_PARTS {
        return Err(TurbineShapeError::NotABox);
    }
    match shape.controllers.len() {
        0 => return Err(TurbineShapeError::NoController),
        1 => {}
        _ => return Err(TurbineShapeError::TooManyControllers),
    }
    match shape.bearings.len() {
        0 => return Err(TurbineShapeError::NoRotorBearing),
        1 => {}
        _ => return Err(TurbineShapeError::TooManyRotorBearings),
    }
    validate_rotor(&mut shape, &cell)?;
    Ok(shape)
}

/// Upstream `MultiblockTurbine.validateRotor`: the shaft from the bearing to the
/// far interior end, blades adjacent to it before any coil, coils around it, and
/// the rotor ending on casing.
fn validate_rotor(
    shape: &mut TurbineShape,
    cell: &impl Fn([i32; 3]) -> TurbineCell,
) -> Result<(), TurbineShapeError> {
    let bearing = shape.bearings[0];
    let face =
        shell_face(bearing, shape.min, shape.max).ok_or(TurbineShapeError::BearingNotOnAFace)?;
    let inward = inward_step(face);
    let direction = step([0, 0, 0], inward);
    let axis = (0..3)
        .find(|&axis| direction[axis] != 0)
        .ok_or(TurbineShapeError::BearingNotOnAFace)?;
    let axis_length = {
        let size = shape.size();
        usize::try_from(size[axis]).unwrap_or(1)
    };
    let reach = i32::try_from(axis_length.saturating_sub(2)).unwrap_or(0);
    let end = add(
        bearing,
        [
            direction[0] * reach,
            direction[1] * reach,
            direction[2] * reach,
        ],
    );

    let mut shafts: std::collections::HashSet<[i32; 3]> = shape.shafts.iter().copied().collect();
    let mut blades: std::collections::HashSet<[i32; 3]> = shape.blades.iter().copied().collect();
    let mut coils: std::collections::HashSet<[i32; 3]> = shape.coils.iter().copied().collect();

    let mut cursor = bearing;
    let mut encountered_coils = false;
    while !shafts.is_empty() && cursor != end {
        cursor = add(cursor, direction);
        if !shafts.remove(&cursor) {
            return Err(TurbineShapeError::ShaftDoesNotSpanTheTower);
        }
        let mut encountered_blades = false;
        for blade_direction in perpendicular_directions(axis) {
            let mut check = add(cursor, blade_direction);
            let mut blade_found = false;
            while blades.remove(&check) {
                if encountered_coils {
                    return Err(TurbineShapeError::BladesAndCoilsIntermixed);
                }
                blade_found = true;
                encountered_blades = true;
                check = add(check, blade_direction);
            }
            if !blade_found && coils.remove(&check) {
                encountered_coils = true;
                if encountered_blades {
                    return Err(TurbineShapeError::CoilsNotAdjacentToTheRotor);
                }
                let rotated = rotate_around(blade_direction, axis);
                let corner = add(check, rotated);
                coils.remove(&corner);
                let twice = rotate_around(rotate_around(rotated, axis), axis);
                let corner = add(check, twice);
                coils.remove(&corner);
            }
        }
    }
    if cursor != end {
        return Err(TurbineShapeError::ShaftDoesNotSpanTheTower);
    }
    if !shafts.is_empty() {
        return Err(TurbineShapeError::LooseRotorBlocks);
    }
    if !blades.is_empty() {
        return Err(TurbineShapeError::LooseRotorBlades);
    }
    if !coils.is_empty() {
        return Err(TurbineShapeError::CoilsNotAdjacentToTheRotor);
    }
    match cell(add(end, direction)) {
        TurbineCell::Part(TurbinePart::Casing) => Ok(()),
        _ => Err(TurbineShapeError::RotorEndIsNotCasing),
    }
}

/// The precalculated rotor and coil parameters (`TurbineData.update`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TurbineDesign {
    pub parts: u32,
    pub rotor_mass: i32,
    pub blade_surface_area: i32,
    pub coil_size: i32,
    pub induction_efficiency: f32,
    pub induction_energy_exponent_bonus: f32,
    pub inductor_drag_coefficient: f32,
    pub frictional_drag: f32,
    pub blade_drag: f32,
    pub input_fluid_per_blade: i32,
    pub max_intake_rate: i32,
    pub fluid_capacity: i32,
    pub energy_capacity: i32,
    /// The variant's `getEnergyGenerationEfficiency`: the FE a tick is scaled by.
    pub generation_efficiency: f64,
}

impl TurbineDesign {
    /// The design of a formed turbine (`TurbineData.update` +
    /// `MultiblockTurbine.onMachineAssembled`), with the numbers of the
    /// variant the shape was made from.
    #[must_use]
    pub fn from_shape(shape: &TurbineShape) -> Self {
        let variant = shape.variant;
        let rotor_mass = i32::try_from(shape.blades.len()).unwrap_or(0)
            * variant.rotor_blade_mass()
            + i32::try_from(shape.shafts.len()).unwrap_or(0) * variant.rotor_shaft_mass();
        let blade_surface_area = i32::try_from(shape.blades.len()).unwrap_or(0);
        let mut efficiency = 0.0f32;
        let mut bonus = 0.0f32;
        let mut extraction = 0.0f32;
        for material in &shape.coil_materials {
            efficiency += material.efficiency;
            bonus += material.bonus;
            extraction += material.extraction;
        }
        let coil_size = i32::try_from(shape.coil_materials.len()).unwrap_or(0);
        let (induction_efficiency, induction_energy_exponent_bonus, inductor_drag_coefficient) =
            if coil_size <= 0 {
                (0.0, 1.0, 0.0)
            } else {
                let size = coil_size as f32;
                (
                    (efficiency * 0.33) / size,
                    (bonus / size).max(1.0),
                    (extraction / size) * TURBINE_INDUCTOR_BASE_DRAG,
                )
            };
        let fluid_capacity = (shape.outer_volume() as i32)
            .saturating_mul(variant.part_fluid_capacity())
            .clamp(0, variant.max_fluid_capacity());
        let energy_capacity = (f64::from(variant.part_energy_capacity())
            * f64::from(shape.parts)
            * variant.generation_efficiency()) as i32;
        Self {
            parts: shape.parts,
            rotor_mass,
            blade_surface_area,
            coil_size,
            induction_efficiency,
            induction_energy_exponent_bonus,
            inductor_drag_coefficient,
            frictional_drag: rotor_mass as f32 * variant.rotor_drag_coefficient(),
            blade_drag: TURBINE_BLADE_DRAG_COEFFICIENT * blade_surface_area as f32,
            input_fluid_per_blade: variant.base_fluid_per_blade(),
            max_intake_rate: variant.max_permitted_flow(),
            fluid_capacity,
            energy_capacity,
            generation_efficiency: variant.generation_efficiency(),
        }
    }
}

/// What one turbine tick did.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TurbineTick {
    /// FE added to the buffer this tick.
    pub energy_generated: f64,
    /// Steam taken from the gas tank this tick, in mB.
    pub steam_used: i32,
    /// Water returned to the liquid tank this tick, in mB.
    pub water_made: i32,
}

/// The turbine's saved state (`TurbineData` + `MultiblockTurbine`'s buffer and fluid container).
#[derive(Clone, Debug, PartialEq)]
pub struct Turbine {
    pub active: bool,
    /// The inductor: FE is only generated while it is engaged (upstream's GUI switch,
    /// off when a machine is built or loaded without the key).
    pub inductor: bool,
    /// The rotor's kinetic energy (`TurbineData._rotorEnergy`); speed is derived.
    pub rotor_energy: f32,
    /// The FE buffer.
    pub energy: f64,
    /// Steam in the gas tank, in mB.
    pub steam: i32,
    /// Water in the liquid tank, in mB.
    pub water: i32,
    /// The flow regulator's saved setting (`TurbineData._maxIntakeRate`):
    /// `None` reads the variant's hard limit, as a fresh machine does.
    pub max_intake_rate: Option<i32>,
    /// FE made last tick (status).
    pub energy_last: f64,
    /// Steam consumed last tick (status).
    pub fluid_last: i32,
    /// The last measured rotor efficiency (status).
    pub rotor_efficiency_last: f32,
}

impl Default for Turbine {
    fn default() -> Self {
        Self::new()
    }
}

impl Turbine {
    #[must_use]
    pub fn new() -> Self {
        Self {
            active: false,
            inductor: false,
            rotor_energy: 0.0,
            energy: 0.0,
            steam: 0,
            water: 0,
            max_intake_rate: None,
            energy_last: 0.0,
            fluid_last: 0,
            rotor_efficiency_last: 1.0,
        }
    }

    /// The rotor speed (`MultiblockTurbine.getRotorSpeed`): rotor energy over blades
    /// times rotor mass, 0 when either is 0.
    #[must_use]
    pub fn speed(&self, design: &TurbineDesign) -> f32 {
        let blades = design.blade_surface_area;
        if blades <= 0 || design.rotor_mass <= 0 {
            0.0
        } else {
            self.rotor_energy / (blades as f32 * design.rotor_mass as f32)
        }
    }

    /// Switches the machine on or off; returns the new state.
    pub fn toggle(&mut self) -> bool {
        self.active = !self.active;
        self.active
    }

    /// Engages or disengages the inductor; returns the new state.
    pub fn toggle_inductor(&mut self) -> bool {
        self.inductor = !self.inductor;
        self.inductor
    }

    /// Sets the inductor (`setInductorEngaged`); returns the new state.
    pub fn set_inductor(&mut self, engaged: bool) -> bool {
        self.inductor = engaged;
        engaged
    }

    /// The effective maximum steam intake rate: the regulator's saved value
    /// (clamped by the variant's hard limit), else the variant's own limit.
    #[must_use]
    pub fn intake_rate(&self, design: &TurbineDesign) -> i32 {
        self.max_intake_rate
            .unwrap_or(design.max_intake_rate)
            .clamp(0, design.max_intake_rate)
    }

    /// `TurbineData.setMaxIntakeRate`: clamped to 0..the variant's hard limit.
    pub fn set_max_intake_rate(&mut self, design: &TurbineDesign, rate: i32) {
        self.max_intake_rate = Some(rate.clamp(0, design.max_intake_rate));
    }

    /// `TurbineData.setMaxIntakeRatePercentage`.
    pub fn set_max_intake_rate_percentage(&mut self, design: &TurbineDesign, percentage: i32) {
        let rate = (f64::from(design.max_intake_rate) * f64::from(percentage) / 100.0) as i32;
        self.set_max_intake_rate(design, rate);
    }

    /// `MultiblockTurbine.changeMaxIntakeRate`.
    pub fn change_max_intake_rate(&mut self, design: &TurbineDesign, delta: i32) {
        self.set_max_intake_rate(design, self.intake_rate(design).saturating_add(delta));
    }

    /// Steam room in the shared tank.
    #[must_use]
    pub fn steam_room(&self, design: &TurbineDesign) -> i32 {
        let total = self.steam.max(0).saturating_add(self.water.max(0));
        (design.fluid_capacity - total).max(0)
    }

    /// Puts steam in the gas tank; returns what fits.
    pub fn insert_steam(&mut self, design: &TurbineDesign, amount: i32) -> i32 {
        let taken = amount.max(0).min(self.steam_room(design));
        self.steam += taken;
        taken
    }

    /// Takes water out of the liquid tank; returns what was there.
    pub fn take_water(&mut self, amount: i32) -> i32 {
        let taken = amount.max(0).min(self.water.max(0));
        self.water -= taken;
        taken
    }

    /// One server tick of `TurbineLogic.update`.
    pub fn tick(&mut self, design: &TurbineDesign) -> TurbineTick {
        let mut out = TurbineTick::default();
        let mut vapor_amount = 0;
        if self.active {
            vapor_amount = self.intake_rate(design).min(self.steam.max(0));
            // VentOverflow (the default) is neither VentAll nor DoNotVent: no space cap.
        }
        let speed = self.speed(design);
        if vapor_amount > 0 || self.rotor_energy > 0.0 {
            let aerodynamic_drag = speed * design.blade_drag;
            let mut lift = 0.0f32;
            if vapor_amount > 0 {
                let mut to_process = design.blade_surface_area * design.input_fluid_per_blade;
                to_process = to_process.min(vapor_amount);
                lift = to_process as f32 * VAPOR_STEAM_ENERGY_DENSITY;
                if to_process < vapor_amount {
                    let excess = vapor_amount - to_process;
                    let needed = vapor_amount / design.input_fluid_per_blade.max(1);
                    let missing = needed - design.blade_surface_area;
                    let efficiency = 1.0 - missing as f32 / needed as f32;
                    lift += excess as f32 * VAPOR_STEAM_ENERGY_DENSITY * efficiency;
                    self.rotor_efficiency_last =
                        lift / (vapor_amount as f32 * VAPOR_STEAM_ENERGY_DENSITY);
                }
            }
            let induction = if self.inductor {
                speed * design.inductor_drag_coefficient * design.coil_size as f32
            } else {
                0.0
            };
            let energy_to_generate = induction.powf(design.induction_energy_exponent_bonus)
                * design.induction_efficiency;
            if energy_to_generate > 0.0 {
                let mut efficiency = 0.25 * (speed / (45.5 * std::f32::consts::PI)).cos() + 0.75;
                if speed < 500.0 {
                    efficiency = efficiency.min(0.5);
                }
                let made =
                    f64::from(energy_to_generate * efficiency) * design.generation_efficiency;
                self.energy = (self.energy + made).min(f64::from(design.energy_capacity));
                out.energy_generated = made;
            }
            self.rotor_energy += lift - induction - aerodynamic_drag - design.frictional_drag;
            if self.rotor_energy < 0.0 {
                self.rotor_energy = 0.0;
            }
            if vapor_amount > 0 {
                self.steam -= vapor_amount;
                out.steam_used = vapor_amount;
                // VentOverflow: condensate, up to the tank's room.
                let room = self.steam_room(design);
                let made = vapor_amount.min(room);
                self.water += made;
                out.water_made = made;
                self.fluid_last = vapor_amount;
            }
            self.energy_last = out.energy_generated;
        }
        out
    }
}

// ---------------------------------------------------------------------------
// The redstone port's sensor setting
// ---------------------------------------------------------------------------

/// A redstone-port sensor, the union of upstream's two enums
/// (`TurbineSensorType`, `ReactorSensorType`): each machine offers its own list
/// ([`RedstoneSensor::fits`]), and the shared names read that machine's state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RedstoneSensor {
    /// No sensor: the port does nothing (upstream's default).
    #[default]
    Disabled,
    /// Input: the machine's on/off.
    InputActive,
    /// Input: the induction coils (the turbine's rotor bearing's inductor).
    InputEngageCoils,
    /// Input: the flow regulator (turbine's max steam intake, 0-100%).
    InputFlowRegulator,
    /// Input: the control rods' insertion, 0-100 (the reactor's set-all value).
    InputSetControlRod,
    /// Input: eject the reactor's waste on a pulse.
    InputEjectWaste,
    /// Output: the rotor speed, truncated to an integer as upstream's `(int)`.
    OutputRotorSpeed,
    /// Output: the energy buffer as a percentage, truncated (`(int)(pct * 100.0)`).
    OutputEnergyAmount,
    /// Output: the coolant (liquid) amount in the machine.
    OutputCoolantAmount,
    /// Output: the vapor (gas) amount in the machine.
    OutputVaporAmount,
    /// Output: the reactor's fuel heat, truncated (`(int) getFuelHeatValue()`).
    OutputFuelTemperature,
    /// Output: the reactor's casing heat, truncated (`(int) getReactorHeatValue()`).
    OutputCasingTemperature,
    /// Output: fuel richness, `(int)(fuel/(fuel+waste) * 100)`.
    OutputFuelRichness,
    /// Output: the fuel amount in the reactor.
    OutputFuelAmount,
    /// Output: the waste amount in the reactor.
    OutputWasteAmount,
}

/// The multiblock a redstone port belongs to: upstream declares one sensor enum
/// per machine, and the shared sensor names read that machine's own state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RedstoneMachine {
    Reactor,
    Turbine,
}

impl RedstoneSensor {
    /// Every sensor of both machines, upstream's declaration order per enum.
    pub const ALL: [Self; 15] = [
        Self::Disabled,
        Self::InputActive,
        Self::InputEngageCoils,
        Self::InputFlowRegulator,
        Self::InputSetControlRod,
        Self::InputEjectWaste,
        Self::OutputRotorSpeed,
        Self::OutputEnergyAmount,
        Self::OutputCoolantAmount,
        Self::OutputVaporAmount,
        Self::OutputFuelTemperature,
        Self::OutputCasingTemperature,
        Self::OutputFuelRichness,
        Self::OutputFuelAmount,
        Self::OutputWasteAmount,
    ];

    /// Whether this is a sensor upstream's machine declares.
    #[must_use]
    pub fn fits(self, machine: RedstoneMachine) -> bool {
        match self {
            Self::Disabled
            | Self::InputActive
            | Self::OutputEnergyAmount
            | Self::OutputCoolantAmount
            | Self::OutputVaporAmount => true,
            Self::InputEngageCoils | Self::InputFlowRegulator | Self::OutputRotorSpeed => {
                machine == RedstoneMachine::Turbine
            }
            Self::InputSetControlRod
            | Self::InputEjectWaste
            | Self::OutputFuelTemperature
            | Self::OutputCasingTemperature
            | Self::OutputFuelRichness
            | Self::OutputFuelAmount
            | Self::OutputWasteAmount => machine == RedstoneMachine::Reactor,
        }
    }

    /// Whether the sensor drives the machine from an arriving signal.
    #[must_use]
    pub fn is_input(self) -> bool {
        matches!(
            self,
            Self::InputActive
                | Self::InputEngageCoils
                | Self::InputFlowRegulator
                | Self::InputSetControlRod
                | Self::InputEjectWaste
        )
    }

    /// Whether the sensor watches the machine and drives the port's signal.
    #[must_use]
    pub fn is_output(self) -> bool {
        matches!(
            self,
            Self::OutputRotorSpeed
                | Self::OutputEnergyAmount
                | Self::OutputCoolantAmount
                | Self::OutputVaporAmount
                | Self::OutputFuelTemperature
                | Self::OutputCasingTemperature
                | Self::OutputFuelRichness
                | Self::OutputFuelAmount
                | Self::OutputWasteAmount
        )
    }

    /// The behaviours upstream offers this sensor (its own enum's list).
    #[must_use]
    pub fn behaviors(self) -> &'static [RedstoneBehavior] {
        use RedstoneBehavior as B;
        match self {
            Self::Disabled => &[B::Disabled],
            Self::InputActive | Self::InputEngageCoils => &[B::SetFromSignal, B::ToggleOnPulse],
            Self::InputFlowRegulator | Self::InputSetControlRod => &[
                B::SetFromSignal,
                B::SetFromSignalLevel,
                B::SetOnPulse,
                B::AugmentOnPulse,
                B::ReduceOnPulse,
            ],
            Self::InputEjectWaste => &[B::PerformOnPulse],
            Self::OutputRotorSpeed
            | Self::OutputEnergyAmount
            | Self::OutputCoolantAmount
            | Self::OutputVaporAmount
            | Self::OutputFuelTemperature
            | Self::OutputCasingTemperature
            | Self::OutputFuelRichness
            | Self::OutputFuelAmount
            | Self::OutputWasteAmount => &[
                B::ActiveWhileAbove,
                B::ActiveWhileBelow,
                B::ActiveWhileBetween,
            ],
        }
    }

    /// Whether this sensor runs that behaviour.
    #[must_use]
    pub fn accepts(self, behavior: RedstoneBehavior) -> bool {
        self.behaviors().contains(&behavior)
    }

    /// The name the command and the saved data use.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Disabled => "disabled",
            Self::InputActive => "inputActive",
            Self::InputEngageCoils => "inputEngageCoils",
            Self::InputFlowRegulator => "inputFlowRegulator",
            Self::InputSetControlRod => "inputSetControlRod",
            Self::InputEjectWaste => "inputEjectWaste",
            Self::OutputRotorSpeed => "outputRotorSpeed",
            Self::OutputEnergyAmount => "outputEnergyAmount",
            Self::OutputCoolantAmount => "outputCoolantAmount",
            Self::OutputVaporAmount => "outputVaporAmount",
            Self::OutputFuelTemperature => "outputFuelTemperature",
            Self::OutputCasingTemperature => "outputCasingTemperature",
            Self::OutputFuelRichness => "outputFuelRichness",
            Self::OutputFuelAmount => "outputFuelAmount",
            Self::OutputWasteAmount => "outputWasteAmount",
        }
    }

    /// The sensor a name names, if any.
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|sensor| sensor.name() == name)
    }
}

/// What a sensor does with its value or signal (`SensorBehavior`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RedstoneBehavior {
    /// No behaviour: the default of a disabled sensor.
    #[default]
    Disabled,
    /// Input: set the machine's state from the presence of a signal.
    SetFromSignal,
    /// Input: toggle the machine's state on the signal's rising edge.
    ToggleOnPulse,
    /// Input: set a percentage from the signal's level (0-15).
    SetFromSignalLevel,
    /// Input: set a value once on a signal change.
    SetOnPulse,
    /// Input: add a value once on a signal change.
    AugmentOnPulse,
    /// Input: subtract a value once on a signal change.
    ReduceOnPulse,
    /// Input: perform the sensor's action once on a signal change (`PerformOnPulse`).
    PerformOnPulse,
    /// Output: emit while the value is above `v1`.
    ActiveWhileAbove,
    /// Output: emit while the value is below `v1`.
    ActiveWhileBelow,
    /// Output: emit while the value is between `v1` and `v2`, both included.
    ActiveWhileBetween,
}

impl RedstoneBehavior {
    /// Every behaviour, in upstream's declaration order.
    pub const ALL: [Self; 11] = [
        Self::Disabled,
        Self::SetFromSignal,
        Self::ToggleOnPulse,
        Self::SetFromSignalLevel,
        Self::SetOnPulse,
        Self::AugmentOnPulse,
        Self::ReduceOnPulse,
        Self::PerformOnPulse,
        Self::ActiveWhileAbove,
        Self::ActiveWhileBelow,
        Self::ActiveWhileBetween,
    ];

    /// Whether the behaviour acts on an arriving signal.
    #[must_use]
    pub fn is_input(self) -> bool {
        matches!(
            self,
            Self::SetFromSignal
                | Self::ToggleOnPulse
                | Self::SetFromSignalLevel
                | Self::SetOnPulse
                | Self::AugmentOnPulse
                | Self::ReduceOnPulse
                | Self::PerformOnPulse
        )
    }

    /// Whether the behaviour watches a machine value.
    #[must_use]
    pub fn is_output(self) -> bool {
        matches!(
            self,
            Self::ActiveWhileAbove | Self::ActiveWhileBelow | Self::ActiveWhileBetween
        )
    }

    /// Whether the behaviour acts on a signal's rising edge (upstream's `onPulse`).
    #[must_use]
    pub fn on_pulse(self) -> bool {
        matches!(
            self,
            Self::ToggleOnPulse
                | Self::SetOnPulse
                | Self::AugmentOnPulse
                | Self::ReduceOnPulse
                | Self::PerformOnPulse
        )
    }

    /// The name the command and the saved data use.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Disabled => "Disabled",
            Self::SetFromSignal => "SetFromSignal",
            Self::ToggleOnPulse => "ToggleOnPulse",
            Self::SetFromSignalLevel => "SetFromSignalLevel",
            Self::SetOnPulse => "SetOnPulse",
            Self::AugmentOnPulse => "AugmentOnPulse",
            Self::ReduceOnPulse => "ReduceOnPulse",
            Self::PerformOnPulse => "PerformOnPulse",
            Self::ActiveWhileAbove => "ActiveWhileAbove",
            Self::ActiveWhileBelow => "ActiveWhileBelow",
            Self::ActiveWhileBetween => "ActiveWhileBetween",
        }
    }

    /// The behaviour a name names, if any.
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|behavior| behavior.name() == name)
    }
}

/// What an input sensor asks of the machine when the signal changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputAction {
    /// Nothing to do.
    None,
    /// Switch the machine on or off.
    SetActive(bool),
    /// Flip the machine's on/off.
    ToggleActive,
    /// Engage or disengage the induction coils.
    SetInductor(bool),
    /// Flip the induction coils.
    ToggleInductor,
    /// Set the maximum steam intake rate (clamped by the variant's hard limit).
    SetIntakeRate(i32),
    /// Set the intake rate as a percentage of the hard limit.
    SetIntakeRatePercent(i32),
    /// Add to the intake rate (a negative amount reduces it).
    ChangeIntakeRate(i32),
    /// Set the control rods' insertion, 0-100 (clamped like upstream's setter).
    SetInsertion(i32),
    /// Add to the control rods' insertion (a negative amount retracts).
    ChangeInsertion(i32),
    /// Eject the reactor's waste into its access ports.
    EjectWaste,
}

/// One redstone port's setting (`TurbineSensorSetting`: sensor, behavior, v1, v2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RedstoneSetting {
    pub sensor: RedstoneSensor,
    pub behavior: RedstoneBehavior,
    /// The threshold (output) or the first value (input).
    pub v1: i32,
    /// The range's upper bound (output between).
    pub v2: i32,
}

impl RedstoneSetting {
    /// A setting of `sensor` and `behavior` with its two values.
    #[must_use]
    pub fn new(sensor: RedstoneSensor, behavior: RedstoneBehavior, v1: i32, v2: i32) -> Self {
        Self {
            sensor,
            behavior,
            v1,
            v2,
        }
    }

    /// Upstream's default: nothing set.
    #[must_use]
    pub fn disabled() -> Self {
        Self::new(RedstoneSensor::Disabled, RedstoneBehavior::Disabled, 0, 0)
    }

    /// Whether this is one of the sensor/behaviour pairs upstream offers.
    #[must_use]
    pub fn is_valid(self) -> bool {
        self.sensor.accepts(self.behavior)
    }

    /// Upstream's `SensorBehavior.outputTest` on this setting's values.
    #[must_use]
    pub fn output_test(self, current: i32) -> bool {
        match self.behavior {
            RedstoneBehavior::ActiveWhileAbove => current > self.v1,
            RedstoneBehavior::ActiveWhileBelow => current < self.v1,
            RedstoneBehavior::ActiveWhileBetween => current >= self.v1 && current <= self.v2,
            _ => false,
        }
    }

    /// The value this setting's output sensor reads from the machine
    /// (`TurbineSensorType.applyAsInt`).
    #[must_use]
    pub fn output_value(self, turbine: &Turbine, design: &TurbineDesign) -> i32 {
        match self.sensor {
            // TurbineSensorType.outputRotorSpeed: `(int) r.getRotorSpeed()`.
            RedstoneSensor::OutputRotorSpeed => turbine.speed(design) as i32,
            // outputEnergyAmount: `(int)(r.getEnergyStoredPercentage() * 100.0)`.
            RedstoneSensor::OutputEnergyAmount => {
                let capacity = f64::from(design.energy_capacity);
                if capacity <= 0.0 {
                    return 0;
                }
                ((turbine.energy / capacity) * 100.0) as i32
            }
            // outputCoolantAmount: the liquid tank; outputVaporAmount: the gas tank.
            RedstoneSensor::OutputCoolantAmount => turbine.water,
            RedstoneSensor::OutputVaporAmount => turbine.steam,
            _ => 0,
        }
    }

    /// The value this setting's output sensor reads from the reactor
    /// (`ReactorSensorType.applyAsInt`).
    #[must_use]
    pub fn reactor_output_value(self, reactor: &Reactor, design: &Design) -> i32 {
        match self.sensor {
            // outputFuelTemperature: `(int) r.getFuelHeatValue().getAsDouble()`.
            RedstoneSensor::OutputFuelTemperature => reactor.fuel_heat as i32,
            // outputCasingTemperature: `(int) r.getReactorHeatValue().getAsDouble()`.
            RedstoneSensor::OutputCasingTemperature => reactor.reactor_heat as i32,
            // outputFuelRichness: `(int)(r.getUiStats().getFuelRichness() * 100)`,
            // a float upstream, 0 for a reactor with no fuel and no waste.
            RedstoneSensor::OutputFuelRichness => {
                let fuel = reactor.fuel.max(0);
                let waste = reactor.waste.max(0);
                let total = fuel + waste;
                if total <= 0 {
                    return 0;
                }
                (fuel as f32 / total as f32 * 100.0) as i32
            }
            // outputFuelAmount / outputWasteAmount: the fuel container's totals.
            RedstoneSensor::OutputFuelAmount => reactor.fuel,
            RedstoneSensor::OutputWasteAmount => reactor.waste,
            // outputEnergyAmount: `(int)(r.getEnergyStoredPercentage() * 100.0)`.
            RedstoneSensor::OutputEnergyAmount => {
                let capacity = f64::from(design.energy_capacity());
                if capacity <= 0.0 {
                    return 0;
                }
                (reactor.energy / capacity * 100.0) as i32
            }
            // getCoolantAmount/getVaporAmount are 0 unless the reactor is active
            // (`getOperationalMode().isPassive() ? 0 : the fluid container`).
            RedstoneSensor::OutputCoolantAmount if design.active_cooling => reactor.liquid,
            RedstoneSensor::OutputCoolantAmount => 0,
            RedstoneSensor::OutputVaporAmount if design.active_cooling => reactor.gas,
            RedstoneSensor::OutputVaporAmount => 0,
            _ => 0,
        }
    }

    /// What an input sensor does at this sampled signal level
    /// (`TurbineSensorSetting.inputAction(controller, powered, level)`).
    #[must_use]
    pub fn input_action(self, power_level: i32) -> InputAction {
        let powered = power_level > 0;
        match (self.sensor, self.behavior) {
            (RedstoneSensor::InputActive, RedstoneBehavior::SetFromSignal) => {
                InputAction::SetActive(powered)
            }
            (RedstoneSensor::InputActive, RedstoneBehavior::ToggleOnPulse) if powered => {
                InputAction::ToggleActive
            }
            (RedstoneSensor::InputEngageCoils, RedstoneBehavior::SetFromSignal) => {
                InputAction::SetInductor(powered)
            }
            (RedstoneSensor::InputEngageCoils, RedstoneBehavior::ToggleOnPulse) if powered => {
                InputAction::ToggleInductor
            }
            (RedstoneSensor::InputFlowRegulator, RedstoneBehavior::SetFromSignal) => {
                InputAction::SetIntakeRate(if powered { self.v1 } else { self.v2 })
            }
            (RedstoneSensor::InputFlowRegulator, RedstoneBehavior::SetFromSignalLevel) => {
                InputAction::SetIntakeRatePercent(if powered { power_level * 100 / 15 } else { 0 })
            }
            (RedstoneSensor::InputFlowRegulator, RedstoneBehavior::SetOnPulse) if powered => {
                InputAction::SetIntakeRate(self.v1)
            }
            (RedstoneSensor::InputFlowRegulator, RedstoneBehavior::AugmentOnPulse) if powered => {
                InputAction::ChangeIntakeRate(self.v1)
            }
            (RedstoneSensor::InputFlowRegulator, RedstoneBehavior::ReduceOnPulse) if powered => {
                InputAction::ChangeIntakeRate(-self.v1)
            }
            // ReactorSensorSetting.acceptInputSetControlRod: the machine-level
            // setter clamps 0-100, and a change adds to the current value.
            (RedstoneSensor::InputSetControlRod, RedstoneBehavior::SetFromSignal) => {
                InputAction::SetInsertion(if powered { self.v1 } else { self.v2 })
            }
            (RedstoneSensor::InputSetControlRod, RedstoneBehavior::SetFromSignalLevel) => {
                InputAction::SetInsertion(if powered { power_level * 100 / 15 } else { 0 })
            }
            (RedstoneSensor::InputSetControlRod, RedstoneBehavior::SetOnPulse) if powered => {
                InputAction::SetInsertion(self.v1)
            }
            (RedstoneSensor::InputSetControlRod, RedstoneBehavior::AugmentOnPulse) if powered => {
                InputAction::ChangeInsertion(self.v1)
            }
            (RedstoneSensor::InputSetControlRod, RedstoneBehavior::ReduceOnPulse) if powered => {
                InputAction::ChangeInsertion(-self.v1)
            }
            // ReactorSensorSetting.acceptInputEjectWaste: PerformOnPulse && powered.
            (RedstoneSensor::InputEjectWaste, RedstoneBehavior::PerformOnPulse) if powered => {
                InputAction::EjectWaste
            }
            _ => InputAction::None,
        }
    }
}

#[cfg(test)]
mod steam_and_turbine_tests {
    use super::*;

    fn shell(size: [i32; 3]) -> impl Fn([i32; 3]) -> TurbineCell {
        let max = [size[0] - 1, size[1] - 1, size[2] - 1];
        move |pos| {
            let inside = (0..3).all(|axis| pos[axis] >= 0 && pos[axis] <= max[axis]);
            if !inside {
                return TurbineCell::Air;
            }
            let shell = pos[0] == 0
                || pos[0] == max[0]
                || pos[1] == 0
                || pos[1] == max[1]
                || pos[2] == 0
                || pos[2] == max[2];
            if shell {
                TurbineCell::Part(TurbinePart::Casing)
            } else {
                TurbineCell::Air
            }
        }
    }

    fn turbine(
        size: [i32; 3],
        interior: Vec<([i32; 3], TurbineCell)>,
    ) -> impl Fn([i32; 3]) -> TurbineCell {
        let shell = shell(size);
        move |pos| {
            if let Some((_, cell)) = interior.iter().find(|(at, _)| *at == pos) {
                *cell
            } else {
                shell(pos)
            }
        }
    }

    /// The 5x5x5 reference turbine: controller, bearing on the bottom face, a
    /// three-cell shaft column, four blades on its lowest cell and four iron
    /// coils around the next (blades and coils may not share a shaft cell).
    fn reference() -> impl Fn([i32; 3]) -> TurbineCell {
        let mut cells = vec![
            ([2, 0, 2], TurbineCell::Part(TurbinePart::RotorBearing)),
            ([2, 1, 2], TurbineCell::Part(TurbinePart::RotorShaft)),
            ([2, 2, 2], TurbineCell::Part(TurbinePart::RotorShaft)),
            ([2, 3, 2], TurbineCell::Part(TurbinePart::RotorShaft)),
            ([1, 1, 2], TurbineCell::Part(TurbinePart::RotorBlade)),
            ([3, 1, 2], TurbineCell::Part(TurbinePart::RotorBlade)),
            ([2, 1, 1], TurbineCell::Part(TurbinePart::RotorBlade)),
            ([2, 1, 3], TurbineCell::Part(TurbinePart::RotorBlade)),
            ([0, 1, 0], TurbineCell::Part(TurbinePart::Controller)),
        ];
        for at in [[1, 2, 2], [3, 2, 2], [2, 2, 1], [2, 2, 3]] {
            cells.push((at, TurbineCell::Coil(COIL_IRON)));
        }
        turbine([5, 5, 5], cells)
    }

    #[test]
    fn a_five_by_three_by_five_turbine_forms() {
        let shape =
            check_turbine_shape(reference(), [0, 1, 0]).expect("the reference turbine forms");
        assert_eq!(shape.controllers, vec![[0, 1, 0]]);
        assert_eq!(shape.bearings, vec![[2, 0, 2]]);
        assert_eq!(shape.shafts.len(), 3);
        assert_eq!(shape.blades.len(), 4);
        assert_eq!(shape.coils.len(), 4);
        // 5x5x5: 125 cells, 27 interior, so 98 shell parts + 3 shafts + 4 blades.
        assert_eq!(shape.parts, 105);
        let design = TurbineDesign::from_shape(&shape);
        assert_eq!(design.rotor_mass, 56);
        assert_eq!(design.blade_surface_area, 4);
        assert_eq!(design.coil_size, 4);
        assert!((design.induction_efficiency - 0.33).abs() < 1e-6);
        assert!((design.induction_energy_exponent_bonus - 1.0).abs() < 1e-6);
        assert!((design.inductor_drag_coefficient - 0.1).abs() < 1e-6);
        assert!((design.frictional_drag - 0.56).abs() < 1e-6);
        assert!((design.blade_drag - 0.001).abs() < 1e-9);
        // 98 shell cells x 250 mB clamps to the basic variant's 10,000.
        assert_eq!(design.fluid_capacity, 10_000);
        assert_eq!(design.energy_capacity, 840_000);
    }

    #[test]
    fn a_side_bearing_runs_the_rotor_horizontally() {
        // 5x3x5 with the bearing in the middle of the west face: the rotor runs
        // east along x through the three interior cells to the east shell.
        let machine = turbine(
            [5, 3, 5],
            vec![
                ([0, 1, 2], TurbineCell::Part(TurbinePart::RotorBearing)),
                ([1, 1, 2], TurbineCell::Part(TurbinePart::RotorShaft)),
                ([2, 1, 2], TurbineCell::Part(TurbinePart::RotorShaft)),
                ([3, 1, 2], TurbineCell::Part(TurbinePart::RotorShaft)),
                ([2, 2, 2], TurbineCell::Part(TurbinePart::RotorBlade)),
                ([4, 0, 2], TurbineCell::Part(TurbinePart::Controller)),
            ],
        );
        let shape = check_turbine_shape(machine, [4, 0, 2]).expect("a horizontal rotor forms");
        assert_eq!(shape.shafts.len(), 3);
        assert_eq!(shape.blades.len(), 1);
    }

    #[test]
    fn a_hole_or_a_foreign_interior_block_is_refused() {
        let holed = turbine([5, 3, 5], vec![([0, 0, 0], TurbineCell::Air)]);
        assert_eq!(
            check_turbine_shape(holed, [0, 1, 0]),
            Err(TurbineShapeError::HoleInTheShell)
        );
        let foreign = turbine([5, 3, 5], vec![([2, 1, 2], TurbineCell::Other)]);
        assert_eq!(
            check_turbine_shape(foreign, [0, 1, 0]),
            Err(TurbineShapeError::InsideIsNotEmpty)
        );
    }

    #[test]
    fn a_turbine_needs_exactly_one_bearing_and_a_controller() {
        let no_bearing = turbine(
            [5, 3, 5],
            vec![
                ([2, 1, 2], TurbineCell::Part(TurbinePart::RotorShaft)),
                ([0, 1, 0], TurbineCell::Part(TurbinePart::Controller)),
            ],
        );
        assert_eq!(
            check_turbine_shape(no_bearing, [0, 1, 0]),
            Err(TurbineShapeError::NoRotorBearing)
        );
        let two_bearings = turbine(
            [5, 3, 5],
            vec![
                ([2, 0, 2], TurbineCell::Part(TurbinePart::RotorBearing)),
                ([0, 1, 2], TurbineCell::Part(TurbinePart::RotorBearing)),
                ([2, 1, 2], TurbineCell::Part(TurbinePart::RotorShaft)),
                ([0, 1, 0], TurbineCell::Part(TurbinePart::Controller)),
            ],
        );
        assert_eq!(
            check_turbine_shape(two_bearings, [0, 1, 0]),
            Err(TurbineShapeError::TooManyRotorBearings)
        );
        let no_controller = turbine(
            [5, 3, 5],
            vec![([2, 0, 2], TurbineCell::Part(TurbinePart::RotorBearing))],
        );
        assert_eq!(
            check_turbine_shape(no_controller, [2, 0, 2]),
            Err(TurbineShapeError::NoController)
        );
    }

    #[test]
    fn a_blade_off_the_rotor_is_refused() {
        let loose = turbine(
            [5, 3, 5],
            vec![
                ([2, 0, 2], TurbineCell::Part(TurbinePart::RotorBearing)),
                ([2, 1, 2], TurbineCell::Part(TurbinePart::RotorShaft)),
                ([1, 1, 1], TurbineCell::Part(TurbinePart::RotorBlade)),
                ([0, 1, 0], TurbineCell::Part(TurbinePart::Controller)),
            ],
        );
        assert_eq!(
            check_turbine_shape(loose, [0, 1, 0]),
            Err(TurbineShapeError::LooseRotorBlades)
        );
    }

    #[test]
    fn the_rotor_must_end_on_casing() {
        let mut machine = vec![
            ([2, 0, 2], TurbineCell::Part(TurbinePart::RotorBearing)),
            ([2, 1, 2], TurbineCell::Part(TurbinePart::RotorShaft)),
            ([0, 1, 0], TurbineCell::Part(TurbinePart::Controller)),
        ];
        // The cell beyond the rotor end (2,2,2) is a glass window, not casing.
        machine.push(([2, 2, 2], TurbineCell::Part(TurbinePart::Glass)));
        let machine = turbine([5, 3, 5], machine);
        assert_eq!(
            check_turbine_shape(machine, [0, 1, 0]),
            Err(TurbineShapeError::RotorEndIsNotCasing)
        );
    }

    #[test]
    fn a_coil_off_the_rotor_is_refused() {
        let mut cells = vec![
            ([2, 0, 2], TurbineCell::Part(TurbinePart::RotorBearing)),
            ([2, 1, 2], TurbineCell::Part(TurbinePart::RotorShaft)),
            ([0, 1, 0], TurbineCell::Part(TurbinePart::Controller)),
        ];
        // (1,1,1) is diagonal to the shaft: not adjacent in a perpendicular direction.
        cells.push(([1, 1, 1], TurbineCell::Coil(COIL_IRON)));
        let machine = turbine([5, 3, 5], cells);
        assert_eq!(
            check_turbine_shape(machine, [0, 1, 0]),
            Err(TurbineShapeError::CoilsNotAdjacentToTheRotor)
        );
    }

    #[test]
    fn a_reinforced_turbine_may_be_wider_than_a_basic_one() {
        // A 7x3x7 shell with a one-cell rotor: wider than the basic 5.
        let machine = || {
            turbine(
                [7, 3, 7],
                vec![
                    ([3, 0, 3], TurbineCell::Part(TurbinePart::RotorBearing)),
                    ([3, 1, 3], TurbineCell::Part(TurbinePart::RotorShaft)),
                    ([0, 1, 0], TurbineCell::Part(TurbinePart::Controller)),
                ],
            )
        };
        assert_eq!(
            check_turbine_shape(machine(), [0, 1, 0]),
            Err(TurbineShapeError::NotABox),
            "the basic variant's box is 5 wide at most"
        );
        let shape = check_turbine_shape_variant(machine(), [0, 1, 0], TurbineVariant::Reinforced)
            .expect("the reinforced variant's box is the config default, 32 wide");
        assert_eq!(shape.variant, TurbineVariant::Reinforced);
    }

    #[test]
    fn the_reinforced_design_uses_its_own_numbers() {
        let shape = check_turbine_shape_variant(reference(), [0, 1, 0], TurbineVariant::Reinforced)
            .expect("the reference turbine forms as reinforced too");
        let design = TurbineDesign::from_shape(&shape);
        // TurbineVariant.Reinforced: blade mass 10, shaft mass 10, 25 mB a blade,
        // 2,000 mB a tick, 500 mB a part capped at 300,000, 20,000 FE a part at 1.0.
        assert_eq!(design.rotor_mass, 4 * 10 + 3 * 10);
        assert!((design.frictional_drag - 0.7).abs() < 1e-6);
        assert_eq!(design.input_fluid_per_blade, 25);
        assert_eq!(design.max_intake_rate, 2_000);
        assert_eq!(design.fluid_capacity, 98 * 500);
        assert_eq!(design.energy_capacity, 20_000 * 105);
        assert!((design.generation_efficiency - 1.0).abs() < 1e-9);
        // The basic reference is unchanged by the variant seam.
        let basic = TurbineDesign::from_shape(
            &check_turbine_shape(reference(), [0, 1, 0]).expect("the basic reference forms"),
        );
        assert_eq!(basic.rotor_mass, 4 * 8 + 3 * 8);
        assert_eq!(basic.energy_capacity, 840_000);
        assert_eq!(basic.fluid_capacity, 10_000);
        assert_eq!(basic.max_intake_rate, 1_000);
        assert_eq!(basic.input_fluid_per_blade, 15);
        assert!((basic.generation_efficiency - 0.8).abs() < 1e-9);
    }

    #[test]
    fn the_reinforced_tank_is_capped_at_its_own_maximum() {
        // 32x3x32 is 2,172 shell cells: x 500 mB the raw tank is 1,086,000,
        // clamped to TurbineVariant.Reinforced's 300,000.
        let machine = turbine(
            [32, 3, 32],
            vec![
                ([16, 0, 16], TurbineCell::Part(TurbinePart::RotorBearing)),
                ([16, 1, 16], TurbineCell::Part(TurbinePart::RotorShaft)),
                ([0, 1, 0], TurbineCell::Part(TurbinePart::Controller)),
            ],
        );
        let shape = check_turbine_shape_variant(machine, [0, 1, 0], TurbineVariant::Reinforced)
            .expect("a 32-wide reinforced turbine forms");
        assert_eq!(shape.outer_volume(), 2_172);
        assert_eq!(TurbineDesign::from_shape(&shape).fluid_capacity, 300_000);
    }

    // --- the redstone port's sensor setting (0.2.28) ---

    #[test]
    fn output_sensors_compare_exactly_as_upstream() {
        // SensorBehavior.outputTest: above is `>`, below is `<`, between is inclusive.
        let above = RedstoneSetting::new(
            RedstoneSensor::OutputRotorSpeed,
            RedstoneBehavior::ActiveWhileAbove,
            500,
            0,
        );
        assert!(!above.output_test(499));
        assert!(!above.output_test(500), "ActiveWhileAbove is strict");
        assert!(above.output_test(501));
        let below = RedstoneSetting::new(
            RedstoneSensor::OutputRotorSpeed,
            RedstoneBehavior::ActiveWhileBelow,
            500,
            0,
        );
        assert!(below.output_test(499));
        assert!(!below.output_test(500), "ActiveWhileBelow is strict");
        assert!(!below.output_test(501));
        let between = RedstoneSetting::new(
            RedstoneSensor::OutputRotorSpeed,
            RedstoneBehavior::ActiveWhileBetween,
            100,
            200,
        );
        assert!(!between.output_test(99));
        assert!(between.output_test(100), "ActiveWhileBetween includes v1");
        assert!(between.output_test(200), "ActiveWhileBetween includes v2");
        assert!(!between.output_test(201));
    }

    #[test]
    fn a_disabled_sensor_is_neither_input_nor_output() {
        let setting = RedstoneSetting::disabled();
        assert!(!setting.sensor.is_input());
        assert!(!setting.sensor.is_output());
        assert!(!setting.output_test(15));
        assert_eq!(setting.input_action(0), InputAction::None);
        assert!(
            setting.is_valid(),
            "the default setting is the valid disabled one"
        );
    }

    #[test]
    fn the_sensor_and_behavior_names_round_trip() {
        for sensor in [
            RedstoneSensor::Disabled,
            RedstoneSensor::InputActive,
            RedstoneSensor::InputEngageCoils,
            RedstoneSensor::InputFlowRegulator,
            RedstoneSensor::InputSetControlRod,
            RedstoneSensor::InputEjectWaste,
            RedstoneSensor::OutputRotorSpeed,
            RedstoneSensor::OutputEnergyAmount,
            RedstoneSensor::OutputCoolantAmount,
            RedstoneSensor::OutputVaporAmount,
            RedstoneSensor::OutputFuelTemperature,
            RedstoneSensor::OutputCasingTemperature,
            RedstoneSensor::OutputFuelRichness,
            RedstoneSensor::OutputFuelAmount,
            RedstoneSensor::OutputWasteAmount,
        ] {
            assert_eq!(RedstoneSensor::parse(sensor.name()), Some(sensor));
        }
        for behavior in [
            RedstoneBehavior::Disabled,
            RedstoneBehavior::SetFromSignal,
            RedstoneBehavior::ToggleOnPulse,
            RedstoneBehavior::SetFromSignalLevel,
            RedstoneBehavior::SetOnPulse,
            RedstoneBehavior::AugmentOnPulse,
            RedstoneBehavior::ReduceOnPulse,
            RedstoneBehavior::PerformOnPulse,
            RedstoneBehavior::ActiveWhileAbove,
            RedstoneBehavior::ActiveWhileBelow,
            RedstoneBehavior::ActiveWhileBetween,
        ] {
            assert_eq!(RedstoneBehavior::parse(behavior.name()), Some(behavior));
        }
        assert_eq!(RedstoneSensor::parse("no_such_sensor"), None);
        assert_eq!(RedstoneBehavior::parse("no_such_behavior"), None);
    }

    #[test]
    fn a_sensor_takes_only_the_behaviors_upstream_offers_it() {
        for (sensor, behavior, valid) in [
            (
                RedstoneSensor::InputActive,
                RedstoneBehavior::SetFromSignal,
                true,
            ),
            (
                RedstoneSensor::InputActive,
                RedstoneBehavior::ToggleOnPulse,
                true,
            ),
            (
                RedstoneSensor::InputActive,
                RedstoneBehavior::ActiveWhileAbove,
                false,
            ),
            (
                RedstoneSensor::OutputRotorSpeed,
                RedstoneBehavior::ActiveWhileAbove,
                true,
            ),
            (
                RedstoneSensor::OutputRotorSpeed,
                RedstoneBehavior::ActiveWhileBelow,
                true,
            ),
            (
                RedstoneSensor::OutputRotorSpeed,
                RedstoneBehavior::ActiveWhileBetween,
                true,
            ),
            (
                RedstoneSensor::OutputRotorSpeed,
                RedstoneBehavior::ToggleOnPulse,
                false,
            ),
            (
                RedstoneSensor::Disabled,
                RedstoneBehavior::SetFromSignal,
                false,
            ),
        ] {
            assert_eq!(
                RedstoneSetting::new(sensor, behavior, 0, 0).is_valid(),
                valid,
                "{sensor:?} with {behavior:?}"
            );
        }
    }

    #[test]
    fn the_rotor_speed_sensor_reads_the_truncated_speed() {
        let design = TurbineDesign::from_shape(
            &check_turbine_shape(reference(), [0, 1, 0]).expect("the reference turbine forms"),
        );
        let mut turbine = Turbine::new();
        // speed = rotor energy / (blades x rotor mass) = 6697.6 / 224 = 29.9
        turbine.rotor_energy = 29.9 * (design.blade_surface_area * design.rotor_mass) as f32;
        let setting = RedstoneSetting::new(
            RedstoneSensor::OutputRotorSpeed,
            RedstoneBehavior::ActiveWhileAbove,
            0,
            0,
        );
        assert_eq!(
            setting.output_value(&turbine, &design),
            29,
            "upstream truncates the speed to an int: (int) r.getRotorSpeed()"
        );
        assert!(setting.output_test(setting.output_value(&turbine, &design)));
    }

    #[test]
    fn input_active_sets_from_the_signal_or_toggles_on_a_pulse() {
        let set = RedstoneSetting::new(
            RedstoneSensor::InputActive,
            RedstoneBehavior::SetFromSignal,
            0,
            0,
        );
        assert_eq!(set.input_action(15), InputAction::SetActive(true));
        assert_eq!(set.input_action(0), InputAction::SetActive(false));
        let toggle = RedstoneSetting::new(
            RedstoneSensor::InputActive,
            RedstoneBehavior::ToggleOnPulse,
            0,
            0,
        );
        assert_eq!(toggle.input_action(15), InputAction::ToggleActive);
        assert_eq!(
            toggle.input_action(0),
            InputAction::None,
            "a pulse acts on the rising edge only"
        );
    }

    #[test]
    fn a_pulse_behavior_is_recognised() {
        assert!(RedstoneBehavior::ToggleOnPulse.on_pulse());
        assert!(!RedstoneBehavior::SetFromSignal.on_pulse());
        assert!(!RedstoneBehavior::ActiveWhileAbove.on_pulse());
        for behavior in [
            RedstoneBehavior::SetOnPulse,
            RedstoneBehavior::AugmentOnPulse,
            RedstoneBehavior::ReduceOnPulse,
        ] {
            assert!(behavior.on_pulse(), "{behavior:?} is a pulse behaviour");
        }
    }

    // --- the remaining redstone sensors (0.2.29) ---

    #[test]
    fn the_remaining_sensors_take_only_the_behaviors_upstream_offers_them() {
        // TurbineSensorType's own declaration: each sensor lists its behaviours.
        for (sensor, behavior, valid) in [
            (
                RedstoneSensor::InputEngageCoils,
                RedstoneBehavior::SetFromSignal,
                true,
            ),
            (
                RedstoneSensor::InputEngageCoils,
                RedstoneBehavior::ToggleOnPulse,
                true,
            ),
            (
                RedstoneSensor::InputEngageCoils,
                RedstoneBehavior::SetOnPulse,
                false,
            ),
            (
                RedstoneSensor::InputFlowRegulator,
                RedstoneBehavior::SetFromSignal,
                true,
            ),
            (
                RedstoneSensor::InputFlowRegulator,
                RedstoneBehavior::SetFromSignalLevel,
                true,
            ),
            (
                RedstoneSensor::InputFlowRegulator,
                RedstoneBehavior::SetOnPulse,
                true,
            ),
            (
                RedstoneSensor::InputFlowRegulator,
                RedstoneBehavior::AugmentOnPulse,
                true,
            ),
            (
                RedstoneSensor::InputFlowRegulator,
                RedstoneBehavior::ReduceOnPulse,
                true,
            ),
            (
                RedstoneSensor::InputFlowRegulator,
                RedstoneBehavior::ToggleOnPulse,
                false,
            ),
            (
                RedstoneSensor::OutputEnergyAmount,
                RedstoneBehavior::ActiveWhileAbove,
                true,
            ),
            (
                RedstoneSensor::OutputCoolantAmount,
                RedstoneBehavior::ActiveWhileBetween,
                true,
            ),
            (
                RedstoneSensor::OutputVaporAmount,
                RedstoneBehavior::ActiveWhileBelow,
                true,
            ),
            (
                RedstoneSensor::OutputEnergyAmount,
                RedstoneBehavior::SetFromSignal,
                false,
            ),
            (
                RedstoneSensor::InputActive,
                RedstoneBehavior::SetOnPulse,
                false,
            ),
        ] {
            assert_eq!(
                RedstoneSetting::new(sensor, behavior, 0, 0).is_valid(),
                valid,
                "{sensor:?} with {behavior:?}"
            );
        }
    }

    #[test]
    fn the_energy_coolant_and_vapor_sensors_read_the_turbine() {
        let design = TurbineDesign::from_shape(
            &check_turbine_shape(reference(), [0, 1, 0]).expect("the reference turbine forms"),
        );
        let mut turbine = Turbine::new();
        turbine.water = 1_234;
        turbine.steam = 567;
        let value = |turbine: &Turbine, sensor| {
            RedstoneSetting::new(sensor, RedstoneBehavior::ActiveWhileAbove, 0, 0)
                .output_value(turbine, &design)
        };
        // (int)(getEnergyStoredPercentage() * 100.0): half full reads 50.
        turbine.energy = f64::from(design.energy_capacity) / 2.0;
        assert_eq!(value(&turbine, RedstoneSensor::OutputEnergyAmount), 50);
        turbine.energy = f64::from(design.energy_capacity);
        assert_eq!(value(&turbine, RedstoneSensor::OutputEnergyAmount), 100);
        turbine.energy = 0.0;
        assert_eq!(value(&turbine, RedstoneSensor::OutputEnergyAmount), 0);
        // getCoolantAmount is the liquid tank, getVaporAmount the gas tank.
        assert_eq!(value(&turbine, RedstoneSensor::OutputCoolantAmount), 1_234);
        assert_eq!(value(&turbine, RedstoneSensor::OutputVaporAmount), 567);
    }

    #[test]
    fn the_flow_regulator_actions_are_upstreams_exact_table() {
        let setting = |behavior, v1, v2| {
            RedstoneSetting::new(RedstoneSensor::InputFlowRegulator, behavior, v1, v2)
        };
        // SetFromSignal: v1 while powered, v2 while not.
        assert_eq!(
            setting(RedstoneBehavior::SetFromSignal, 500, 0).input_action(15),
            InputAction::SetIntakeRate(500)
        );
        assert_eq!(
            setting(RedstoneBehavior::SetFromSignal, 500, 0).input_action(0),
            InputAction::SetIntakeRate(0)
        );
        assert_eq!(
            setting(RedstoneBehavior::SetFromSignal, 700, 300).input_action(7),
            InputAction::SetIntakeRate(700)
        );
        assert_eq!(
            setting(RedstoneBehavior::SetFromSignal, 700, 300).input_action(0),
            InputAction::SetIntakeRate(300)
        );
        // SetFromSignalLevel: (int)(level / 15.0 * 100.0), 0 when unpowered.
        let level = |level| setting(RedstoneBehavior::SetFromSignalLevel, 0, 0).input_action(level);
        assert_eq!(level(15), InputAction::SetIntakeRatePercent(100));
        assert_eq!(level(7), InputAction::SetIntakeRatePercent(46));
        assert_eq!(level(1), InputAction::SetIntakeRatePercent(6));
        assert_eq!(level(0), InputAction::SetIntakeRatePercent(0));
        // The pulse behaviours carry their value on the rising edge (the fix
        // recorded under "Upstream defects fixed": upstream's action ran on
        // any neighbour change, both edges, though the behaviour is OnPulse).
        assert_eq!(
            setting(RedstoneBehavior::SetOnPulse, 400, 0).input_action(15),
            InputAction::SetIntakeRate(400)
        );
        assert_eq!(
            setting(RedstoneBehavior::SetOnPulse, 400, 0).input_action(0),
            InputAction::None,
            "a pulse does not run on the falling edge"
        );
        assert_eq!(
            setting(RedstoneBehavior::AugmentOnPulse, 200, 0).input_action(3),
            InputAction::ChangeIntakeRate(200)
        );
        assert_eq!(
            setting(RedstoneBehavior::AugmentOnPulse, 200, 0).input_action(0),
            InputAction::None
        );
        assert_eq!(
            setting(RedstoneBehavior::ReduceOnPulse, 100, 0).input_action(3),
            InputAction::ChangeIntakeRate(-100)
        );
    }

    #[test]
    fn the_coil_sensor_sets_or_toggles_the_inductor() {
        let set = RedstoneSetting::new(
            RedstoneSensor::InputEngageCoils,
            RedstoneBehavior::SetFromSignal,
            0,
            0,
        );
        assert_eq!(set.input_action(15), InputAction::SetInductor(true));
        assert_eq!(set.input_action(0), InputAction::SetInductor(false));
        let toggle = RedstoneSetting::new(
            RedstoneSensor::InputEngageCoils,
            RedstoneBehavior::ToggleOnPulse,
            0,
            0,
        );
        assert_eq!(toggle.input_action(15), InputAction::ToggleInductor);
        assert_eq!(
            toggle.input_action(0),
            InputAction::None,
            "a pulse acts on the rising edge only"
        );
    }

    #[test]
    fn the_intake_rate_starts_at_the_variants_limit_and_clamps() {
        let design = TurbineDesign::from_shape(
            &check_turbine_shape(reference(), [0, 1, 0]).expect("the reference turbine forms"),
        );
        let mut turbine = Turbine::new();
        assert_eq!(
            turbine.intake_rate(&design),
            design.max_intake_rate,
            "an unset regulator reads the variant's hard limit"
        );
        turbine.set_max_intake_rate(&design, -5);
        assert_eq!(turbine.intake_rate(&design), 0, "never negative");
        turbine.set_max_intake_rate(&design, i32::MAX);
        assert_eq!(
            turbine.intake_rate(&design),
            design.max_intake_rate,
            "never above the hard limit"
        );
        turbine.set_max_intake_rate_percentage(&design, 50);
        assert_eq!(turbine.intake_rate(&design), design.max_intake_rate / 2);
        turbine.change_max_intake_rate(&design, 300);
        assert_eq!(
            turbine.intake_rate(&design),
            design.max_intake_rate / 2 + 300
        );
        turbine.change_max_intake_rate(&design, -i32::MAX);
        assert_eq!(turbine.intake_rate(&design), 0, "a delta clamps too");
    }

    #[test]
    fn the_regulated_intake_rate_caps_the_steam_a_tick_takes() {
        let design = TurbineDesign::from_shape(
            &check_turbine_shape(reference(), [0, 1, 0]).expect("the reference turbine forms"),
        );
        let mut turbine = Turbine::new();
        turbine.active = true;
        turbine.insert_steam(&design, 1_000);
        turbine.set_max_intake_rate(&design, 250);
        let tick = turbine.tick(&design);
        assert_eq!(tick.steam_used, 250, "the regulator caps the steam taken");
        assert_eq!(turbine.steam, 750);
    }

    #[test]
    fn the_reinforced_turbine_makes_more_fe_from_the_same_steam() {
        let mut fe = [0.0f64; 2];
        for (index, variant) in [TurbineVariant::Basic, TurbineVariant::Reinforced]
            .into_iter()
            .enumerate()
        {
            let design = TurbineDesign::from_shape(
                &check_turbine_shape_variant(reference(), [0, 1, 0], variant)
                    .expect("the reference forms in both variants"),
            );
            let mut machine = Turbine::new();
            assert!(machine.toggle());
            assert!(machine.toggle_inductor());
            machine.insert_steam(&design, 1_000);
            machine.tick(&design);
            machine.insert_steam(&design, 1_000);
            fe[index] = machine.tick(&design).energy_generated;
        }
        assert!(
            fe[1] > fe[0],
            "the reinforced turbine ({} FE) makes more than the basic one ({} FE)",
            fe[1],
            fe[0]
        );
    }

    #[test]
    fn the_hosted_e2e_seven_wide_reinforced_layout_forms() {
        // The exact layout tools/e2e.sh phase W builds: a 7x5x5 reinforced
        // shell, a five-cell rotor from the east-face bearing, four blades and
        // four iron coils, with the controller, fluid port, power tap and
        // charging port in the shell.
        let parts: Vec<([i32; 3], TurbinePart)> = vec![
            ([6, 2, 2], TurbinePart::RotorBearing),
            ([5, 2, 2], TurbinePart::RotorShaft),
            ([4, 2, 2], TurbinePart::RotorShaft),
            ([3, 2, 2], TurbinePart::RotorShaft),
            ([2, 2, 2], TurbinePart::RotorShaft),
            ([1, 2, 2], TurbinePart::RotorShaft),
            ([5, 3, 2], TurbinePart::RotorBlade),
            ([5, 1, 2], TurbinePart::RotorBlade),
            ([5, 2, 1], TurbinePart::RotorBlade),
            ([5, 2, 3], TurbinePart::RotorBlade),
            ([3, 0, 4], TurbinePart::Controller),
            ([0, 0, 2], TurbinePart::FluidPort),
            ([6, 1, 2], TurbinePart::ChargingPort),
            ([3, 1, 4], TurbinePart::PowerPort),
        ];
        let coils = [[4, 3, 2], [4, 1, 2], [4, 2, 1], [4, 2, 3]];
        let cell = move |pos: [i32; 3]| {
            if let Some((_, part)) = parts.iter().find(|(at, _)| *at == pos) {
                return TurbineCell::Part(*part);
            }
            if coils.contains(&pos) {
                return TurbineCell::Coil(COIL_IRON);
            }
            let inside = (0..3).all(|axis| pos[axis] >= 0 && pos[axis] < [7, 5, 5][axis]);
            let shell = pos[0] == 0
                || pos[0] == 6
                || pos[1] == 0
                || pos[1] == 4
                || pos[2] == 0
                || pos[2] == 4;
            if inside && !shell {
                TurbineCell::Air
            } else if inside {
                TurbineCell::Part(TurbinePart::Casing)
            } else {
                TurbineCell::Air
            }
        };
        let shape = check_turbine_shape_variant(cell, [3, 0, 4], TurbineVariant::Reinforced)
            .expect("the hosted e2e's 7x5x5 reinforced turbine forms");
        assert_eq!(shape.size(), [7, 5, 5]);
        assert_eq!(shape.shafts.len(), 5);
        assert_eq!(shape.blades.len(), 4);
        assert_eq!(shape.parts, 139);
        let design = TurbineDesign::from_shape(&shape);
        assert_eq!(design.energy_capacity, 2_780_000);
    }

    #[test]
    fn a_fresh_turbine_is_off_and_idle() {
        let design =
            TurbineDesign::from_shape(&check_turbine_shape(reference(), [0, 1, 0]).expect("forms"));
        let mut machine = Turbine::new();
        assert!(!machine.active);
        assert!(!machine.inductor);
        assert_eq!(machine.speed(&design), 0.0);
        machine.insert_steam(&design, 1_000);
        assert_eq!(machine.tick(&design), TurbineTick::default());
        assert_eq!(machine.steam, 1_000, "an off turbine consumes nothing");
    }

    #[test]
    fn steam_spins_the_rotor_and_the_inductor_makes_fe() {
        let design =
            TurbineDesign::from_shape(&check_turbine_shape(reference(), [0, 1, 0]).expect("forms"));
        let mut machine = Turbine::new();
        assert!(machine.toggle());
        machine.insert_steam(&design, 1_000);
        let first = machine.tick(&design);
        // Independently from the source: 60 mB fully processed (4 blades x 15) at
        // 10 FE/mB = 600; the other 940 mB at the missing-blade efficiency
        // 1 - 62/66, so 940 x 10 x 4/66 = 569.697; friction 56 x 0.01 = 0.56.
        let expected = 600.0 + 940.0 * 10.0 * (1.0 - 62.0 / 66.0) - 0.56;
        assert!(
            (machine.rotor_energy - expected).abs() < 0.01,
            "rotor energy {} != {expected}",
            machine.rotor_energy
        );
        assert_eq!(first.steam_used, 1_000);
        assert_eq!(first.water_made, 1_000);
        assert_eq!(machine.steam, 0);
        assert_eq!(machine.water, 1_000);
        assert_eq!(first.energy_generated, 0.0, "no inductor, no FE");
        // With the inductor engaged, the next tick generates FE.
        assert!(machine.toggle_inductor());
        machine.insert_steam(&design, 1_000);
        let second = machine.tick(&design);
        assert!(
            second.energy_generated > 0.0,
            "the engaged inductor makes FE"
        );
        assert!(machine.energy > 0.0);
        assert!(machine.speed(&design) > 0.0);
        assert!(
            machine.rotor_energy > expected,
            "the rotor kept accelerating"
        );
    }

    #[test]
    fn the_rotor_never_turns_backwards() {
        let design =
            TurbineDesign::from_shape(&check_turbine_shape(reference(), [0, 1, 0]).expect("forms"));
        let mut machine = Turbine::new();
        machine.rotor_energy = 0.1;
        machine.tick(&design);
        assert_eq!(
            machine.rotor_energy, 0.0,
            "drag never drives the rotor below zero"
        );
    }

    #[test]
    fn the_tank_takes_only_what_fits() {
        let design =
            TurbineDesign::from_shape(&check_turbine_shape(reference(), [0, 1, 0]).expect("forms"));
        let mut machine = Turbine::new();
        assert_eq!(machine.insert_steam(&design, 12_000), 10_000);
        assert_eq!(machine.insert_steam(&design, 500), 0);
        machine.water = 2_000;
        assert_eq!(machine.insert_steam(&design, 500), 0);
        assert_eq!(machine.steam, 10_000);
    }

    #[test]
    fn an_active_reactor_turns_heat_into_steam_instead_of_fe() {
        let design = Design::try_new_cooled(
            [3, 3, 3],
            26,
            1,
            1,
            Moderation::air([1, 1, 1, 1], 1),
            ReactorVariant::Reinforced,
            true,
        )
        .expect("a cooled reactor design");
        assert_eq!(design.fluid_capacity, 26_000);
        let mut reactor = Reactor::new();
        reactor.reactor_heat = 200.0;
        reactor.liquid = 1_000;
        let tick = reactor.tick(&design);
        // 200 C against the 100 C boiling point, coefficient 0.6 x 6 = 3.6. In
        // binary floating point that is 3.5999999999999996, so 100 C absorbs
        // 359.99999999999994 FE: 89 mB vaporize at 4 FE/mB (not 90) and
        // 89 x 0.85 = 75.65 truncates to 75 mB of steam.
        assert_eq!(tick.liquid_used, 89.0);
        assert_eq!(tick.steam_made, 75.0);
        assert_eq!(reactor.liquid, 911);
        assert_eq!(reactor.gas, 75);
        assert_eq!(tick.energy_generated, 0.0, "active mode makes no FE");
    }

    #[test]
    fn a_dry_reactor_cannot_boil_and_a_passive_one_makes_fe() {
        let active = Design::try_new_cooled(
            [3, 3, 3],
            26,
            1,
            1,
            Moderation::air([1, 1, 1, 1], 1),
            ReactorVariant::Reinforced,
            true,
        )
        .expect("a cooled reactor design");
        let mut dry = Reactor::new();
        dry.reactor_heat = 200.0;
        let before = dry.reactor_heat;
        let tick = dry.tick(&active);
        assert_eq!(tick.steam_made, 0.0);
        // No liquid means no coolant surface: only the passive heat loss runs.
        assert!(
            (before - dry.reactor_heat) < 2.0,
            "a dry reactor loses only the passive FE ({} -> {})",
            before,
            dry.reactor_heat
        );
        let passive = Design::try_new_variant(
            [3, 3, 3],
            26,
            1,
            1,
            Moderation::air([1, 1, 1, 1], 1),
            ReactorVariant::Basic,
        )
        .expect("a passive design");
        let mut hot = Reactor::new();
        hot.reactor_heat = 200.0;
        let tick = hot.tick(&passive);
        assert!(tick.energy_generated > 0.0, "passive mode still makes FE");
        assert_eq!(hot.gas, 0);
    }

    #[test]
    fn the_tank_is_one_pool_and_steam_is_taken_from_it() {
        let design = Design::try_new_cooled(
            [3, 3, 3],
            26,
            1,
            1,
            Moderation::air([1, 1, 1, 1], 1),
            ReactorVariant::Reinforced,
            true,
        )
        .expect("a cooled reactor design");
        let mut reactor = Reactor::new();
        assert_eq!(reactor.insert_liquid(design.fluid_capacity, 30_000), 26_000);
        assert_eq!(reactor.insert_liquid(design.fluid_capacity, 1), 0);
        reactor.gas = 0;
        reactor.gas = 26_000 - reactor.liquid;
        assert_eq!(reactor.take_gas(10), 0);
        reactor.liquid = 0;
        reactor.gas = 5_000;
        assert_eq!(reactor.take_gas(2_000), 2_000);
        assert_eq!(reactor.gas, 3_000);
    }

    // --- the reactor redstone port (0.2.30) ---

    #[test]
    fn the_reactor_sensors_offer_upstreams_exact_behaviour_lists() {
        use RedstoneBehavior as B;
        use RedstoneSensor as S;
        // ReactorSensorType's own declarations.
        assert_eq!(
            S::InputActive.behaviors(),
            &[B::SetFromSignal, B::ToggleOnPulse]
        );
        assert_eq!(
            S::InputSetControlRod.behaviors(),
            &[
                B::SetFromSignal,
                B::SetFromSignalLevel,
                B::SetOnPulse,
                B::AugmentOnPulse,
                B::ReduceOnPulse
            ]
        );
        assert_eq!(S::InputEjectWaste.behaviors(), &[B::PerformOnPulse]);
        for sensor in [
            S::OutputFuelTemperature,
            S::OutputCasingTemperature,
            S::OutputFuelRichness,
            S::OutputFuelAmount,
            S::OutputWasteAmount,
            S::OutputEnergyAmount,
            S::OutputCoolantAmount,
            S::OutputVaporAmount,
        ] {
            assert_eq!(
                sensor.behaviors(),
                &[
                    B::ActiveWhileAbove,
                    B::ActiveWhileBelow,
                    B::ActiveWhileBetween
                ],
                "{sensor:?}"
            );
            assert!(sensor.is_output(), "{sensor:?}");
            assert!(!sensor.is_input(), "{sensor:?}");
        }
        for sensor in [S::InputActive, S::InputSetControlRod, S::InputEjectWaste] {
            assert!(sensor.is_input(), "{sensor:?}");
            assert!(!sensor.is_output(), "{sensor:?}");
        }
        // A sensor refuses a behaviour it does not declare.
        assert!(!S::InputEjectWaste.accepts(B::ToggleOnPulse));
        assert!(S::InputEjectWaste.accepts(B::PerformOnPulse));
        assert!(!S::OutputFuelAmount.accepts(B::SetFromSignal));
    }

    #[test]
    fn the_reactor_and_turbine_sensor_sets_are_the_jars_own() {
        use RedstoneMachine as M;
        // Upstream has one sensor enum per machine; the shared ones are on both.
        for sensor in [
            RedstoneSensor::Disabled,
            RedstoneSensor::InputActive,
            RedstoneSensor::OutputEnergyAmount,
            RedstoneSensor::OutputCoolantAmount,
            RedstoneSensor::OutputVaporAmount,
        ] {
            assert!(sensor.fits(M::Reactor), "{sensor:?} on the reactor");
            assert!(sensor.fits(M::Turbine), "{sensor:?} on the turbine");
        }
        assert!(RedstoneSensor::InputSetControlRod.fits(M::Reactor));
        assert!(!RedstoneSensor::InputSetControlRod.fits(M::Turbine));
        assert!(RedstoneSensor::InputEngageCoils.fits(M::Turbine));
        assert!(!RedstoneSensor::InputEngageCoils.fits(M::Reactor));
        assert!(RedstoneSensor::OutputFuelAmount.fits(M::Reactor));
        assert!(!RedstoneSensor::OutputFuelAmount.fits(M::Turbine));
        assert!(RedstoneSensor::OutputRotorSpeed.fits(M::Turbine));
        assert!(!RedstoneSensor::OutputRotorSpeed.fits(M::Reactor));
    }

    #[test]
    fn the_reactor_output_sensors_read_the_machines_own_values() {
        let design = Design::try_new([3, 3, 3], 27, 1, 1, [1, 1, 1, 1]).expect("a reactor design");
        assert_eq!(design.energy_capacity(), 216_000);
        let mut reactor = Reactor::new();
        reactor.fuel = 3_000;
        reactor.waste = 1_000;
        reactor.energy = 108_000.0;
        reactor.reactor_heat = 300.9;
        reactor.fuel_heat = 1_234.9;
        let read = |sensor| {
            RedstoneSetting::new(sensor, RedstoneBehavior::ActiveWhileAbove, 0, 0)
                .reactor_output_value(&reactor, &design)
        };
        assert_eq!(read(RedstoneSensor::OutputFuelAmount), 3_000);
        assert_eq!(read(RedstoneSensor::OutputWasteAmount), 1_000);
        assert_eq!(
            read(RedstoneSensor::OutputCasingTemperature),
            300,
            "(int) getReactorHeatValue()"
        );
        assert_eq!(
            read(RedstoneSensor::OutputFuelTemperature),
            1_234,
            "(int) getFuelHeatValue()"
        );
        assert_eq!(
            read(RedstoneSensor::OutputFuelRichness),
            75,
            "fuel/(fuel+waste) = 3000/4000"
        );
        assert_eq!(
            read(RedstoneSensor::OutputEnergyAmount),
            50,
            "108000/216000 = 50%"
        );
        // An empty reactor is 0% rich, not a division by zero.
        let richness = RedstoneSetting::new(
            RedstoneSensor::OutputFuelRichness,
            RedstoneBehavior::ActiveWhileAbove,
            0,
            0,
        );
        assert_eq!(richness.reactor_output_value(&Reactor::new(), &design), 0);
    }

    #[test]
    fn the_reactors_coolant_and_vapor_sensors_read_only_an_active_machine() {
        let passive = Design::try_new([3, 3, 3], 27, 1, 1, [1, 1, 1, 1]).expect("a reactor design");
        let active = Design::try_new_cooled(
            [3, 3, 3],
            27,
            1,
            1,
            Moderation::air([1, 1, 1, 1], 1),
            ReactorVariant::Basic,
            true,
        )
        .expect("a cooled design");
        let mut reactor = Reactor::new();
        reactor.liquid = 700;
        reactor.gas = 300;
        let coolant = RedstoneSetting::new(
            RedstoneSensor::OutputCoolantAmount,
            RedstoneBehavior::ActiveWhileAbove,
            0,
            0,
        );
        let vapor = RedstoneSetting::new(
            RedstoneSensor::OutputVaporAmount,
            RedstoneBehavior::ActiveWhileAbove,
            0,
            0,
        );
        assert_eq!(
            coolant.reactor_output_value(&reactor, &passive),
            0,
            "IReactorReader.getCoolantAmount is 0 unless the reactor is active"
        );
        assert_eq!(vapor.reactor_output_value(&reactor, &passive), 0);
        assert_eq!(coolant.reactor_output_value(&reactor, &active), 700);
        assert_eq!(vapor.reactor_output_value(&reactor, &active), 300);
    }

    #[test]
    fn the_control_rod_input_actions_follow_upstreams_table() {
        let set = RedstoneSetting::new(
            RedstoneSensor::InputSetControlRod,
            RedstoneBehavior::SetFromSignal,
            50,
            10,
        );
        assert_eq!(set.input_action(15), InputAction::SetInsertion(50));
        assert_eq!(set.input_action(0), InputAction::SetInsertion(10));
        let level = RedstoneSetting::new(
            RedstoneSensor::InputSetControlRod,
            RedstoneBehavior::SetFromSignalLevel,
            0,
            0,
        );
        assert_eq!(level.input_action(15), InputAction::SetInsertion(100));
        assert_eq!(level.input_action(7), InputAction::SetInsertion(46));
        assert_eq!(level.input_action(0), InputAction::SetInsertion(0));
        let set_pulse = RedstoneSetting::new(
            RedstoneSensor::InputSetControlRod,
            RedstoneBehavior::SetOnPulse,
            30,
            0,
        );
        assert_eq!(set_pulse.input_action(15), InputAction::SetInsertion(30));
        assert_eq!(
            set_pulse.input_action(0),
            InputAction::None,
            "a pulse acts on the rising edge only"
        );
        let augment = RedstoneSetting::new(
            RedstoneSensor::InputSetControlRod,
            RedstoneBehavior::AugmentOnPulse,
            20,
            0,
        );
        assert_eq!(augment.input_action(15), InputAction::ChangeInsertion(20));
        assert_eq!(augment.input_action(0), InputAction::None);
        let reduce = RedstoneSetting::new(
            RedstoneSensor::InputSetControlRod,
            RedstoneBehavior::ReduceOnPulse,
            20,
            0,
        );
        assert_eq!(reduce.input_action(15), InputAction::ChangeInsertion(-20));
        assert_eq!(reduce.input_action(0), InputAction::None);
    }

    #[test]
    fn the_waste_input_ejects_on_a_perform_on_pulse() {
        let eject = RedstoneSetting::new(
            RedstoneSensor::InputEjectWaste,
            RedstoneBehavior::PerformOnPulse,
            0,
            0,
        );
        assert_eq!(eject.input_action(15), InputAction::EjectWaste);
        assert_eq!(
            eject.input_action(0),
            InputAction::None,
            "a pulse acts on the rising edge only"
        );
        // The behaviour is in the pulse family, as ToggleOnPulse is.
        assert!(RedstoneBehavior::PerformOnPulse.on_pulse());
        assert!(RedstoneBehavior::PerformOnPulse.is_input());
        assert!(!RedstoneBehavior::PerformOnPulse.is_output());
        for sensor in RedstoneSensor::ALL {
            if sensor != RedstoneSensor::InputEjectWaste {
                assert!(
                    !sensor.accepts(RedstoneBehavior::PerformOnPulse),
                    "{sensor:?}"
                );
            }
        }
    }

    #[test]
    fn a_reactor_redstone_port_is_a_shell_part() {
        let port = [0, 1, 0];
        let at = move |pos: [i32; 3]| -> Option<Part> {
            if pos == port {
                return Some(Part::RedstonePort);
            }
            match pos {
                [1, 1, 1] => Some(Part::FuelRod),
                [1, 2, 1] => Some(Part::ControlRod),
                [2, 1, 0] => Some(Part::Controller),
                _ => {
                    let within = (0..3).all(|axis| (0..3).contains(&pos[axis]));
                    let interior = (0..3).all(|axis| pos[axis] > 0 && pos[axis] < 2);
                    if within && !interior {
                        Some(Part::Casing)
                    } else {
                        None
                    }
                }
            }
        };
        let shape = check_shape(at, |_| None, [1, 1, 1]).expect("a 3x3x3 with a port forms");
        assert_eq!(shape.parts, 27);
        assert_eq!(shape.redstone_ports, vec![port]);
        assert!(shape.in_formation(port), "the port is a member");
        assert!(shape.in_formation([2, 1, 0]), "the controller is a member");
        assert!(!shape.in_formation([9, 9, 9]), "an unrelated block is not");
    }
}
