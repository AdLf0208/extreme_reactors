# Carried content

> **SDK layout (2026-11-18):** these files live at the port root as
> `assets/bigreactors/` and `data/bigreactors/` (plus `data/minecraft/tags/`)
> and are **inside the one `.hmod`** with the code. The retired `.hnmod`
> builder is in `ports/_shared/evidence/bigreactors/retired-tools/`.

Everything here comes out of the ATM10 jar
`ExtremeReactors2-1.21.1-2.4.28.jar` (MIT). Its `neoforge.mods.toml` says
`version="1.21.1-2.4.9"`, so the artefact is 2.4.9 despite the file name: that is
the version whose energizer has one passive power port (`notes.md`).

The energizer's own assets are copied byte for byte by
`tools/carry_content.py`; `--check` (the default) compares every carried file's
SHA-256 with its jar entry and fails on a difference:

```sh
python3 tools/carry_content.py --check   # prove every carried file
python3 tools/carry_content.py --write   # (re)extract them from the jar
```

The data files (`data/`, `assets/bigreactors/items/`, `lang/`) are written by
hand in 26.3's shape; the carry script covers the blockstates, models, item
models and textures.

## What is carried

| kind | files |
|---|---|
| blocks | reactor: `basic_reactorcasing`, `basic_reactorcontroller`, `basic_reactorfuelrod`, `basic_reactorcontrolrod`, `basic_reactorsolidaccessport`, `basic_reactorpowertapfe_active`, `basic_reactorglass`, `basic_reactorchargingportfe`, `reinforced_reactorcreativewatergenerator` (and the reinforced set, the reinforced active fluid port `reinforced_reactorfluidport_forge_active` included); energizer: `energizercasing`, `energizercell`, `energizercontroller`, `energizerpowerportfe`, `energizerchargingportfe`, `energizerstatus`; turbine: `basic_turbinecasing`, `basic_turbineglass`, `basic_turbinecontroller`, `basic_turbinerotorbearing`, `basic_turbinerotorshaft`, `basic_turbinerotorblade`, `basic_turbinefluidport_forge_active`, `basic_turbinepowertapfe_active`, `basic_turbinechargingportfe`, `basic_turbineredstoneport`, `basic_turbinecreativesteamgenerator` and the `reinforced_turbine*` set of the same roles (0.2.27) |
| items | `yellorium_ingot`, `graphite_ingot`, `energizerpowerport_fe`, `energizerchargingport_fe` and `energizerstatus` (the ports' item ids; the block ids have no underscore, as in the jar), and the ten fluid buckets `yellorium_bucket`, `cyanite_bucket`, `blutonium_bucket`, `magentite_bucket`, `verderium_bucket`, `rossinite_bucket`, `cryomisi_bucket`, `tangerium_bucket`, `redfrigium_bucket`, `steam_bucket` (0.2.33) |
| assets | the jar's blockstates and block models, their textures, 26.3 item definitions in `assets/bigreactors/items/`, `lang/en_us.json` (only the carried names), a creative tab |
| data | `horizon/block/*.json` (templates), `horizon/item/*.json`, each carried block's loot table and the jar's crafting recipe (the graphite and raw yellorium smelting/blasting recipes included), `data/minecraft/tags/block/mineable/pickaxe.json` and `needs_stone_tool.json` |

## Patches the carry applies (1.21.1 → 26.3)

- **Loot tables**: a pool's `"conditions": [{ "condition": "…" }]` becomes the
  singular `"condition": { "type": "…" }` (the vanilla 26.3 shape), and the
  `random_sequence` field is dropped.
- **Recipes**: `{"tag": "c:ingots/iron"}` becomes `"minecraft:iron_ingot"` (see
  below), and `{"item": "x"}` becomes `"x"` (26.3's ingredient form).
- **Item models**: the 1.21.1 `models/item/*.json` are kept as the model, and a
  26.3 item definition is added beside them in `assets/bigreactors/items/`.
- **Block templates** (the engine builds a mod block from a vanilla one):
  - casing/cell/fuel rod/control rod → `minecraft:iron_block` (a plain full
    block, no states, no block entity);
  - controller/access port/taps → `minecraft:beacon` (a block entity with a
    single empty blockstate variant).
  All keep upstream's hardness 3.0 / blast resistance 6.0 and the
  `minecraft:iron_block` sounds, and stack to 1.
- **Tool tags**: every carried block is in `minecraft:mineable/pickaxe` and
  `minecraft:needs_stone_tool`. Without the first, `requires_tool` makes a
  player's break harvest nothing (the loot phase caught it); the second matches
  the iron-block tier.

## Why the recipes use direct ids, not `c:` tags

The jar's recipes name NeoForge's common tags (`c:ingots/iron`,
`c:storage_blocks/gold`, `c:dusts/glowstone`, `c:sands/colorless`, …). Horizon
mounts **only the package's own namespace** as content (`data/bigreactors/`), so
those tags never resolve and the recipes cannot match. The port therefore
expresses the same ingredients with direct item ids:

| tag | direct id | difference |
|---|---|---|
| `c:ingots/iron`, `c:ingots/gold` | `minecraft:iron_ingot`, `minecraft:gold_ingot` | none |
| `c:storage_blocks/gold` | `minecraft:gold_block` | none |
| `c:dusts/glowstone`, `c:dusts/redstone` | `minecraft:glowstone_dust`, `minecraft:redstone` | none |
| `c:gems/diamond` | `minecraft:diamond` | none |
| `c:glass_blocks` | `minecraft:glass` | coloured glass is not accepted |
| `c:chests/wooden` | `minecraft:chest` | a trapped chest is not accepted |
| `c:sands/colorless` | `minecraft:sand` | red sand is not accepted |
| `c:ingots/graphite`, `c:ingots/yellorium` | `bigreactors:graphite_ingot`, `bigreactors:yellorium_ingot` | the port's own items |

## What is not carried, and why

- **`graphite_from_coalblock`** (smelting and blasting) and the two graphite
  storage shapeless recipes: carried in 0.2.15 with `bigreactors:graphite_block`
  itself (coal block template, jar cube model/texture, loot, lang, tab, pickaxe
  tag). They were dropped in 0.2.2 as dead data while the block was not carried.
- **The cyanite storage recipes** (`cyanite_component_to_storage` and
  `cyanite_storage_to_component`, both shapeless): carried in 0.2.17 with
  `bigreactors:cyanite_block` itself, part for part the graphite pattern above
  (coal block template, jar cube model/texture, loot, lang, tab, pickaxe tag).
  The jar's fluidizer and reprocessor cyanite recipes are not carried (those
  machines are not ported).
- **The yellorium storage recipes** (`yellorium_component_to_storage` and
  `yellorium_storage_to_component`, both shapeless): carried in 0.2.18 with
  `bigreactors:yellorium_block` itself, part for part the graphite/cyanite
  pattern above (coal block template, jar cube model/texture, loot, lang, tab,
  pickaxe tag). The jar's fluidizer/reprocessor yellorium recipes are not
  carried (those machines are not ported).
- **The raw yellorium family** (`raw_yellorium` item, `raw_yellorium_block`,
  the two shapeless storage recipes and the smelting/blasting
  `yellorium_from_raw` recipes): carried in 0.2.19 (diamond-template item
  with the jar generated model/texture; coal-block-template block with the
  jar cube model/texture, loot, lang, tab, pickaxe tag). The jar's ore
  recipes (`yellorium_from_ore`) are not carried: yellorite ore/worldgen is
  not ported, so those recipes would be dead data.
- **The yellorite ores** (`yellorite_ore`, `deepslate_yellorite_ore`): carried
  in 0.2.34 (coal-ore template with the jar's own 3.0/3.0 strength and stone
  sounds, jar blockstates/models/animated textures and item models, item
  definitions, English names, creative-tab entries, pickaxe tag, the jar's
  needs_iron_tool tag for both, and loot tables in 26.3 shape:
  `alternatives[tool/can_silk_touch -> the block, otherwise raw_yellorium with
  apply_bonus ore_drops + explosion_decay]`). The jar's `yellorium_from_ore`
  smelting/blasting recipes are now carried too - their input exists - while
  the `c:ores/yellorite` block/item tags are dropped like every `c:` tag
  (Horizon mounts only the package's namespace); the worldgen landed in
  0.2.36 (below).
- **The anglesite and benitoite ores** (`anglesite_ore`, `benitoite_ore`):
  carried in 0.2.35 (coal-ore template with the jar's own 3.0/3.0 strength and
  stone sounds, jar blockstates/models/animated textures and item models, item
  definitions, English names, creative-tab entries, pickaxe tag, the jar's
  needs_iron_tool tag for both, and loot tables in 26.3 shape:
  `alternatives[tool/can_silk_touch -> the block, otherwise the crystal with
  apply_bonus ore_drops + explosion_decay]`). Their `c:ores/*` tags are
  dropped like every `c:` tag and its worldgen landed in 0.2.36 (below).
  Upstream drops 3-5 xp from
  these two ores (the `registerOreBlock(name, color)` overload); the pin gives a
  mod ore no xp (its break experience is name-based over vanilla ids), recorded
  as a deviation.
- **The blutonium storage pair** (`blutonium_ingot`, `blutonium_block`, and
  the shapeless `blutonium_component_to_storage` /
  `blutonium_storage_to_component` recipes): carried in 0.2.20 (diamond-
  template item with the jar generated model/texture; coal-block-template
  block with the jar cube model/texture, loot, lang, tab, pickaxe tag). The
  jar's reprocessor (`cyanite_to_blutonium`, `blutonium_to_ludicrite`) and
  fluidizer blutonium recipes are not carried (those machines are not
  ported); the blutonium fluid and bucket are carried since 0.2.33, and the
  ingot is give-able until the reprocessor exists, like the energizer cell.
- **The magentite storage pair** (`magentite_ingot`, `magentite_block`, and
  the shapeless `magentite_component_to_storage` /
  `magentite_storage_to_component` recipes): carried in 0.2.21 (diamond-
  template item with the jar generated model/texture; coal-block-template
  block with the jar cube model/texture, loot, lang, tab, pickaxe tag). The
  jar's fluidizer magentite recipes are not carried (the machine rows are
  a gap); the magentite fluid and bucket are carried since 0.2.33, and the
  ingot is give-able until the fluidizer/reprocessor rows exist, like the
  energizer cell.
- **The remaining reactant metals** (ludicrite, ridiculite, inanite,
  insanite) with diamond-template ingots and coal-block-template blocks, jar
  models/textures, loot, lang, tab and pickaxe tags — and **no crafting
  recipes**, because the jar carries none for these metals (only turbine
  recipes, and the turbine is not ported). The pairs are give-able until the
  reprocessor/fluidizer exist, like the energizer cell.
- **The energizer's energy cell and energy core recipes**: carried in 0.2.23
  with `anglesite_crystal`, `benitoite_crystal` and `energycore` themselves
  (diamond-template items, jar generated models/textures, lang, tab). The
  recipes use direct ids for the jar's `c:storage_blocks/*` tags
  (`minecraft:gold_block`, `minecraft:iron_block`, `minecraft:redstone_block`,
  `bigreactors:magentite_block`), following the direct-id precedent. The
  anglesite/benitoite ore blocks landed in 0.2.35 and their worldgen in 0.2.36
  (below).
- **The ore worldgen** (`worldgen/feature/`, `worldgen/placed_feature/`,
  `neoforge/biome_modifier/`): carried in 0.2.36. The jar's four configured
  features (`minecraft:ore`, size 9, no air-exposure discard) target
  `minecraft:stone_ore_replaceables` (yellorite), `minecraft:deepslate_ore_replaceables`
  (deepslate yellorite), `c:end_stones` (anglesite) and `c:netherracks`
  (benitoite); the two `c:` targets become `minecraft:block_match` on
  `minecraft:end_stone` / `minecraft:netherrack`, exactly what those NeoForge
  convention tags hold. The four placed features keep the jar's count
  (5/3/10/10), `in_square` and height range, with the jar's three-anchor
  height objects normalized to the `absolute` anchor the pin resolves, plus
  26.3's trailing `minecraft:biome` filter. The jar's biome modifiers use its
  own `bigreactors:oregen_*` types (`OreBiomeModifier`, which appends the
  placed feature to `UNDERGROUND_ORES` for its biomes); the pin reads only
  `neoforge:add_features`, so they are rewritten to
  `add_features` with the same biome tag (`#minecraft:is_overworld`,
  `#minecraft:is_nether`, `#minecraft:is_end`) and step.
- **Blockstates with properties** (the controller's on/off and facing, the
  access port's in/out, the fuel rod's `axis`): the slice keeps one state per
  block, so the state matrix those need is a gap.
- **The computer port**: another slice, blocked
  (`blocked(computer-peripheral-surface)`). The fluids landed in 0.2.33 and the
  ore worldgen in 0.2.36 (above). The carried history of the reactor's shell
  parts: the reactor glass blocks were carried in 0.2.11 and the reactor
  charging ports in 0.2.12 as same-variant shell parts; their jar recipes
  use `minecraft:glass` for the `c:glass_blocks` tag, per the table above.
  The energizer charging port followed in 0.2.13 as an energizer shell part
  with the same 1in/1out container; its jar recipe's `c:ingots/iron` and
  `c:storage_blocks/redstone` become direct ids. The energizer status display
  followed in 0.2.14: the jar carries its loot table, English name and tags
  but no blockstate, model or recipe (the energizer model builder falls back
  to the casing model), so it reuses the already-carried `casing_00_single`
  model and has no recipe - it is give-able until one exists upstream. The
  reactor's **creative water generator** was carried in 0.2.31 as a reinforced
  shell part: jar blockstate/model/texture and item model, block declaration,
  item definition, loot table, English name, creative-tab entry and pickaxe
  tag, with **no recipe** (the jar carries none; the block is give-able like
  the energizer cell). It fills the reactor's coolant tank 1,000 mB a tick
  while the reactor is on.
- **The Patchouli guide book** (`assets/bigreactors/patchouli_books/`):
  Patchouli is not ported.

## The reprocessor (0.2.24)

The eight reprocessor blocks (`reprocessorcasing`, `reprocessorglass`,
`reprocessorcontroller`, `reprocessorwasteinjector`, `reprocessorfluidinjector`,
`reprocessoroutputport`, `reprocessorpowerport`, `reprocessorcollector`) are
carried from the same jar by `tools/carry_content.py` (`--check` proves each
file): their blockstates (the glass one written by hand as the single
`glass_c0` form, the reactor glass precedent), one block model each, the item
models and the block textures. The item definitions, block declarations (beacon
template for the five functional parts, iron block for casing/glass/collector),
loot tables (each dropping itself), lang, creative-tab entries, pickaxe tags and
the eight crafting recipes are written by hand in 26.3's shape. The
`energycore`/`energizercell` recipes were already carried in 0.2.23.

The jar's five reprocessor processing rows are machine recipes, not crafting
recipes: this port carries the water row in `src/runtime.rs` (`REPROCESSOR_RECIPES`)
and records the other four as `blocked(fluidizer-fluids)` in `notes.md`; the
pin has no host query for a machine's own recipe list.

## The fluidizer (0.2.25)

The seven fluidizer blocks (`fluidizercasing`, `fluidizerglass`,
`fluidizercontroller`, `fluidizersolidinjector`, `fluidizerfluidinjector`,
`fluidizeroutputport`, `fluidizerpowerport`) are carried from the same jar by
`tools/carry_content.py` (`--check` proves each file): their blockstates (the
glass one written by hand as the single `glass_c0` form, the reactor glass
precedent), one block model each, the item models and the block textures. The
item definitions, block declarations (beacon template for the five functional
parts, iron block for the casing, glass for the glass), loot tables (each
dropping itself), lang, creative-tab entries, pickaxe tags and the seven
crafting recipes are written by hand in 26.3's shape.

The jar's fluidizer processing rows are machine recipes, not crafting recipes:
this port carries the eight solid rows and the four distinct solid mixing rows
in `src/runtime.rs` (`FLUIDIZER_SOLID_RECIPES`, `FLUIDIZER_MIXING_RECIPES`) and
records the four fluid mixing rows as not carried in `notes.md` (a gap of
its own; since 0.2.33 the mod's fluids have bucket items that could feed the
fluid injectors). The mod's own ten fluids are declared as world fluids by the
port's `register` hook (0.2.33) so its tanks can hold them and their blocks and
buckets exist.

## The fluid access port (0.2.32)

`reinforced_reactorfluidaccessport` is the reactor's fuel-injection port
(`ReactorPartType.FluidAccessPort`; the jar registers no basic one). Its
blockstate, block model, item model and block texture are carried from the
same jar by `tools/carry_content.py` (`--check` proves each file; the jar's
`_out`/`_connected` models and textures are unreferenced by any carried JSON
and are left out). The item definition, block declaration (iron block
template), loot table (dropping itself; upstream copies the port's tank
component onto the drop, which this port has no item component for), lang,
creative-tab entry, pickaxe tag and the jar's steel-free crafting recipe
(iron block variant; the primary recipe is gated on `c:ingots/steel`, which
this package has no member for) are written by hand in 26.3's shape.

The port's two 8,000 mB tanks (`invin` fuel, `invout` waste) are its own block
entity data; the input face exposes the fuel tank and the output face the
waste tank, and the reactor's master tick pulls fuel from the former and ejects
waste into the latter. The fuel tank is seeded in the harness with `/data`
because the port's bucket items arrived later (0.2.33, below); a pipe or a
bucket fills it now.

## The mod's world fluids and buckets (0.2.33)

The jar's ten fluids now exist in the world: `yellorium`, `cyanite`, `blutonium`,
`magentite`, `verderium`, `rossinite`, `cryomisi`, `tangerium`, `redfrigium` and
`steam` (`Content.Fluids`). Each is declared with `Registrar::declare_world_fluid`
in the port's `register` hook (water's flow defaults: tick delay 5, one lost per
block, slope search 4, no source conversion, bucket registered), which the pin
turns into a fluid block, its flowing form and its `<name>_bucket` item. The
block is `bigreactors:<name>`, not the jar's `<name>_fluid`: the pin derives the
world block's id from the fluid (`FluidLook::world_block`).

The look of each fluid is `data/bigreactors/horizon/fluid/<name>.json`, written
by hand: no sprite (the jar's render properties use water's textures,
`ReactorFluidRenderProperties` with `CommonConstants.FLUID_TEXTURE_*_WATER`) and
the jar's tint (`0xff000000 | colour` from `ReactorFluidType.of`): the reactants'
colours from `Reactants` (`yellorium` 0xc6ba54, `cyanite` 0x5387b7,
`blutonium` 0x17179c, `magentite` 0xe41de4, `verderium` 0x00ff00, `rossinite`
0xff0000), `cryomisi` 0xf5002d, `tangerium` 0xcf463b, `redfrigium` 0xfcb3c1, and
steam untinted (its plain `FluidType` has no tint). The English names are the
jar's (`fluid.bigreactors.*`, `item.bigreactors.*_bucket`), the ten buckets are
in the creative tab, and each bucket has an item definition drawing
`bigreactors:item/fluid_bucket` (a vanilla bucket texture; the jar's
`neoforge:fluid_container` bucket models are not carryable, so the per-fluid
bucket tint is a recorded gap).

The world blocks use the water template with no item (as the jar's `LiquidBlock`s
have none), and the jar's `*_fluid` blockstates are not carried: they name
`minecraft:block/water` for a block id this port does not have.
