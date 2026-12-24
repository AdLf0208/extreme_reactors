#!/usr/bin/env bash
# In-game check for Extreme Reactors: slice 1 (the basic passive reactor) and
# slice 2 (the energizer), with every carried recipe, block and loot table
# exercised as the parity rule (AGENTS.md, 2026-11-20) requires.
#
# Every mod command is typed with `ctl chat "/cmd"` because `ctl command` runs
# the console path and bypasses the `run_mod_command` hook. The leg launches
# `--offscreen` (not `--headless`): `click-slot`, which the crafting phase needs,
# requires a renderer.
#
# The package is one flat `.hmod` (`horizon-mod.toml`, `src/`, `assets/`,
# `data/`) that the launcher compiles into the game:
#
#   ports/tools/gh-slice.sh (hosted) bigreactors
#
# The End, in the void: an empty level with no ambient item entities. A stone
# floor at y=100, air above it.
#
# Default run:
#  A  content: every carried block and item is give-able and place-able, an
#     unknown id is refused, and the `c:` tags the recipes use resolve;
#  B  recipes: all nine carried shaped recipes craft in a real table with their
#     declared id and count, ingredients consumed, and two wrong-ingredient
#     controls leave the result empty; the four graphite smelting/blasting
#     recipes cook in a furnace and a blast furnace; the cyanite storage
#     block (0.2.17) crafts from 9 cyanite ingots and unpacks to 9
#     (SELFTEST=1 flips the compression expectation, naming result slot 200);
#  C  loot: one of every block drops itself when broken in survival;
#  D  reactor: the book's 3x3x3 forms, 4 ingots become 4,000 mB, the upstream
#     trajectory (8,026 FE at t=100), 126.8 FE/t and 0.028 mB/t steady, the tap
#     carries the FE, and controls for no fuel, off and unformed;
#  E  energizer: a 3x3x3 forms with one cell and the jar's per-block capacity; it
#     refuses FE while off; switched on, the reactor's tap charges it; its output
#     port moves the FE into the reactor (a receive face); a 5x5x5 holds 27x;
#     air interior and no controller do not form; switched off, it stops pushing;
#     an unrelated break leaves its readout unchanged while a broken shell is
#     re-proven and forms again when the casing is replaced.
#  F  tick budget (0.2.4): one energizer serves two adjacent reactors; a tick that
#     invalidates five machines runs at most the budgeted four fresh scans (the
#     status readout's `scans=`); a status read outside a tick is still one free
#     scan; every machine forms again when its casing is replaced.
#  J  one master per reactor (0.2.7): a 3x3x3 with two controllers simulates
#     once — the steady rate (reactor + tap + the energizer sink that drains
#     the tap) stays ~126.8 FE/t and the fuel burn ~0.028 mB/t, read from both
#     controllers. The delivered 0.2.6 package fails the same assertion at
#     ~253.6 FE/t, and SELFTEST=master-per-reactor flips the window to the
#     doubled rate so the assertion fails on this package too.
#  K  control-rod insertion (0.2.8): a fresh 3x3x3 at 4,000 mB — insertion 50
#     steady at the unit-test-predicted ~90.3 FE/t with halved fuel burn,
#     insertion 100 burns no fuel while stored heat radiates away (heats and
#     the decaying FE tail parsed from status), insertion 0 reproduces
#     126.8 FE/t. The delivered 0.2.7 package (no insertion field, command
#     ignored) fails the 50% rate assertion at ~126.8 FE/t, and
#     SELFTEST=insertion flips the 50% window to the retracted rate.
#  L  solid moderators (0.2.9): a 5x3x5 with one fuel rod (4,000 mB) — the
#     smallest geometry whose radiation crosses interior moderator cells in
#     all four directions (a 3x3x3 interior is the fuel rod alone) — measures
#     the air-only rate first (predicted 145.80 FE/t), then the eight
#     interior neighbours become iron blocks and the rate must hit the
#     unit-test-predicted moderator values (~295.4 FE/t, same fuel burn).
#     The delivered 0.2.8 package refuses the iron interior outright
#     (InsideIsNotEmpty) and fails the moderator assertion;
#     SELFTEST=moderators flips the iron window to the air rate.
#  M  reinforced variant (0.2.10): a reinforced 3x3x3 at 4,000 mB — capacity
#     30,000 x 27 x 1.0 = 810,000 FE parsed from status, steady rate/burn/heats
#     at the unit-test-predicted reinforced values (~158.5 FE/t, heats
#     426.3/2084.8, same burn as basic), variant field reinforced. The basic
#     3x3x3 in the same run still reproduces 126.8 FE/t (phases D/J/K). The
#     delivered 0.2.9 package fails here: its reinforced block ids are unknown.
#     SELFTEST=reinforced flips the rate window to the basic band.
#  N  reactor glass (0.2.11): a basic 3x3x3 with a glass panel in its south
#     face forms at 27 parts, capacity 216000 parsed, steady 126.8 FE/t; a
#     reinforced glass panel in a reinforced shell reads 810000 at the
#     reinforced steady rate; wrong-variant glass in the panel and glass in
#     the interior each refuse with the exact unformed readout, and the
#     shell forms again when the right block returns. The delivered 0.2.10
#     package fails here: its glass ids are unknown.
#     SELFTEST=glass flips the basic rate window to the reinforced band.
#  O  charging ports (0.2.12): basic and reinforced 3x3x3 shells with a
#     charging port in place of the tap form at the unchanged capacities
#     (216000 / 810000 parsed, "charging ports 1"), wrong-variant charging
#     ports are refused and restore. A stone in the input slot takes no FE
#     and a right-click ejects it to the output slot. Exact charge increments
#     (basic 250 FE/t, reinforced 25,000 FE/t, parsed from the item's own
#     energy readout before/after, and a full item ejecting at exactly its
#     capacity) run only in the harness game, whose copy registers a battery
#     item the shipped package does not carry (tools/make_harness_battery.py).
#     The delivered 0.2.11 package fails here: its charging-port ids are
#     unknown. SELFTEST=chargingports flips the basic rate to the reinforced
#     rate.
#  P  energizer charging port (0.2.13): a 3x3x3 energizer with a charging
#     port in place of a casing block forms at one cell and the unchanged
#     capacity (683212743470724 FE parsed, "charging ports 1"); a reactor
#     charging port in its shell and a charging port in its interior are
#     refused and restore. A stone in the input slot takes no FE and a
#     right-click ejects it. The exact fill runs only in the harness game:
#     the gate rate is WideAmount.MAX_VALUE (no finite cap), so with the
#     energizer charged past the battery's capacity and then cut off from
#     its tap, a battery inserted while the energizer is off reads exactly
#     0 FE, and one active tick fills it to exactly 600000 FE, ejects it,
#     and drops the energizer buffer by exactly 600000 FE (all parsed).
#     The delivered 0.2.12 package fails here: its energizer charging-port
#     id is unknown. SELFTEST=energizerport flips the rate to a finite
#     250 FE/t expectation.
#  Q  energizer status display (0.2.14): a 3x3x3 energizer with a status
#     display in place of a casing block forms at one cell and the unchanged
#     capacity (683212743470724 FE parsed, "status displays 1"); a reactor
#     charging port in its shell and a status display in its interior are
#     refused and restore. /bigreactors status on the display reads the
#     master's exact energy/capacity/active: 0 FE before a charge from a
#     reactor tap, and after the tap is cut and the energizer switched off
#     exactly the controller's frozen values (parsed from both lines).
#     The delivered 0.2.13 package fails here: its energizerstatus id is
#     unknown. SELFTEST=energizerstatus expects the charged display to
#     read 0 FE.
#  V  the turbine and the reactor's active (steam) mode (0.2.26): a 5x5x5
#     turbine forms from its own blocks with three shafts, four blades and
#     four iron coils; the controller switches it on and the bearing engages
#     the inductor; a reinforced reactor with an active fluid port runs in
#     steam mode, takes twelve water buckets and boils them; the port (set to
#     output) pushes the steam into the turbine, whose rotor speed and FE rise
#     from zero, and the power tap holds FE. SELFTEST=turbine expects both to
#     stay zero (which must fail).
#     V3b (evidence-only): a redstone port in that active reactor's shell reads
#     its coolant (water) and vapor (steam) tanks at their settled values - the
#     lit band at the status value and a dark control far above it, for both.
#     SELFTEST=coolant expects the coolant band dark (which must fail).
#  W  the reinforced turbine variant and the remaining parts (0.2.27): a 7x5x5
#     reinforced turbine forms as variant reinforced at 2,780,000 FE (139 parts
#     x 20,000 x 1.0) and a 50,000,000 FE/t extraction rate, against the basic
#     turbine's 840,000 and 50,000 in the same run; a reinforced active reactor
#     feeds it steam and its reinforced tap buffers at 50,000,000; the
#     charging port is a part and reports 25,000 FE/t and ejects a stone to its
#     output; a creative steam generator fills a closed 3x3x3 turbine's
#     13,000 mB tank with no reactor at all. SELFTEST=variant expects the
#     reinforced capacity to equal the basic one (which must fail).
#  X  the redstone port (0.2.28, extended 0.2.29): a spinning turbine's port
#     drives its comparator, wire and lamp from every output sensor (rotor
#     speed, energy percentage, coolant and vapor amounts) and its input
#     sensors drive the active switch, the bearing's inductor and the saved
#     flow-regulator rate (signal, signal level, rising-edge augment/reduce).
#     SELFTEST=redstone flips the port's first output assertion.
#  AB the mod's fluid blocks and buckets: the ten world fluids are declared with
#     their buckets (all ten bucket items are give-able in phase A); a yellorium
#     bucket places bigreactors:yellorium on a stone face (the frame is captured
#     in this leg), an empty bucket collects the source back, an empty bucket on
#     stone places nothing, and every one of the ten buckets places its own fluid
#     block.
#     SELFTEST=fluids expects the placed fluid to be air (which must fail).
#  AC the yellorite ore blocks: yellorite_ore and deepslate_yellorite_ore are
#     placed and read back, then broken in survival with an iron pickaxe (the
#     jar puts both in needs_iron_tool) and the parsed reply must hold at least
#     one bigreactors:raw_yellorium each - the jar's
#     alternatives[silk_touch -> the block, otherwise raw_yellorium with fortune
#     ore_drops + explosion_decay]. The control breaks plain stone with the
#     same pickaxe: it drops cobblestone (26.3's stone table) and no raw
#     yellorium, so the ore assertion cannot pass vacuously.
#     SELFTEST=ore expects the ore to drop no raw yellorium (which must fail).
#  AD the anglesite and benitoite ore blocks: the same shape one family on -
#     anglesite_ore and benitoite_ore are placed and read back, then broken in
#     survival with an iron pickaxe (the jar puts both in needs_iron_tool) and
#     the parsed reply must hold at least one bigreactors:anglesite_crystal /
#     bigreactors:benitoite_crystal - the jar's
#     alternatives[silk_touch -> the block, otherwise the crystal with fortune
#     ore_drops + explosion_decay]. A second stone control drops cobblestone and
#     no crystal.
#     SELFTEST=ores2 expects anglesite_ore to drop no anglesite crystal (which
#     must fail).
#  AE ore worldgen: the four carried ore features generate in fresh chunks -
#     the configured feature places its blob on command, and a generated
#     overworld chunk holds yellorite and deepslate yellorite, a nether chunk
#     benitoite and the end island anglesite.
#     SELFTEST=worldgen expects the overworld chunk to hold no yellorite
#     (which must fail).
#
# SELFTEST=1 flips the reactor's trajectory assertion; NEGATIVE=1 flips the
# energizer's capacity assertion; PEAK_NEGATIVE=1 expects one fresh scan past the
# budget. Each must FAIL (EXIT:1), proving the assertion can.
set -Eeuo pipefail
export LC_ALL=C

SCRIPT_DIR=$(cd "$(dirname "$0")" && pwd)
PORT=${PORT:-$(dirname "$SCRIPT_DIR")}
CLONE=${CLONE:-$(cd "$(dirname "$PORT")/.." && pwd)}
PIN_BIN=$CLONE/ports/_shared/bin/horizon-ee172b7
CTL=${CTL:-$PIN_BIN/horizon-ctl}
GAME=${GAME:-}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.4.1}}
SOCK=${SOCK:-/tmp/opencode/bigreactors-e2e.sock}
SELFTEST=${SELFTEST:-0}
NEGATIVE=${NEGATIVE:-0}
PEAK_NEGATIVE=${PEAK_NEGATIVE:-0}
KEEP=${KEEP:-0}
WORLD=BigReactorsE2E

# The reactor, in the End's void. `X0,Y0,Z0` is the shell's near corner.
X0=100
Y0=101
Z0=0
# The controller sits on the reactor's south-east edge so the energizer's output
# port can stand against it: the reactor's controller is a receive face.
CONTROLLER="$((X0 + 2)) $((Y0 + 1)) $Z0"
PORT_AT="$((X0 + 2)) $((Y0 + 1)) $((Z0 + 1))"
TAP="$((X0 + 1)) $((Y0 + 1)) $Z0"
FUEL_ROD="$((X0 + 1)) $((Y0 + 1)) $((Z0 + 1))"
CONTROL_ROD="$((X0 + 1)) $((Y0 + 2)) $((Z0 + 1))"

# Energizer A sits against the reactor's tap (input) and its controller (output).
EA_X0=$X0
EA_Z0=-3
EA_CONTROLLER="$X0 $((Y0 + 1)) $((EA_Z0 + 1))"
EA_PORT_IN="$((X0 + 1)) $((Y0 + 1)) $((EA_Z0 + 2))"
EA_PORT_OUT="$((X0 + 2)) $((Y0 + 1)) $((EA_Z0 + 2))"
# Energizer C: a 5x5x5 with a 3x3x3 interior of 27 cells.
EC_X0=110
EC_Y0=$Y0
EC_Z0=0
EC_CONTROLLER="$EC_X0 $((EC_Y0 + 1)) $((EC_Z0 + 2))"
EC_PORT="$((EC_X0 + 4)) $((EC_Y0 + 1)) $((EC_Z0 + 2))"

# Reactor B: a second reactor against the energizer's west face, so one energizer
# tick asks two machines for their capacity (the reviewer's "multiple adjacent
# machines").
EB_X0=$((X0 - 3))
EB_Z0=$((EA_Z0 - 2))
EB_CONTROLLER="$((EB_X0 + 2)) $((Y0 + 1)) $((EB_Z0 + 2))"
EB_PORT="$EB_X0 $((Y0 + 1)) $((EB_Z0 + 1))"
EB_FUEL_ROD="$((EB_X0 + 1)) $((Y0 + 1)) $((EB_Z0 + 1))"
EB_CONTROL_ROD="$((EB_X0 + 1)) $((Y0 + 2)) $((EB_Z0 + 1))"
# The energizer's second output port, against reactor B's controller.
EA_PORT_OUT2="$X0 $((Y0 + 1)) $EA_Z0"

# The tick-budget row: five energizer+reactor units in a line, far from every other
# machine, so one fill can invalidate all five reactors in a single tick.
F2_Y0=$Y0
F2_Z0=-18
F2_X0=100
F2_UNITS=5
# Fresh formation scans one level tick may run (`SCANS_PER_TICK` in src/lib.rs).
SCANS_PER_TICK=4

# The content grid, the crafting table and the furnaces.
CONTENT_Z=10
TABLE_AT="118 101 $CONTENT_Z"
FURNACE_AT="122 101 18"
BLAST_AT="125 101 18"
LOOT_Z=14

command -v jq >/dev/null || { echo "missing jq (every assertion parses a ctl reply)" >&2; exit 1; }
[ -n "$GAME" ] || { echo "set GAME=<horizon-client the launcher built with this .hmod>" >&2; exit 1; }
[ -x "$CTL" ] || { echo "missing horizon-ctl: $CTL" >&2; exit 1; }
[ -x "$GAME" ] || { echo "missing horizon-client: $GAME" >&2; exit 1; }
[ -d "$RES/assets" ] || { echo "missing prepared resources: $RES" >&2; exit 1; }

SCRATCH=$(mktemp -d /tmp/opencode/bigreactors-home.XXXXXX)
export HORIZON_HOME=$SCRATCH/game
export HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data
export XDG_CONFIG_HOME=$SCRATCH/config
export HORIZON_NO_AUDIO=1
mkdir -p "$(dirname "$SOCK")" "$XDG_CONFIG_HOME"
rm -f "$SOCK"

ctl() { "$CTL" --socket "$SOCK" "$@"; }
say() { ctl chat "/$1" >/dev/null; }
fail() { ctl logs --lines 80 >&2 || true; echo "FAIL: $*" >&2; exit 1; }

cleanup() {
    status=$?
    ctl quit >/dev/null 2>&1 || true
    sleep 1
    if [ "$KEEP" = 1 ]; then
        echo "kept scratch: $SCRATCH" >&2
    else
        rm -rf "$SCRATCH" 2>/dev/null || true
    fi
    echo "EXIT:$status"
}
trap cleanup EXIT

launch() {
    rm -f "$SOCK"
    cd "$SCRATCH"
    ctl launch --game "$GAME" --world "$WORLD" --seed 20261105 --creative --offscreen \
        --wait --resources "$RES" || {
        echo "launch failed; the game log:" >&2
        tail -n 150 "$HORIZON_HOME/logs/latest.log" >&2 2>/dev/null || true
        return 1
    }
    ctl wait-ready 120
    ctl wait 40
}

block_name() { ctl block "$1" "$2" "$3" | jq -r '.name // .block // empty'; }
end() { ctl command "execute in minecraft:the_end run $1"; }

# A stone floor at y=100 in the End's void, clear air above it.
arena() {
    ctl command "execute in minecraft:the_end run tp @s 99.5 104 1.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block 95 100 -24 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the End arena chunk never loaded"
    # x to 152: the content/loot block rows now run to x149 (0.2.22), past the
    # old 146 edge where the loot-phase teleport stood over the void.
    end "fill 95 100 -24 152 100 24 minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    end "fill 95 101 -24 152 112 24 minecraft:air" >/dev/null
    ctl wait 6 >/dev/null
    end "kill @e[type=!player]" >/dev/null
    # Peaceful, so no Enderman can kill the player mid-phase: it happened twice
    # in the loot phase (runs 49847830028, 49874995902), aborting the whole run.
    # No phase of this mod asserts on hostile mobs or player damage.
    ctl command "difficulty peaceful" >/dev/null
    # The End's dragon fight keeps making dragons (`findOrCreateDragon`), and
    # one killed the player mid-craft in run 50991255126: resistance V for the
    # run makes the player immune to its magic. No phase asserts on player
    # damage or health.
    ctl command "effect give @s minecraft:resistance infinite 4 true" >/dev/null
    end "tp @s 99.5 101 1.5" >/dev/null
    ctl wait 20
    [ "$(block_name 95 100 -24)" = "minecraft:stone" ] || fail "the arena floor is not stone"
    [ "$(block_name 95 101 -24)" = "minecraft:air" ] || fail "the arena air above the floor is not air"
}

place() { # place X Y Z BLOCK
    end "setblock $1 $2 $3 $4" >/dev/null
    ctl wait 2
    [ "$(block_name "$1" "$2" "$3")" = "$4" ] || fail "expected $4 at $1,$2,$3, got '$(block_name "$1" "$2" "$3")'"
}

fill_box() { # fill_box X0 Y0 Z0 X1 Y1 Z1 BLOCK
    end "fill $1 $2 $3 $4 $5 $6 $7" >/dev/null
    ctl wait 2
}

# The book's first reactor: 27 blocks, the six kinds this package carries.
build_reactor() {
    local y
    for y in "$Y0" $((Y0 + 1)) $((Y0 + 2)); do
        fill_box "$X0" "$y" "$Z0" "$((X0 + 2))" "$y" "$((Z0 + 2))" bigreactors:basic_reactorcasing
    done
    place $CONTROLLER bigreactors:basic_reactorcontroller
    place $PORT_AT bigreactors:basic_reactorsolidaccessport
    place $TAP bigreactors:basic_reactorpowertapfe_active
    place $FUEL_ROD bigreactors:basic_reactorfuelrod
    place $CONTROL_ROD bigreactors:basic_reactorcontrolrod
    ctl wait 4
}

# A 3x3x3 energizer shell with one cell; the caller places the controller and ports.
build_energizer3() { # X0 Y0 Z0
    local x0=$1 y0=$2 z0=$3 y
    for y in "$y0" $((y0 + 1)) $((y0 + 2)); do
        fill_box "$x0" "$y" "$z0" "$((x0 + 2))" "$y" "$((z0 + 2))" bigreactors:energizercasing
    done
    place "$((x0 + 1))" "$((y0 + 1))" "$((z0 + 1))" bigreactors:energizercell
    ctl wait 4
}

# A 5x5x5 energizer: shell, 27 cells.
build_energizer5() { # X0 Y0 Z0
    local x0=$1 y0=$2 z0=$3 y
    for y in "$y0" $((y0 + 1)) $((y0 + 2)) $((y0 + 3)) $((y0 + 4)); do
        fill_box "$x0" "$y" "$z0" "$((x0 + 4))" "$y" "$((z0 + 4))" bigreactors:energizercasing
    done
    fill_box "$((x0 + 1))" "$((y0 + 1))" "$((z0 + 1))" "$((x0 + 3))" "$((y0 + 3))" "$((z0 + 3))" bigreactors:energizercell
    ctl wait 4
}

# Right-click a block's face from a spot a player can stand in (the GUI button
# upstream has): the face matters, because a controller between two machines is only
# reachable from the side it does not share.
click_from() { # PX PY PZ X Y Z FACE
    local reply
    end "tp @s $1 $2 $3" >/dev/null
    ctl wait 5
    ctl look-at-block $4 $5 $6 $7 >/dev/null 2>&1 || true
    if ! reply=$(ctl interact $4 $5 $6 $7 2>&1); then
        echo "  interact reply: $reply" >&2
        fail "the block at $4,$5,$6 did not take a right click on its $7 face"
    fi
    ctl wait 5
}

# One tick-budget unit: a 3x3x3 reactor whose tap charges a 3x3x3 energizer behind it,
# and that energizer's output port pushes back into the reactor's controller. The push
# is the capability call whose capacity query this phase bounds.
build_unit() { # X0 Y0 Z0  (the reactor spans X0..X0+2, Z0..Z0+2; the energizer Z0-3..Z0-1)
    local x0=$1 y0=$2 z0=$3 y
    for y in "$y0" $((y0 + 1)) $((y0 + 2)); do
        fill_box "$x0" "$y" $((z0 - 3)) "$((x0 + 2))" "$y" $((z0 - 1)) bigreactors:energizercasing
    done
    place "$((x0 + 1))" "$((y0 + 1))" $((z0 - 2)) bigreactors:energizercell
    place "$((x0 + 1))" "$((y0 + 1))" $((z0 - 3)) bigreactors:energizercontroller
    # The ports sit on the shared face's two outer corners, so each machine's
    # controller keeps a free side a player can click.
    place "$((x0 + 2))" "$((y0 + 1))" $((z0 - 1)) bigreactors:energizerpowerportfe
    place "$x0" "$((y0 + 1))" $((z0 - 1)) bigreactors:energizerpowerportfe
    for y in "$y0" $((y0 + 1)) $((y0 + 2)); do
        fill_box "$x0" "$y" "$z0" "$((x0 + 2))" "$y" $((z0 + 2)) bigreactors:basic_reactorcasing
    done
    place "$x0" "$((y0 + 1))" "$z0" bigreactors:basic_reactorcontroller
    place "$((x0 + 2))" "$((y0 + 1))" "$z0" bigreactors:basic_reactorpowertapfe_active
    place "$((x0 + 2))" "$((y0 + 1))" $((z0 + 1)) bigreactors:basic_reactorsolidaccessport
    place "$((x0 + 1))" "$((y0 + 1))" $((z0 + 1)) bigreactors:basic_reactorfuelrod
    place "$((x0 + 1))" $((y0 + 2)) $((z0 + 1)) bigreactors:basic_reactorcontrolrod
    ctl wait 4
}

# status X Y Z: this block's status line, after a fresh reply arrives (the t=
# field makes each reply unique).
# status X Y Z: this block's status line, after a fresh reply arrives (the t=
# field makes each reply unique). A poll whose window holds no line for the position
# yet is a miss, not an error: the first read of a new position always starts there.
status() { # status X Y Z
    local out line before
    before=$(ctl messages 30 | jq -r '.chat[]' | grep -E " at $1,$2,$3:" | head -1 || true)
    say "bigreactors status $1 $2 $3"
    for _ in $(seq 1 25); do
        ctl wait 4 >/dev/null
        out=$(ctl messages 30)
        line=$(jq -r '.chat[]' <<<"$out" | grep -E " at $1,$2,$3:|No reactor block" | head -1 || true)
        if [ -n "$line" ] && [ "$line" != "$before" ]; then
            echo "$line"
            return
        fi
    done
    echo "NO-STATUS $(jq -c '{chat,action_bar}' <<<"$out")"
}

field() { sed -nE "s/.*$2([0-9]+).*/\1/p" <<<"$1"; }
energy_of() { sed -nE 's/.* ([0-9]+)\/[0-9]+ FE.*/\1/p' <<<"$1"; }
capacity_of() { sed -nE 's/.* [0-9]+\/([0-9]+) FE.*/\1/p' <<<"$1"; }
fuel_of() { sed -nE 's/.* fuel ([0-9]+), waste .*/\1/p' <<<"$1"; }
waste_of() { sed -nE 's/.* waste ([0-9]+), heat .*/\1/p' <<<"$1"; }
active_of() { sed -nE 's/.* active (true|false), t=.*/\1/p' <<<"$1"; }
insertion_of() { sed -nE 's/.* insertion ([0-9]+)%.*/\1/p' <<<"$1"; }
moderators_of() { sed -nE 's/.* moderators ([0-9]+), active.*/\1/p' <<<"$1"; }
heat_of() { sed -nE 's/.* heat ([0-9.]+), fuel heat.*/\1/p' <<<"$1"; }
fuel_heat_of() { sed -nE 's/.* fuel heat ([0-9.]+), insertion.*/\1/p' <<<"$1"; }
cells_of() { sed -nE 's/.* ([0-9]+) cells,.*/\1/p' <<<"$1"; }
direction_of() { sed -nE 's/.*: (input|output), .*/\1/p' <<<"$1"; }
scans_of() { sed -nE 's/.* scans=([0-9]+).*/\1/p' <<<"$1"; }
charge_of() { sed -nE 's/.*, ([0-9]+)\/[0-9]+ FE, out.*/\1/p' <<<"$1"; }

expect_status() { # expect_status X Y Z SUBSTRING
    local line
    line=$(status "$1" "$2" "$3")
    echo "  status($1,$2,$3): $line"
    case "$line" in
        *"$4"*) ;;
        *) fail "expected /bigreactors status to say '$4', got '$line'" ;;
    esac
}

inventory_count() { ctl inventory | jq -r --arg item "$1" '.counts[$item] // 0'; }

# The reactor's controller sits on the south-east edge; its south and east faces
# are the ones a player can see. Stand south-east of it and aim.
face_reactor_controller() {
    # East of the energizer's east face, so the player is never inside a casing,
    # and in line with the controller's exposed east face.
    end "tp @s 103.5 101 -1.5" >/dev/null
    ctl wait 6
    ctl look-at $CONTROLLER >/dev/null
}

launch || exit 1
arena

# Phase filter. `PHASES="G" ONLY_NEW=1` runs only the 0.2.5 review phases (G/H/I): that
# is how the red proof against the delivered 0.2.4 package was taken, and how a single
# phase is re-run while fixing it. A normal leg runs every phase.
want() {
    case " ${PHASES:-G H I J K L M N O P Q} " in
        *" $1 "*) return 0 ;;
        *) return 1 ;;
    esac
}

if [ "${ONLY_NEW:-0}" != 1 ]; then

# ---------------------------------------------------------------------------
# A. Content: every block and item, the unknown id, the tags
# ---------------------------------------------------------------------------
echo "== A: content - every carried block and item =="
BLOCKS=(
    basic_reactorcasing basic_reactorcontroller basic_reactorfuelrod
    basic_reactorcontrolrod basic_reactorsolidaccessport basic_reactorpowertapfe_active
    reinforced_reactorcasing reinforced_reactorcontroller reinforced_reactorfuelrod
    reinforced_reactorcontrolrod reinforced_reactorsolidaccessport reinforced_reactorpowertapfe_active
    basic_reactorglass reinforced_reactorglass
    basic_reactorchargingportfe reinforced_reactorchargingportfe
    energizercasing energizercell energizercontroller energizerstatus
    graphite_block cyanite_block yellorium_block raw_yellorium_block blutonium_block magentite_block
    ludicrite_block ridiculite_block inanite_block insanite_block
    reprocessorcasing reprocessorcontroller reprocessorwasteinjector reprocessorfluidinjector
    reprocessoroutputport reprocessorpowerport reprocessorcollector reprocessorglass
    fluidizercasing fluidizerglass fluidizercontroller fluidizersolidinjector
    fluidizerfluidinjector fluidizeroutputport fluidizerpowerport
    basic_turbinecasing basic_turbineglass basic_turbinecontroller
    basic_turbinerotorbearing basic_turbinerotorshaft basic_turbinerotorblade
    basic_turbinefluidport_forge_active basic_turbinepowertapfe_active
    reinforced_turbinecasing reinforced_turbineglass reinforced_turbinecontroller
    reinforced_turbinerotorbearing reinforced_turbinerotorshaft reinforced_turbinerotorblade
    reinforced_turbinefluidport_forge_active reinforced_turbinepowertapfe_active
    basic_turbinechargingportfe reinforced_turbinechargingportfe
    basic_turbineredstoneport reinforced_turbineredstoneport
    basic_reactorredstoneport reinforced_reactorredstoneport
    basic_turbinecreativesteamgenerator reinforced_turbinecreativesteamgenerator
    reinforced_reactorfluidport_forge_active
    reinforced_reactorfluidaccessport
    reinforced_reactorcreativewatergenerator
)
ITEMS=(yellorium_ingot graphite_ingot cyanite_ingot raw_yellorium blutonium_ingot magentite_ingot
    ludicrite_ingot ridiculite_ingot inanite_ingot insanite_ingot
    anglesite_crystal benitoite_crystal energycore
    yellorium_bucket cyanite_bucket blutonium_bucket magentite_bucket verderium_bucket
    rossinite_bucket cryomisi_bucket tangerium_bucket redfrigium_bucket steam_bucket)
i=0
for id in "${BLOCKS[@]}" "${ITEMS[@]}"; do
    ctl command "clear @s" >/dev/null
    ctl give "bigreactors:$id" 1 >/dev/null || fail "give bigreactors:$id failed"
    ctl wait 3
    got=$(inventory_count "bigreactors:$id")
    [ "$got" -ge 1 ] || fail "bigreactors:$id is not in the inventory after give"
    i=$((i + 1))
done
echo "  $i block and item ids are give-able"

# The remaining reactant metals (0.2.22) carry no crafting recipes in the jar
# (only turbine recipes, and the turbine is not ported), so their fail-capable
# leg is this give assertion, not a slot-200 craft. SELFTEST=reactants flips
# the expectation to a graphite ingot, so the real ludicrite_ingot in the
# inventory fails it by name. (SELFTEST=1 is owned by the crystal craft legs
# in B1 this slice, following the newest-family pattern.)
reactant_want=bigreactors:ludicrite_ingot
if [ "${SELFTEST:-}" = reactants ]; then
    echo "  SELFTEST: expecting a graphite ingot after giving ludicrite ingot (selftest: must fail)"
    reactant_want=bigreactors:graphite_ingot
fi
ctl command "clear @s" >/dev/null
ctl give bigreactors:ludicrite_ingot 1 >/dev/null || fail "give bigreactors:ludicrite_ingot failed"
ctl wait 3
reactant_got=$(inventory_count "$reactant_want")
[ "$reactant_got" -ge 1 ] || fail "expected $reactant_want after giving ludicrite_ingot, inventory holds $(inventory_count bigreactors:ludicrite_ingot) ludicrite_ingot"
echo "  reactant metals: ludicrite_ingot gives as $reactant_want x$reactant_got"

# The power port's item id is upstream's `energizerpowerport_fe`; its block id is
# `energizerpowerportfe` (the jar declares them differently, and its loot table
# drops the item id).
ctl command "clear @s" >/dev/null
ctl give bigreactors:energizerpowerport_fe 1 >/dev/null || fail "give the power port item failed"
ctl wait 3
[ "$(inventory_count bigreactors:energizerpowerport_fe)" -ge 1 ] || fail "the power port item is missing"
echo "  bigreactors:energizerpowerport_fe is give-able"

# Every block stands where it is put; every block item places its block.
# The rows hold 30 blocks each: the 0.2.24 reprocessor set wraps to a second
# row two blocks north, still on the arena floor.
i=0
for id in "${BLOCKS[@]}"; do
    place "$((120 + i % 30))" 101 "$((CONTENT_Z - 2 * (i / 30)))" "bigreactors:$id"
    i=$((i + 1))
done
echo "  $i blocks place and read back"

# The port's item places its differently-named block.
ctl command "clear @s" >/dev/null
ctl give bigreactors:energizerpowerport_fe 1 >/dev/null
ctl wait 4
end "tp @s 119.5 101 22.5" >/dev/null
ctl wait 3
ctl look-at 120 101 22 >/dev/null
ctl select bigreactors:energizerpowerport_fe >/dev/null
ctl place 120 101 22 --item bigreactors:energizerpowerport_fe >/dev/null \
    || fail "the power port item did not place"
ctl wait 4
[ "$(block_name 120 101 22)" = "bigreactors:energizerpowerportfe" ] \
    || fail "the power port item placed '$(block_name 120 101 22)', not the block"
echo "  the power port item places bigreactors:energizerpowerportfe"

# The energizer charging port's item id is likewise `energizerchargingport_fe`
# while its block id is `energizerchargingportfe`.
ctl command "clear @s" >/dev/null
ctl give bigreactors:energizerchargingport_fe 1 >/dev/null || fail "give the energizer charging port item failed"
ctl wait 3
[ "$(inventory_count bigreactors:energizerchargingport_fe)" -ge 1 ] || fail "the energizer charging port item is missing"
echo "  bigreactors:energizerchargingport_fe is give-able"

ctl command "clear @s" >/dev/null
ctl give bigreactors:energizerchargingport_fe 1 >/dev/null
ctl wait 4
end "tp @s 121.5 101 22.5" >/dev/null
ctl wait 3
ctl look-at 122 101 22 >/dev/null
ctl select bigreactors:energizerchargingport_fe >/dev/null
ctl place 122 101 22 --item bigreactors:energizerchargingport_fe >/dev/null \
    || fail "the energizer charging port item did not place"
ctl wait 4
[ "$(block_name 122 101 22)" = "bigreactors:energizerchargingportfe" ] \
    || fail "the energizer charging port item placed '$(block_name 122 101 22)', not the block"
echo "  the energizer charging port item places bigreactors:energizerchargingportfe"

# An unknown id is refused, and the world is unchanged.
end "setblock 121 101 22 bigreactors:not_a_block" >/dev/null 2>&1 || true
ctl wait 3
[ "$(block_name 121 101 22)" = "minecraft:air" ] \
    || fail "an unknown block id was accepted: $(block_name 121 101 22)"
echo "  an unknown block id is refused"

# Horizon mounts only the package's own namespace (`data/bigreactors/`), so the
# `c:` common tags the jar's recipes name never resolve (recorded in notes.md).
# The recipes use direct item ids instead; the crafting phase is their proof.
echo "  tags: Horizon mounts data/bigreactors only, so the recipes use direct ids"
ctl command "clear @s" >/dev/null

# ---------------------------------------------------------------------------
# B. Recipes: all nine shaped recipes, the two controls, the four cooking ones
# ---------------------------------------------------------------------------
echo "== B1: the sixteen carried shaped recipes in a real crafting table =="
place 118 101 "$CONTENT_Z" minecraft:crafting_table
end "tp @s 117.5 101 10.5" >/dev/null
ctl wait 4
ctl command "gamemode survival @s" >/dev/null
ctl wait 3
python3 "$SCRIPT_DIR/craft_check.py" "$SOCK" "$CTL" 118 101 "$CONTENT_Z" \
    || fail "the crafting-table recipe check failed"
ctl command "gamemode creative @s" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 3

echo "== B2: the graphite smelting/blasting recipes (four ingot, two coal-block storage) and the raw yellorium cooking recipes =="
smelt() { # X Y Z BLOCK INPUT LABEL
    local x=$1 y=$2 z=$3 block=$4 input=$5 label=$6 out
    place "$x" "$y" "$z" "$block"
    ctl container "$x" "$y" "$z" "$input" 1 >/dev/null
    ctl container "$x" "$y" "$z" minecraft:coal_block 1 >/dev/null
    ctl wait 150
    out=$(ctl container "$x" "$y" "$z" | jq -c '[.slots[] | select(. != null) | {item, count}]')
    echo "  $label: $input -> $out"
    jq -e --arg i bigreactors:graphite_ingot \
        '[.[] | select(.item == $i and .count >= 1)] | length == 1' <<<"$out" >/dev/null \
        || fail "$label did not make a graphite ingot: $out"
    jq -e --arg i "$input" '[.[] | select(.item == $i)] | length == 0' <<<"$out" >/dev/null \
        || fail "$label did not consume its input: $out"
}
smelt 122 101 18 minecraft:furnace minecraft:coal "furnace, coal"
smelt 122 101 20 minecraft:furnace minecraft:charcoal "furnace, charcoal"
smelt 125 101 18 minecraft:blast_furnace minecraft:coal "blast furnace, coal"
smelt 125 101 20 minecraft:blast_furnace minecraft:charcoal "blast furnace, charcoal"

# The graphite storage block (0.2.15): a coal block smelts/blasts into one
# graphite_block (the jar's graphite_from_coalblock, cookingtime 1800).
# SELFTEST=1 (the hosted inverted leg) and SELFTEST=graphite flip the
# expectation to a graphite ingot, so the real graphite_block fails it.
smelt_block() { # X Y Z BLOCK LABEL
    local x=$1 y=$2 z=$3 block=$4 label=$5 out want n
    want=bigreactors:graphite_block
    if [ "${SELFTEST:-}" = graphite ]; then
        echo "  SELFTEST: expecting $label to make a graphite ingot (selftest: must fail)"
        want=bigreactors:graphite_ingot
    fi
    place "$x" "$y" "$z" "$block"
    ctl container "$x" "$y" "$z" minecraft:coal_block 1 >/dev/null
    ctl container "$x" "$y" "$z" minecraft:lava_bucket 1 >/dev/null
    n=0
    out=""
    while [ $n -lt 12 ]; do
        ctl wait 200 >/dev/null
        out=$(ctl container "$x" "$y" "$z" | jq -c '[.slots[] | select(. != null) | {item, count}]')
        if jq -e --arg i bigreactors:graphite_block '[.[] | select(.item == $i)] | length == 1' <<<"$out" >/dev/null; then
            break
        fi
        n=$((n + 1))
    done
    echo "  $label: minecraft:coal_block -> $out (after $((200 * (n + 1))) ticks)"
    jq -e --arg i "$want" '[.[] | select(.item == $i and .count >= 1)] | length == 1' <<<"$out" >/dev/null \
        || fail "$label did not make $want: $out"
    jq -e '[.[] | select(.item == "minecraft:coal_block")] | length == 0' <<<"$out" >/dev/null \
        || fail "$label did not consume its coal block: $out"
}
smelt_block 128 101 18 minecraft:furnace "furnace, coal block"
smelt_block 128 101 20 minecraft:blast_furnace "blast furnace, coal block"

# The raw yellorium family (0.2.19): raw yellorium smelts/blasts into one
# yellorium_ingot (the jar's yellorium_from_raw, cookingtime 100).
# SELFTEST=raw flips the expectation to a graphite ingot, so the real
# yellorium_ingot fails it.
smelt_raw() { # X Y Z BLOCK LABEL
    local x=$1 y=$2 z=$3 block=$4 label=$5 out want n
    want=bigreactors:yellorium_ingot
    if [ "${SELFTEST:-}" = raw ]; then
        echo "  SELFTEST: expecting $label to make a graphite ingot (selftest: must fail)"
        want=bigreactors:graphite_ingot
    fi
    place "$x" "$y" "$z" "$block"
    ctl container "$x" "$y" "$z" bigreactors:raw_yellorium 1 >/dev/null
    ctl container "$x" "$y" "$z" minecraft:lava_bucket 1 >/dev/null
    n=0
    out=""
    while [ $n -lt 12 ]; do
        ctl wait 200 >/dev/null
        out=$(ctl container "$x" "$y" "$z" | jq -c '[.slots[] | select(. != null) | {item, count}]')
        if jq -e --arg i bigreactors:yellorium_ingot '[.[] | select(.item == $i)] | length == 1' <<<"$out" >/dev/null; then
            break
        fi
        n=$((n + 1))
    done
    echo "  $label: bigreactors:raw_yellorium -> $out (after $((200 * (n + 1))) ticks)"
    jq -e --arg i "$want" '[.[] | select(.item == $i and .count >= 1)] | length == 1' <<<"$out" >/dev/null \
        || fail "$label did not make $want: $out"
    jq -e '[.[] | select(.item == "bigreactors:raw_yellorium")] | length == 0' <<<"$out" >/dev/null \
        || fail "$label did not consume its raw yellorium: $out"
}
smelt_raw 131 101 18 minecraft:furnace "furnace, raw yellorium"
smelt_raw 131 101 20 minecraft:blast_furnace "blast furnace, raw yellorium"

# ---------------------------------------------------------------------------
# C. Loot: every block drops itself
# ---------------------------------------------------------------------------
echo "== C: every block's loot table =="
ctl command "gamemode survival @s" >/dev/null
ctl command "clear @s" >/dev/null
ctl give minecraft:iron_pickaxe 1 >/dev/null
ctl wait 4
ctl select minecraft:iron_pickaxe >/dev/null
ctl wait 2
i=0
for id in "${BLOCKS[@]}"; do
    place "$((120 + i % 30))" 101 "$((LOOT_Z - 2 * (i / 30)))" "bigreactors:$id"
    i=$((i + 1))
done
place 120 101 22 bigreactors:energizerpowerportfe
place 122 101 22 bigreactors:energizerchargingportfe
end "tp @s 119.5 101 13.5" >/dev/null
ctl wait 10
i=0
for id in "${BLOCKS[@]}"; do
    x=$((120 + i % 30))
    z=$((LOOT_Z - 2 * (i / 30)))
    end "tp @s $((x - 1)).5 101 $((z - 1)).5" >/dev/null
    ctl wait 6
    ctl look-at-block "$x" 101 "$z" >/dev/null 2>&1 || true
    reply=$(ctl break "$x" 101 "$z") || fail "cannot break bigreactors:$id: $reply"
    got=$(jq -r --arg d "bigreactors:$id" '.drops[$d] // 0' <<<"$reply")
    [ "$got" -ge 1 ] || fail "bigreactors:$id dropped $got of itself: $reply"
    i=$((i + 1))
done
end "tp @s 119.5 101 21.5" >/dev/null
ctl wait 10
ctl look-at-block 120 101 22 >/dev/null 2>&1 || true
reply=$(ctl break 120 101 22) || fail "cannot break the power port: $reply"
got=$(jq -r '.drops["bigreactors:energizerpowerport_fe"] // 0' <<<"$reply")
[ "$got" -ge 1 ] || fail "the power port dropped $got of its item: $reply"
end "tp @s 121.5 101 21.5" >/dev/null
ctl wait 10
ctl look-at-block 122 101 22 >/dev/null 2>&1 || true
reply=$(ctl break 122 101 22) || fail "cannot break the energizer charging port: $reply"
got=$(jq -r '.drops["bigreactors:energizerchargingport_fe"] // 0' <<<"$reply")
[ "$got" -ge 1 ] || fail "the energizer charging port dropped $got of its item: $reply"
echo "  ${#BLOCKS[@]} + 2 blocks each dropped their item"
ctl command "gamemode creative @s" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 3

# ---------------------------------------------------------------------------
# S. Waste ejection (0.2.16): no output port -> waste stands intact while the
# reactor burns past 2000 mB of waste; freeze the burn at insertion 100 and
# the tank reads frozen exact; put the access port back and ejection drains
# exactly 1000 mB per cyanite ingot into its output slot; resume and the fuel
# falls 1:1 into waste again. SELFTEST=1 (and SELFTEST=waste) flips the
# ingot expectation to zero here, the first SELFTEST-sensitive assertion in
# the run, so the hosted inverted leg fails naming the observed counts.
# ---------------------------------------------------------------------------
echo "== S: waste ejection - blocked intact, then exactly 1000 mB per cyanite ingot =="
S_X0=140; S_Y0=101; S_Z0=18; S_TOP=$((S_Y0 + 47))
S_CTRL="$((S_X0 + 2)) $((S_Y0 + 1)) $S_Z0"
S_PORT="$((S_X0 + 1)) $((S_Y0 + 1)) $((S_Z0 + 2))"
S_TAP="$S_X0 $((S_Y0 + 1)) $((S_Z0 + 1))"
for y in $(seq "$S_Y0" "$S_TOP"); do
    fill_box "$S_X0" "$y" "$S_Z0" "$((S_X0 + 2))" "$y" "$((S_Z0 + 2))" bigreactors:reinforced_reactorcasing
done
for y in $(seq $((S_Y0 + 1)) $((S_Y0 + 46))); do
    place "$((S_X0 + 1))" "$y" "$((S_Z0 + 1))" bigreactors:reinforced_reactorfuelrod
done
place "$((S_X0 + 1))" "$((S_TOP))" "$((S_Z0 + 1))" bigreactors:reinforced_reactorcontrolrod
place $S_CTRL bigreactors:reinforced_reactorcontroller
place $S_PORT bigreactors:reinforced_reactorsolidaccessport
ctl wait 6
line=$(status $S_CTRL)
echo "  status: $line"
case "$line" in
    *"formed 3x48x3, 46 fuel rods, 1 control rods"*) ;;
    *) fail "the tall reinforced reactor did not form: $line" ;;
esac
 # Fill all 46 rods (184 ingots) through the port, one stack at a time.
ctl container $S_PORT bigreactors:yellorium_ingot 64 >/dev/null; ctl wait 8
ctl container $S_PORT bigreactors:yellorium_ingot 64 >/dev/null; ctl wait 8
ctl container $S_PORT bigreactors:yellorium_ingot 56 >/dev/null; ctl wait 8
line=$(status $S_CTRL)
echo "  fuelled: $line"
[ "$(fuel_of "$line")" = 184000 ] || fail "the tall tank did not take 184 ingots: $line"
# Blocked output: no access port in the shell at all, so nothing can eject.
place $S_PORT bigreactors:reinforced_reactorcasing
click_from "$((S_X0 + 3)).5" $((S_Y0 + 1)) "$((S_Z0 + 1)).5" $S_CTRL east
line=$(status $S_CTRL)
echo "  switched on (blocked): $line"
[ "$(active_of "$line")" = true ] || fail "the tall reactor did not switch on: $line"
s_fe0=$(energy_of "$line" || echo 0)
# Poll until waste stands at or past 2000 mB with nowhere to go.
s_wa=0; s_fa=0; s_w=0; s_f=0
for _ in $(seq 1 40); do
    ctl wait 200 >/dev/null
    line=$(status $S_CTRL)
    s_w=$(waste_of "$line"); s_f=$(fuel_of "$line")
    echo "  blocked poll: waste $s_w, fuel $s_f, FE $(energy_of "$line" || echo '?')"
    if [ -n "$s_w" ] && [ "$s_w" -ge 2000 ]; then
        if [ "$s_wa" -eq 0 ]; then s_wa=$s_w; s_fa=$s_f; break; fi
    fi
done
[ -n "$s_w" ] && [ "$s_w" -ge 2000 ] || fail "waste never reached 2000 mB while blocked (last $s_w): $line"
ctl wait 200 >/dev/null
line=$(status $S_CTRL)
s_wb=$(waste_of "$line"); s_fb=$(fuel_of "$line")
echo "  blocked, burning past 2000 waste: waste $s_wb (was $s_wa), fuel $s_fb (was $s_fa), FE $(energy_of "$line" || echo '?') (was $s_fe0 at switch-on)"
[ "$s_fb" -lt "$s_fa" ] || fail "fuel stopped falling while waste stood blocked at $s_wa mB: $line"
[ "$s_wb" -gt "$s_wa" ] || fail "waste did not keep rising while blocked: $line"
# Freeze the burn: insertion 100 stops conversion; two reads must agree exact.
say "bigreactors insertion $S_CTRL 100"
ctl wait 10
line=$(status $S_CTRL)
[ "$(insertion_of "$line")" = 100 ] || fail "insertion 100 did not take: $line"
s_wf=$(waste_of "$line"); s_ff=$(fuel_of "$line")
ctl wait 30
line=$(status $S_CTRL)
echo "  frozen (blocked): $line"
[ "$(waste_of "$line")" = "$s_wf" ] || fail "waste moved while frozen: $s_wf -> $(waste_of "$line")"
[ "$(fuel_of "$line")" = "$s_ff" ] || fail "fuel moved while frozen: $s_ff -> $(fuel_of "$line")"
[ "$s_wf" -ge 2000 ] || fail "frozen waste $s_wf mB is under the 2000 mB blocked threshold"
# Drain the FE buffer into a tap swapped into the shell, so the resume window
# below reads a rising buffer instead of a saturated one.
place $S_TAP bigreactors:reinforced_reactorpowertapfe_active
ctl wait 10
line=$(status $S_CTRL)
echo "  after the tap swap: $line"
s_fe_drained=$(energy_of "$line" || echo -1)
echo "  reactor FE after the tap took its fill: $s_fe_drained"
# Put the access port back: ejection resumes with the burn still frozen.
place $S_PORT bigreactors:reinforced_reactorsolidaccessport
s_k=0; s_w_after=$s_wf
for _ in $(seq 1 40); do
    ctl wait 100 >/dev/null
    line=$(status $S_CTRL)
    pline=$(status $S_PORT)
    s_w_after=$(waste_of "$line")
    s_k=$(sed -nE 's/.*out bigreactors:cyanite_ingot x([0-9]+).*/\1/p' <<<"$pline")
    [ -n "$s_k" ] || s_k=0
    echo "  ejecting poll: waste $s_w_after, cyanite out x$s_k ($pline)"
    if [ "$s_w_after" -lt 1000 ] && [ "$s_k" -ge 1 ]; then break; fi
done
echo "  frozen waste was $s_wf mB; after ejection waste $s_w_after mB with $s_k cyanite ingots in the output slot: $pline"
s_k_expected=$s_k
if [ "${SELFTEST:-}" = 1 ] || [ "${SELFTEST:-}" = waste ]; then
    echo "  SELFTEST: expecting 0 cyanite ingots ejected (selftest, must fail)"
    s_k_expected=0
fi
[ "$s_k" -ge 2 ] || fail "ejection produced $s_k cyanite ingots from $s_wf mB of frozen waste: $pline"
[ $((s_wf - s_w_after)) -eq $((1000 * s_k_expected)) ] \
    || fail "waste fell $((s_wf - s_w_after)) mB for $s_k cyanite ingots (expected exactly $((1000 * s_k_expected)) mB at the flipped expectation): reactor $line / port $pline"
[ "$s_w_after" -lt 1000 ] || fail "waste $s_w_after mB still holds a whole ingot after quiescing: $pline"
# Resume the burn: over 100 ticks fuel falls 1:1 into waste (no ejection:
# the tank stays under one ingot), and the drained buffer rises again.
say "bigreactors insertion $S_CTRL 0"
ctl wait 6
line=$(status $S_CTRL)
s_f1=$(fuel_of "$line"); s_w1=$(waste_of "$line")
s_e1=$(( $(energy_of "$line" || echo 0) + $(energy_of "$(status $S_TAP)" || echo 0) ))
ctl wait 100
line=$(status $S_CTRL)
s_f2=$(fuel_of "$line"); s_w2=$(waste_of "$line")
s_e2=$(( $(energy_of "$line" || echo 0) + $(energy_of "$(status $S_TAP)" || echo 0) ))
echo "  resumed 100 ticks: fuel $s_f1 -> $s_f2, waste $s_w1 -> $s_w2, FE reactor+tap $s_e1 -> $s_e2: $line"
[ "$s_f2" -lt "$s_f1" ] || fail "the reactor did not resume burning after ejection: $line"
[ $((s_w2 - s_w1)) -eq $((s_f1 - s_f2)) ] \
    || fail "resumed burn is not 1:1 fuel to waste: fuel $s_f1->$s_f2, waste $s_w1->$s_w2"
[ "$s_e2" -gt "$s_e1" ] || fail "FE (reactor+tap) did not rise after resuming: $s_e1 -> $s_e2: $line"

# ---------------------------------------------------------------------------
# D. The reactor (slice 1, unchanged)
# ---------------------------------------------------------------------------
end "tp @s 99.5 101 1.5" >/dev/null
ctl wait 10
echo "== D0: control - a box of casing with no fuel rod does not form =="
fill_box "$X0" "$Y0" "$Z0" "$((X0 + 2))" "$((Y0 + 2))" "$((Z0 + 2))" bigreactors:basic_reactorcasing
place $CONTROLLER bigreactors:basic_reactorcontroller
place $CONTROL_ROD bigreactors:basic_reactorcontrolrod
line=$(status $CONTROLLER)
echo "  status: $line"
case "$line" in
    *"not formed"*) ;;
    *) fail "a box with no fuel rod formed: $line" ;;
esac
case "$line" in
    *" FE"*) fail "an unformed reactor reads an FE buffer: $line" ;;
esac
fill_box "$X0" "$Y0" "$Z0" "$((X0 + 2))" "$((Y0 + 2))" "$((Z0 + 2))" minecraft:air
ctl wait 6

echo "== D1: build the book's first reactor (3x3x3, one fuel rod, one control rod) =="
build_reactor
line=$(status $CONTROLLER)
echo "  status: $line"
case "$line" in
    *"formed 3x3x3, 1 fuel rods, 1 control rods"*) ;;
    *) fail "the 3x3x3 reactor did not form: $line" ;;
esac
[ "$(energy_of "$line" || true)" = 0 ] || fail "a fresh reactor holds FE: $line"
[ "$(fuel_of "$line")" = 0 ] || fail "a fresh reactor holds fuel: $line"
[ "$(active_of "$line")" = false ] || fail "a fresh reactor is on: $line"

echo "== D2: control - no fuel, no FE (the reactor is still off here) =="
ctl wait 40
line=$(status $CONTROLLER)
echo "  after 40 off ticks: $line"
[ "$(energy_of "$line" || true)" = 0 ] || fail "an off reactor made FE: $line"

echo "== D3: four yellorium ingots in the access port become 4,000 mB =="
ctl container $PORT_AT bigreactors:yellorium_ingot 4 >/dev/null
ctl wait 6
line=$(status $CONTROLLER)
echo "  $line"
[ "$(fuel_of "$line")" = 4000 ] || fail "the port did not convert the ingots: $line"
line=$(status $PORT_AT)
echo "  $line"
case "$line" in
    *"empty"*) ;;
    *) fail "the access port kept its ingots: $line" ;;
esac

echo "== D4: right-clicking the controller switches the reactor on =="
face_reactor_controller
ctl interact $CONTROLLER >/dev/null || fail "the controller did not take a right click"
ctl wait 6
line=$(status $CONTROLLER)
echo "  $line"
[ "$(active_of "$line")" = true ] || fail "the controller did not switch the reactor on: $line"
# The status round trip costs a few ticks, so the reactor has already made its
# first few hundred FE; the trajectory below is measured as an increment from here.
line=$(status $CONTROLLER)
t0=$(field "$line" "t=")
total0=$(( $(energy_of "$line" || echo 0) + $(energy_of "$(status $TAP)" || echo 0) ))
echo "  from t=$t0: $total0 FE"

echo "== D5: the reactor's FE against the upstream trajectory =="
ctl wait 320
line=$(status $CONTROLLER)
t1=$(field "$line" "t=")
total1=$(( $(energy_of "$line" || echo 0) + $(energy_of "$(status $TAP)" || echo 0) ))
produced=$((total1 - total0))
echo "  at t=$t1: $total1 FE total, $produced FE in $((t1 - t0)) ticks, $line"
if [ "$SELFTEST" = 1 ]; then
    echo "  SELFTEST: expecting a wildly wrong amount (selftest, must fail)"
    produced=999999
fi
rate=$(awk -v got="$produced" -v dt="$((t1 - t0))" 'BEGIN { printf "%.2f", (dt > 0 ? got / dt : 0) }')
echo "  elapsed $((t1 - t0)) ticks: $produced FE (${rate} FE/t; the steady rate is 126.8)"
awk -v got="$produced" -v dt="$((t1 - t0))" 'BEGIN { r = (dt > 0 ? got / dt : 0); exit !(r > 118 && r < 132) }' \
    || fail "$produced FE in $((t1 - t0)) ticks is not the documented 126.8 FE/t: $line"
heat=$(sed -nE 's/.* heat ([0-9.]+), fuel heat.*/\1/p' <<<"$line")
echo "  reactor heat $heat degrees (trajectory 420-426)"
awk -v heat="$heat" 'BEGIN { exit !(heat > 410 && heat < 432) }' \
    || fail "the reactor heat is not on the upstream trajectory: $line"
[ "$(active_of "$line")" = true ] || fail "the reactor switched itself off: $line"

echo "== D6: the power tap holds the reactor's FE (the energy capability) =="
tap_line=$(status $TAP)
tap_energy=$(energy_of "$tap_line" || echo 0)
echo "  $tap_line"
[ "$tap_energy" -gt 0 ] || fail "the tap has no FE, so the buffer is not on the machine's FE face: $tap_line"
[ "$tap_energy" -le 50000 ] || fail "the tap holds more than its capacity: $tap_line"

echo "== D7: the steady-state rate and the fuel burn over 100 ticks =="
ctl wait 300
line=$(status $CONTROLLER)
tap_line=$(status $TAP)
fuel0=$(fuel_of "$line")
t2_start=$(field "$tap_line" "t=")
total2_start=$(( $(energy_of "$line" || echo 0) + $(energy_of "$tap_line" || echo 0) ))
echo "  t=$t2_start: $total2_start FE total ($(energy_of "$line") in the reactor, $(energy_of "$tap_line") in the tap), fuel $fuel0 mB"
ctl wait 100
line=$(status $CONTROLLER)
tap_line=$(status $TAP)
t2=$(field "$tap_line" "t=")
total2=$(( $(energy_of "$line" || echo 0) + $(energy_of "$tap_line" || echo 0) ))
dt=$((t2 - t2_start))
rate=$(awk -v a="$total2_start" -v b="$total2" -v d="$dt" 'BEGIN { printf "%.1f", (b - a) / d }')
echo "  $dt ticks: $total2_start -> $total2 FE, $rate FE/t (upstream 126.8)"
awk -v rate="$rate" 'BEGIN { exit !(rate > 123 && rate < 130) }' \
    || fail "the steady-state rate is $rate FE/t, not the upstream 126.8: $line"
fuel_used=$(( fuel0 - $(fuel_of "$line") ))
echo "  fuel $fuel0 -> $(fuel_of "$line") mB ($fuel_used mB in $dt ticks, upstream 0.028 mB/t)"
awk -v used="$fuel_used" -v d="$dt" 'BEGIN { exit !(used >= d * 0.02 && used <= d * 0.04) }' \
    || fail "the reactor burned $fuel_used mB in $dt ticks, not ~0.028 mB/t: $line"
[ "$(waste_of "$line")" -gt 0 ] || fail "no waste was produced: $line"
heat=$(sed -nE 's/.* heat ([0-9.]+), fuel heat.*/\1/p' <<<"$line")
echo "  steady heat $heat degrees (upstream 426.4)"
awk -v heat="$heat" 'BEGIN { exit !(heat > 420 && heat < 432) }' \
    || fail "the steady-state heat is $heat, not the upstream 426.4: $line"
[ "$(energy_of "$tap_line")" = 50000 ] || fail "the tap did not settle at its 50,000 FE capacity: $tap_line"

echo "== D8: control - off stops the fuel use; stored heat is still radiated =="
face_reactor_controller
ctl interact $CONTROLLER >/dev/null || fail "the controller did not take a right click"
ctl wait 6
line=$(status $CONTROLLER)
echo "  $line"
[ "$(active_of "$line")" = false ] || fail "the controller did not switch the reactor off: $line"
fuel_before=$(fuel_of "$line")
energy_before=$(( $(energy_of "$line" || echo 0) + $(energy_of "$(status $TAP)" || echo 0) ))
ctl wait 60
line=$(status $CONTROLLER)
energy_after=$(( $(energy_of "$line" || echo 0) + $(energy_of "$(status $TAP)" || echo 0) ))
echo "  after 60 off ticks: $line (energy $energy_before -> $energy_after)"
[ "$(fuel_of "$line")" = "$fuel_before" ] || fail "an off reactor burned fuel: $line"
[ "$energy_after" -ge "$energy_before" ] || fail "the stored heat was lost instead of radiated: $line"

# ---------------------------------------------------------------------------
# E. The energizer (slice 2)
# ---------------------------------------------------------------------------
echo "== E1: a 3x3x3 energizer forms with one cell and the jar's capacity =="
build_energizer3 "$EA_X0" "$Y0" "$EA_Z0"
place $EA_CONTROLLER bigreactors:energizercontroller
place $EA_PORT_IN bigreactors:energizerpowerportfe
place $EA_PORT_OUT bigreactors:energizerpowerportfe
ctl wait 6
line=$(status $EA_CONTROLLER)
echo "  $line"
case "$line" in
    *"formed 3x3x3, 1 cells"*) ;;
    *) fail "the 3x3x3 energizer did not form: $line" ;;
esac
capacity=$(capacity_of "$line")
expected_capacity=683212743470724
if [ "$NEGATIVE" = 1 ]; then
    echo "  NEGATIVE: expecting a wrong capacity (this must fail)"
    expected_capacity=1
fi
[ "$capacity" = "$expected_capacity" ] \
    || fail "the energizer capacity is $capacity, not $expected_capacity: $line"
[ "$(active_of "$line")" = false ] || fail "a fresh energizer is on: $line"
[ "$(energy_of "$line")" = 0 ] || fail "a fresh energizer holds FE: $line"
cell_line=$(status "$((EA_X0 + 1))" "$((Y0 + 1))" "$((EA_Z0 + 1))")
echo "  $cell_line"
case "$cell_line" in
    *"formed 3x3x3, 1 cells"*) ;;
    *) fail "the cell does not report its formed machine: $cell_line" ;;
esac

echo "== E2: control - an off energizer refuses the reactor's FE =="
end "tp @s 99.5 101 1.5" >/dev/null
ctl wait 6
face_reactor_controller
ctl interact $CONTROLLER >/dev/null || fail "the reactor did not switch on"
ctl wait 200
line=$(status $EA_CONTROLLER)
echo "  $line"
[ "$(energy_of "$line")" = 0 ] || fail "an off energizer took FE: $line"
tap_line=$(status $TAP)
tap_energy=$(energy_of "$tap_line" || echo 0)
echo "  $tap_line"
[ "$tap_energy" -gt 0 ] || fail "the tap had no FE to offer, so the control is vacuous: $tap_line"

echo "== E3: switching the energizer on charges it from the tap =="
end "tp @s 99.5 101 -1.5" >/dev/null
ctl wait 6
ctl look-at $EA_X0 $((Y0 + 1)) $((EA_Z0 + 1)) >/dev/null
ctl interact $EA_CONTROLLER >/dev/null || fail "the energizer did not take a right click"
ctl wait 6
line=$(status $EA_CONTROLLER)
echo "  $line"
[ "$(active_of "$line")" = true ] || fail "the energizer did not switch on: $line"
ctl wait 200
line=$(status $EA_CONTROLLER)
charged=$(energy_of "$line")
echo "  $line"
[ "$charged" -gt 0 ] || fail "the energizer took no FE from the tap: $line"
ctl wait 60
line=$(status $EA_CONTROLLER)
again=$(energy_of "$line")
[ "$again" -gt "$charged" ] || fail "the energizer stopped charging at $charged FE: $line"
echo "  charging: $charged -> $again FE"

echo "== E4: the output port moves the FE into the reactor =="
# The output port is on the south-east edge, against the reactor's controller
# (a receive face). Its east side is exposed, so the toggle is a player's click.
end "tp @s 103.5 101 -1.5" >/dev/null
ctl wait 10
line=$(status $EA_CONTROLLER)
a0=$(energy_of "$line")
rline=$(status $CONTROLLER)
r0=$(energy_of "$rline")
echo "  before: energizer $a0 FE, reactor $r0 FE"
for _ in 1 2 3; do
    ctl look-at-block 102 102 -1 >/dev/null 2>&1 || true
    ctl interact 102 102 -1 >/dev/null || true
    ctl wait 6
    if ctl command "data get block 102 102 -1" | jq -r '.chat[0]' | grep -q 'iodir: 1b'; then
        break
    fi
done
ctl command "data get block 102 102 -1" | jq -r '.chat[0]' | grep -q 'iodir: 1b' \
    || fail "the output port did not switch to output"
port_line=$(status $EA_PORT_OUT)
echo "  $port_line"
[ "$(direction_of "$port_line")" = output ] || fail "the power port did not switch to output: $port_line"
ctl wait 120
line=$(status $EA_CONTROLLER)
a1=$(energy_of "$line")
rline=$(status $CONTROLLER)
r1=$(energy_of "$rline")
pushed=$((a0 - a1))
gained=$((r1 - r0))
echo "  after: energizer $a0 -> $a1 FE (pushed $pushed), reactor $r0 -> $r1 FE (gained $gained)"
[ "$pushed" -gt 50000 ] || fail "the output port pushed only $pushed FE: $line"
[ "$gained" -gt 50000 ] || fail "the reactor gained only $gained FE: $rline"

echo "== E5: a 5x5x5 energizer holds 27x the per-block capacity =="
build_energizer5 "$EC_X0" "$EC_Y0" "$EC_Z0"
place $EC_CONTROLLER bigreactors:energizercontroller
place $EC_PORT bigreactors:energizerpowerportfe
ctl wait 6
line=$(status $EC_CONTROLLER)
echo "  $line"
case "$line" in
    *"formed 5x5x5, 27 cells"*) ;;
    *) fail "the 5x5x5 energizer did not form: $line" ;;
esac
big_capacity=$(capacity_of "$line")
[ "$big_capacity" = 18446744073709548 ] \
    || fail "the 5x5x5 capacity is $big_capacity, not 27 x per-block: $line"

echo "== E6: controls - an air interior and a box without a controller =="
build_energizer3 120 "$Y0" -3
end "setblock 121 $((Y0 + 1)) $(( -3 + 1 )) minecraft:air" >/dev/null
ctl wait 4
place 120 $((Y0 + 1)) $(( -3 + 1 )) bigreactors:energizercontroller
place 121 $((Y0 + 1)) -3 bigreactors:energizerpowerportfe
ctl wait 6
line=$(status 120 $((Y0 + 1)) $(( -3 + 1 )))
echo "  air interior: $line"
case "$line" in
    *"not formed (the interior must be filled with energy cells)"*) ;;
    *) fail "an energizer with an air interior formed: $line" ;;
esac

build_energizer3 126 "$Y0" -3
place 127 $((Y0 + 1)) -3 bigreactors:energizerpowerportfe
ctl wait 6
line=$(status 127 $((Y0 + 1)) $(( -3 + 1 )))
echo "  no controller: $line"
case "$line" in
    *"not formed (an energizer needs a controller)"*) ;;
    *) fail "an energizer without a controller formed: $line" ;;
esac

echo "== E7: control - an off energizer stops pushing =="
end "tp @s 99.5 101 -1.5" >/dev/null
ctl wait 6
ctl look-at $EA_X0 $((Y0 + 1)) $((EA_Z0 + 1)) >/dev/null
ctl interact $EA_CONTROLLER >/dev/null || fail "the energizer did not switch off"
ctl wait 20
line=$(status $EA_CONTROLLER)
echo "  $line"
[ "$(active_of "$line")" = false ] || fail "the energizer did not switch off: $line"
before=$(energy_of "$line")
ctl wait 60
line=$(status $EA_CONTROLLER)
after=$(energy_of "$line")
echo "  energizer: $before -> $after FE while it is off"
[ "$after" = "$before" ] || fail "an off energizer kept pushing or charging: $line"

echo "== E8: an unrelated break leaves a formed energizer's readout unchanged =="
# A committed block change used to drop every controller's scan, so every machine
# re-walked its box on the next tick; the review finding. Now only the machines a
# change can touch are re-proven. The readout is compared with its `t=` field
# stripped, because the clock moves between the two reads.
line=$(status $EA_CONTROLLER)
echo "  before: $line"
before_formation=$(sed -E 's/, t=[0-9]+, scans=[0-9]+, visits=[0-9]+, charging ports [0-9]+, status displays [0-9]+$//' <<<"$line")
# The floor two blocks north of the shell: outside the box and its one-block ring.
end "setblock 100 100 -5 minecraft:air" >/dev/null
ctl wait 20
[ "$(block_name 100 100 -5)" = "minecraft:air" ] || fail "the unrelated block was not broken"
line=$(status $EA_CONTROLLER)
echo "  after an unrelated break: $line"
after_formation=$(sed -E 's/, t=[0-9]+, scans=[0-9]+, visits=[0-9]+, charging ports [0-9]+, status displays [0-9]+$//' <<<"$line")
[ "$after_formation" = "$before_formation" ] \
    || fail "an unrelated break changed the energizer's readout: '$before_formation' -> '$after_formation'"

echo "== E8b: a break in the shell IS re-proven (the differential) =="
# The same read after the top-face casing is broken must change: the machine is no
# longer whole, so the readout above is not simply unable to change.
end "setblock 101 103 -2 minecraft:air" >/dev/null
ctl wait 20
line=$(status $EA_CONTROLLER)
echo "  after a shell break: $line"
case "$line" in
    *"not formed (the shell has a hole in it)"*) ;;
    *) fail "a hole in the shell still read as formed: $line" ;;
esac
place 101 103 -2 bigreactors:energizercasing
ctl wait 20
line=$(status $EA_CONTROLLER)
echo "  after the casing is replaced: $line"
case "$line" in
    *"formed 3x3x3, 1 cells"*) ;;
    *) fail "the energizer did not form again after the casing was replaced: $line" ;;
esac

# ---------------------------------------------------------------------------
# F. The tick budget covers capability scans (0.2.4)
# ---------------------------------------------------------------------------
echo "== F1: one energizer serves two adjacent machines =="
# Reactor B stands against the energizer's west face, with the energizer's second
# output port between them. Both reactors are on, so the energizer's tick asks each
# of them for its capacity: the reviewer's "multiple adjacent machines".
y=
for y in "$Y0" $((Y0 + 1)) $((Y0 + 2)); do
    fill_box "$EB_X0" "$y" "$EB_Z0" "$((EB_X0 + 2))" "$y" $((EB_Z0 + 2)) bigreactors:basic_reactorcasing
done
place $EB_CONTROLLER bigreactors:basic_reactorcontroller
place $EB_PORT bigreactors:basic_reactorsolidaccessport
place $EB_FUEL_ROD bigreactors:basic_reactorfuelrod
place $EB_CONTROL_ROD bigreactors:basic_reactorcontrolrod
place $EA_PORT_OUT2 bigreactors:energizerpowerportfe
ctl wait 6
line=$(status $EB_CONTROLLER)
echo "  $line"
case "$line" in
    *"formed 3x3x3, 1 fuel rods, 1 control rods"*) ;;
    *) fail "reactor B did not form: $line" ;;
esac
ctl container $EB_PORT bigreactors:yellorium_ingot 4 >/dev/null
ctl wait 8
click_from 98.5 101 -1.5 $EB_CONTROLLER south
line=$(status $EB_CONTROLLER)
echo "  $line"
[ "$(active_of "$line")" = true ] || fail "reactor B did not switch on: $line"
# The second port becomes the machine's output and the first becomes its input, so
# the energizer's FE can only leave through the port reactor B stands against. The
# energizer stays off until both are set, so the window below starts from B's own
# (empty) buffer.
click_from 100.5 101 -5.5 $EA_PORT_OUT2 north
ctl command "data get block $EA_PORT_OUT2" | jq -r '.chat[0]' | grep -q 'iodir: 1b' \
    || fail "the energizer's second port did not switch to output"
click_from 103.5 101 -1.5 102 102 -1 east
ctl command "data get block 102 102 -1" | jq -r '.chat[0]' | grep -q 'iodir: 0b' \
    || fail "the energizer's first port did not switch to input"
line=$(status $EB_CONTROLLER)
b0=$(energy_of "$line")
echo "  before: reactor B $b0 FE"
click_from 99.5 101 -1.5 $EA_CONTROLLER west
line=$(status $EA_CONTROLLER)
[ "$(active_of "$line")" = true ] || fail "the energizer did not switch on: $line"
ctl wait 60
line=$(status $EB_CONTROLLER)
b1=$(energy_of "$line")
echo "  after: reactor B $b0 -> $b1 FE"
[ $((b1 - b0)) -gt 30000 ] \
    || fail "the energizer pushed only $((b1 - b0)) FE into its second adjacent machine: $line"
click_from 103.5 101 -1.5 102 102 -1 east
ctl command "data get block 102 102 -1" | jq -r '.chat[0]' | grep -q 'iodir: 1b' \
    || fail "the energizer's first port did not switch back to output"

echo "== F2: a tick that invalidates more machines than the budget runs only the budget =="
i=0
while [ "$i" -lt "$F2_UNITS" ]; do
    x=$((F2_X0 + 5 * i))
    build_unit "$x" "$F2_Y0" "$F2_Z0"
    ctl container "$((x + 2))" $((F2_Y0 + 1)) $((F2_Z0 + 1)) bigreactors:yellorium_ingot 4 >/dev/null
    i=$((i + 1))
done
ctl wait 10
# Every reactor on (it charges its energizer through the tap) and every energizer on.
i=0
while [ "$i" -lt "$F2_UNITS" ]; do
    x=$((F2_X0 + 5 * i))
    click_from "$((x - 1)).5" 101 $((F2_Z0 + 1)).5 "$x" $((F2_Y0 + 1)) "$F2_Z0" west
    click_from "$((x + 1)).5" 101 $((F2_Z0 - 4)).5 "$((x + 1))" $((F2_Y0 + 1)) $((F2_Z0 - 3)) north
    # The energizer's port into the reactor's controller becomes its output: that push
    # is the capability call whose capacity query this phase bounds.
    click_from "$((x - 1)).5" 101 $((F2_Z0 - 1)).5 "$x" $((F2_Y0 + 1)) $((F2_Z0 - 1)) west
    ctl command "data get block $x $((F2_Y0 + 1)) $((F2_Z0 - 1))" | jq -r '.chat[0]' \
        | grep -q 'iodir: 1b' || fail "unit $i: the energizer's output port did not switch"
    i=$((i + 1))
done
ctl wait 200
line=$(status "$F2_X0" $((F2_Y0 + 1)) "$F2_Z0")
echo "  before the break: $line"
case "$line" in
    *"formed 3x3x3"*) ;;
    *) fail "the first budget unit did not form: $line" ;;
esac
case "$(status "$((F2_X0 + 1))" $((F2_Y0 + 1)) $((F2_Z0 - 3)))" in
    *"formed 3x3x3"*) ;;
    *) fail "the first budget unit's energizer did not form" ;;
esac
# One command drops all five reactors' proofs in the same tick: a fill that only
# replaces the mod's casing, so the gaps between the units stay air.
end "fill $F2_X0 $((F2_Y0 + 2)) $((F2_Z0 + 1)) $((F2_X0 + 5 * F2_UNITS + 1)) $((F2_Y0 + 2)) $((F2_Z0 + 1)) minecraft:air replace bigreactors:basic_reactorcasing" >/dev/null
ctl wait 8
line=$(status "$F2_X0" $((F2_Y0 + 1)) "$F2_Z0")
echo "  after the break: $line"
scans=$(scans_of "$line")
expected_scans=$SCANS_PER_TICK
if [ "$PEAK_NEGATIVE" = 1 ]; then
    echo "  PEAK_NEGATIVE: expecting one fresh scan past the budget (this must fail)"
    expected_scans=$((SCANS_PER_TICK + 1))
fi
[ "$scans" = "$expected_scans" ] \
    || fail "a tick with $F2_UNITS invalidated machines ran $scans fresh scans, not the budgeted $expected_scans: $line"

echo "== F3: control - a status read outside a tick is still one free scan =="
i=0
while [ "$i" -lt "$F2_UNITS" ]; do
    x=$((F2_X0 + 5 * i))
    line=$(status "$x" $((F2_Y0 + 1)) "$F2_Z0")
    echo "  unit $i: $line"
    case "$line" in
        *"waiting to be re-checked"*)
            fail "a status read was refused by the tick budget: $line" ;;
        *"not formed (the shell has a hole in it)"*) ;;
        *) fail "unit $i read '$line', not the hole the break made" ;;
    esac
    i=$((i + 1))
done

echo "== F4: every unit forms again once its casing is replaced =="
i=0
while [ "$i" -lt "$F2_UNITS" ]; do
    x=$((F2_X0 + 5 * i))
    # The fill took the two top-face casings beside the control rod; both go back.
    place "$x" $((F2_Y0 + 2)) $((F2_Z0 + 1)) bigreactors:basic_reactorcasing
    place "$((x + 2))" $((F2_Y0 + 2)) $((F2_Z0 + 1)) bigreactors:basic_reactorcasing
    i=$((i + 1))
done
ctl wait 40
i=0
while [ "$i" -lt "$F2_UNITS" ]; do
    x=$((F2_X0 + 5 * i))
    line=$(status "$x" $((F2_Y0 + 1)) "$F2_Z0")
    echo "  unit $i: $line"
    case "$line" in
        *"formed 3x3x3"*) ;;
        *) fail "unit $i did not recover after its casing was replaced: $line" ;;
    esac
    i=$((i + 1))
done

fi  # ONLY_NEW=0: phases A-F

# ---------------------------------------------------------------------------
# G. A stack larger than the tank's room keeps its remainder (0.2.5, finding 4)
# ---------------------------------------------------------------------------
if want G; then
echo "== G: a 4-ingot stack into a tank with room for one keeps three in the port =="
GX0=105
GZ0=6
G_CONTROLLER="$GX0 $((Y0 + 1)) $GZ0"
G_PORT="$GX0 $((Y0 + 1)) $((GZ0 + 2))"
fill_box "$GX0" "$Y0" "$GZ0" "$((GX0 + 2))" $((Y0 + 2)) "$((GZ0 + 2))" bigreactors:basic_reactorcasing
place "$GX0" $((Y0 + 1)) "$GZ0" bigreactors:basic_reactorcontroller
place "$GX0" $((Y0 + 1)) "$((GZ0 + 2))" bigreactors:basic_reactorsolidaccessport
place "$((GX0 + 1))" $((Y0 + 1)) "$((GZ0 + 1))" bigreactors:basic_reactorfuelrod
place "$((GX0 + 1))" $((Y0 + 2)) "$((GZ0 + 1))" bigreactors:basic_reactorcontrolrod
ctl wait 6
line=$(status $G_CONTROLLER)
echo "  $line"
case "$line" in
    *"formed 3x3x3, 1 fuel rods, 1 control rods"*) ;;
    *) fail "the phase-G reactor did not form: $line" ;;
esac
# Three ingots fill 3,000 of the tank's 4,000 mB. The reactor stays off, so nothing burns.
end "tp @s 104.5 101 7.5" >/dev/null
ctl wait 4
ctl container $G_PORT bigreactors:yellorium_ingot 3 >/dev/null
ctl wait 10
line=$(status $G_CONTROLLER)
echo "  after three ingots: $line"
[ "$(fuel_of "$line")" = 3000 ] || fail "the tank did not take the first three ingots: $line"
# A stack of four now finds room for one: the other three must stay in the slot.
ctl container $G_PORT bigreactors:yellorium_ingot 4 >/dev/null
ctl wait 10
line=$(status $G_CONTROLLER)
echo "  after a four-ingot stack: $line"
[ "$(fuel_of "$line")" = 4000 ] || fail "the tank did not stop at its 4,000 mB: $line"
port_line=$(status $G_PORT)
echo "  $port_line"
case "$port_line" in
    *"bigreactors:yellorium_ingot x3"*) ;;
    *) fail "the access port reads '$port_line', not the three ingots the tank had no room for" ;;
esac
echo "  one ingot of four went into the tank; three stayed in the slot"
fi

# ---------------------------------------------------------------------------
# H. A rebuilt-smaller machine leaves its old port inert (0.2.5, finding 3)
# ---------------------------------------------------------------------------
if want H; then
echo "== H: rebuild a 5x5x5 energizer smaller around its controller =="
# Reactor H1 charges the energizer through the OLD port: its tap is against (118,102,6).
H1X0=115
H1Z0=6
H1_CONTROLLER="$H1X0 $((Y0 + 1)) $H1Z0"
H1_PORT="$H1X0 $((Y0 + 1)) $((H1Z0 + 2))"
H1_TAP="$((H1X0 + 2)) $((Y0 + 1)) $H1Z0"
HX0=118
HZ0=5
H_CONTROLLER="$((HX0 + 4)) $Y0 $((HZ0 + 4))"
H_OLD_PORT="$HX0 $((Y0 + 1)) $((HZ0 + 1))"
H_NEW_PORT="$((HX0 + 4)) $((Y0 + 1)) $((HZ0 + 2))"
fill_box "$H1X0" "$Y0" "$H1Z0" "$((H1X0 + 2))" $((Y0 + 2)) "$((H1Z0 + 2))" bigreactors:basic_reactorcasing
place "$H1X0" $((Y0 + 1)) "$H1Z0" bigreactors:basic_reactorcontroller
place "$H1X0" $((Y0 + 1)) "$((H1Z0 + 2))" bigreactors:basic_reactorsolidaccessport
place $H1_TAP bigreactors:basic_reactorpowertapfe_active
place "$((H1X0 + 1))" $((Y0 + 1)) "$((H1Z0 + 1))" bigreactors:basic_reactorfuelrod
place "$((H1X0 + 1))" $((Y0 + 2)) "$((H1Z0 + 1))" bigreactors:basic_reactorcontrolrod
build_energizer5 "$HX0" "$Y0" "$HZ0"
place $H_CONTROLLER bigreactors:energizercontroller
place $H_OLD_PORT bigreactors:energizerpowerportfe
place $H_NEW_PORT bigreactors:energizerpowerportfe
ctl wait 8
line=$(status $H_CONTROLLER)
echo "  $line"
case "$line" in
    *"formed 5x5x5, 27 cells"*) ;;
    *) fail "the 5x5x5 energizer did not form: $line" ;;
esac
case "$(status $H_OLD_PORT)" in
    *"not formed"*) fail "the old port is not a member of the 5x5x5" ;;
esac
# Both machines on; H1 is fuelled so its tap has FE to give the energizer.
click_from 114.5 101 7.5 $H1_CONTROLLER west
ctl container $H1_PORT bigreactors:yellorium_ingot 4 >/dev/null
# East of the controller's east face: the spot south of it holds a content-grid block.
click_from 123.5 101 9.5 $H_CONTROLLER east
line=$(status $H_CONTROLLER)
[ "$(active_of "$line")" = true ] || fail "the 5x5x5 energizer did not switch on: $line"
ctl wait 200
line=$(status $H_CONTROLLER)
filled=$(energy_of "$line")
echo "  before the rebuild: $line"
[ "$filled" -gt 0 ] || fail "H1's tap did not charge the machine through the old port: $line"

echo "  -- rebuild the same controller into a 3x3x3: (118..122,101..105,5..9) -> (120..122,101..103,7..9)"
# The old port (118,102,6) is deliberately NOT broken: it is the block the player left
# standing outside the smaller box, with whatever it remembers about the machine.
fill_box "$HX0" $((Y0 + 2)) "$HZ0" "$HX0" $((Y0 + 4)) "$((HZ0 + 4))" minecraft:air
fill_box "$HX0" "$Y0" "$HZ0" "$HX0" "$Y0" "$((HZ0 + 4))" minecraft:air
fill_box "$HX0" $((Y0 + 1)) "$HZ0" "$HX0" $((Y0 + 1)) "$HZ0" minecraft:air
fill_box "$HX0" $((Y0 + 1)) "$((HZ0 + 2))" "$HX0" $((Y0 + 1)) "$((HZ0 + 4))" minecraft:air
fill_box "$((HX0 + 1))" "$Y0" "$HZ0" "$((HX0 + 4))" $((Y0 + 4)) "$((HZ0 + 4))" minecraft:air
for y in "$Y0" $((Y0 + 1)) $((Y0 + 2)); do
    fill_box "$((HX0 + 2))" "$y" "$((HZ0 + 2))" "$((HX0 + 4))" "$y" "$((HZ0 + 4))" bigreactors:energizercasing
done
place "$((HX0 + 3))" $((Y0 + 1)) "$((HZ0 + 3))" bigreactors:energizercell
place $H_CONTROLLER bigreactors:energizercontroller
place $H_NEW_PORT bigreactors:energizerpowerportfe
ctl wait 12
[ "$(block_name "$HX0" $((Y0 + 1)) $((HZ0 + 1)))" = bigreactors:energizerpowerportfe ] \
    || fail "the old port did not survive the rebuild"
line=$(status $H_CONTROLLER)
echo "  $line"
case "$line" in
    *"formed 3x3x3, 1 cells"*) ;;
    *) fail "the smaller rebuild did not form: $line" ;;
esac
new_port_line=$(status $H_NEW_PORT)
echo "  new port: $new_port_line"
case "$new_port_line" in
    *"not formed"*) fail "the new port is not a member of the smaller machine: $new_port_line" ;;
esac
old_port_line=$(status $H_OLD_PORT)
echo "  old port: $old_port_line"
case "$old_port_line" in
    *"not formed"*) ;;
    *) fail "the detached old port still answers for the machine: $old_port_line" ;;
esac
# The rebuilt machine is fresh, so its buffer starts empty. Its old port is still beside
# H1's tap, which is full and offers its FE into that very block every level tick; if the
# port still reached the machine the buffer could not stay at zero.
# East of the controller's east face: the spot south of it holds a content-grid block.
click_from 123.5 101 9.5 $H_CONTROLLER east
line=$(status $H_CONTROLLER)
[ "$(active_of "$line")" = true ] || fail "the rebuilt energizer did not switch on: $line"
e0=$(energy_of "$line")
tap_line=$(status $H1_TAP)
tap_energy=$(energy_of "$tap_line" || echo 0)
echo "  before the wait: energizer $e0 FE, H1's tap $tap_energy FE ($tap_line)"
[ "$(active_of "$(status $H1_CONTROLLER)")" = true ] \
    || fail "H1 switched itself off, so the detached-port control is vacuous"
[ "$tap_energy" -gt 0 ] || fail "H1's tap has no FE, so the detached-port control is vacuous"
ctl wait 200
e1=$(energy_of "$(status $H_CONTROLLER)")
echo "  after 200 ticks: energizer $e0 -> $e1 FE while the tap offers its buffer to the old port"
[ "$e1" = "$e0" ] \
    || fail "the detached old port still charged the machine ($e0 -> $e1 FE)"
[ "$e1" = 0 ] || fail "an uncharged rebuilt machine holds $e1 FE"

echo "  -- the new port still works: reactor H2's tap stands against it"
H2X0=123
H2Z0=5
H2_CONTROLLER="$((H2X0 + 2)) $((Y0 + 1)) $H2Z0"
H2_TAP="$H2X0 $((Y0 + 1)) $((H2Z0 + 2))"
H2_PORT="$((H2X0 + 2)) $((Y0 + 1)) $((H2Z0 + 1))"
fill_box "$H2X0" "$Y0" "$H2Z0" "$((H2X0 + 2))" $((Y0 + 2)) "$((H2Z0 + 2))" bigreactors:basic_reactorcasing
place $H2_CONTROLLER bigreactors:basic_reactorcontroller
place $H2_PORT bigreactors:basic_reactorsolidaccessport
place $H2_TAP bigreactors:basic_reactorpowertapfe_active
place "$((H2X0 + 1))" $((Y0 + 1)) "$((H2Z0 + 1))" bigreactors:basic_reactorfuelrod
place "$((H2X0 + 1))" $((Y0 + 2)) "$((H2Z0 + 1))" bigreactors:basic_reactorcontrolrod
ctl wait 8
click_from 126.5 101 6.5 $H2_PORT east
ctl container $H2_PORT bigreactors:yellorium_ingot 4 >/dev/null
click_from 126.5 101 5.5 $H2_CONTROLLER east
line=$(status $H2_CONTROLLER)
[ "$(active_of "$line")" = true ] || fail "reactor H2 did not switch on: $line"
e2=$(energy_of "$(status $H_CONTROLLER)")
ctl wait 200
e3=$(energy_of "$(status $H_CONTROLLER)")
echo "  after H2's tap: energizer $e2 -> $e3 FE through the new port"
[ "$e3" -gt "$e2" ] || fail "the new port did not accept FE from H2's tap ($e2 -> $e3 FE)"
fi

# ---------------------------------------------------------------------------
# I. Ports are visited once per machine per tick (0.2.5, finding 2)
# ---------------------------------------------------------------------------
if want I; then
echo "== I: two controllers and two ports cost two visits a tick, and none while off =="
IX0=129
IZ0=5
I_CONTROLLER="$((IX0 + 2)) $((Y0 + 1)) $IZ0"
fill_box "$IX0" "$Y0" "$IZ0" "$((IX0 + 2))" $((Y0 + 2)) "$((IZ0 + 2))" bigreactors:energizercasing
place "$((IX0 + 1))" $((Y0 + 1)) "$((IZ0 + 1))" bigreactors:energizercell
place $I_CONTROLLER bigreactors:energizercontroller
place "$((IX0 + 2))" $((Y0 + 1)) "$((IZ0 + 1))" bigreactors:energizercontroller
place "$IX0" $((Y0 + 1)) "$IZ0" bigreactors:energizerpowerportfe
place "$IX0" $((Y0 + 1)) "$((IZ0 + 1))" bigreactors:energizerpowerportfe
ctl wait 10
line=$(status $I_CONTROLLER)
echo "  $line"
case "$line" in
    *"formed 3x3x3, 1 cells"*) ;;
    *) fail "the two-controller energizer did not form: $line" ;;
esac
click_from 132.5 101 5.5 $I_CONTROLLER east
ctl wait 20
line=$(status $I_CONTROLLER)
visits=$(sed -nE 's/.* visits=([0-9]+).*/\1/p' <<<"$line")
echo "  visits a tick: $line"
[ "$(active_of "$line")" = true ] || fail "the two-controller energizer did not switch on: $line"
[ "$visits" = 2 ] \
    || fail "the machine served '$visits' port visits a tick, not one per port (2): $line"
click_from 132.5 101 5.5 $I_CONTROLLER east
ctl wait 20
line=$(status $I_CONTROLLER)
visits=$(sed -nE 's/.* visits=([0-9]+).*/\1/p' <<<"$line")
echo "  visits a tick while off: $line"
[ "$(active_of "$line")" = false ] || fail "the energizer did not switch off: $line"
[ "$visits" = 0 ] || fail "an off machine served '$visits' port visits a tick: $line"
echo "  two controllers on one machine: two port visits a tick when on, none when off"
fi

# ---------------------------------------------------------------------------
# J. One master per reactor (0.2.7): two controllers, one simulation
# ---------------------------------------------------------------------------
if want J; then
echo "== J: a reactor with two controllers simulates once (energizer sink accounts the FE) =="
JX0=128
JZ0=18
J_CONTROLLER_A="$JX0 $((Y0 + 1)) $JZ0"
J_CONTROLLER_B="$((JX0 + 2)) $((Y0 + 1)) $((JZ0 + 2))"
J_PORT="$((JX0 + 2)) $((Y0 + 1)) $((JZ0 + 1))"
J_TAP="$((JX0 + 1)) $((Y0 + 1)) $JZ0"
J_E_X0=$JX0
J_E_Z0=$((JZ0 - 3))
J_E_CONTROLLER="$J_E_X0 $((Y0 + 1)) $((J_E_Z0 + 1))"
J_E_PORT="$((J_E_X0 + 1)) $((Y0 + 1)) $((J_E_Z0 + 2))"
# The sink energizer first: its input port stands against the reactor tap, on
# the shared face's middle, so every FE the tap pushes leaves the tap buffer
# for the energizer and the accounting below can never saturate at 50,000.
build_energizer3 "$J_E_X0" "$Y0" "$J_E_Z0"
place $J_E_CONTROLLER bigreactors:energizercontroller
place $J_E_PORT bigreactors:energizerpowerportfe
ctl wait 6
click_from "$((J_E_X0 - 1)).5" 101 "$((J_E_Z0 + 1)).5" $J_E_CONTROLLER west
line=$(status $J_E_CONTROLLER)
echo "  sink energizer: $line"
[ "$(active_of "$line")" = true ] || fail "the phase-J sink energizer did not switch on: $line"
for y in "$Y0" $((Y0 + 1)) $((Y0 + 2)); do
    fill_box "$JX0" "$y" "$JZ0" "$((JX0 + 2))" "$y" "$((JZ0 + 2))" bigreactors:basic_reactorcasing
done
place "$((JX0 + 1))" $((Y0 + 1)) "$((JZ0 + 1))" bigreactors:basic_reactorfuelrod
place "$((JX0 + 1))" $((Y0 + 2)) "$((JZ0 + 1))" bigreactors:basic_reactorcontrolrod
place $J_PORT bigreactors:basic_reactorsolidaccessport
place $J_TAP bigreactors:basic_reactorpowertapfe_active
place $J_CONTROLLER_A bigreactors:basic_reactorcontroller
place $J_CONTROLLER_B bigreactors:basic_reactorcontroller
ctl wait 8
line=$(status $J_CONTROLLER_A)
echo "  controller A: $line"
case "$line" in
    *"formed 3x3x3, 1 fuel rods, 1 control rods"*) ;;
    *) fail "the phase-J reactor did not form at controller A: $line" ;;
esac
line_b=$(status $J_CONTROLLER_B)
echo "  controller B: $line_b"
case "$line_b" in
    *"formed 3x3x3, 1 fuel rods, 1 control rods"*) ;;
    *) fail "the phase-J reactor did not form at controller B: $line_b" ;;
esac
ctl container $J_PORT bigreactors:yellorium_ingot 4 >/dev/null
ctl wait 8
# Click B first, then A: on a one-master machine both clicks address the same
# switch (on, then off again, so top A back on below); on a per-controller
# machine each click switches only its own controller on.
click_from "$((JX0 + 3)).5" 101 "$((JZ0 + 2)).5" $J_CONTROLLER_B east
ctl wait 6
a_active=$(active_of "$(status $J_CONTROLLER_A)")
b_active=$(active_of "$(status $J_CONTROLLER_B)")
echo "  after clicking B: A active=$a_active, B active=$b_active"
click_from "$((JX0 - 1)).5" 101 "$JZ0.5" $J_CONTROLLER_A west
ctl wait 6
a_active=$(active_of "$(status $J_CONTROLLER_A)")
b_active=$(active_of "$(status $J_CONTROLLER_B)")
echo "  after clicking A: A active=$a_active, B active=$b_active"
tries=0
while [ "$a_active" != true ] || [ "$b_active" != true ]; do
    tries=$((tries + 1))
    [ "$tries" -le 3 ] || fail "could not switch the phase-J reactor on from both controllers (A=$a_active B=$b_active)"
    click_from "$((JX0 - 1)).5" 101 "$JZ0.5" $J_CONTROLLER_A west
    ctl wait 6
    a_active=$(active_of "$(status $J_CONTROLLER_A)")
    b_active=$(active_of "$(status $J_CONTROLLER_B)")
    echo "  after topping up via A: A active=$a_active, B active=$b_active"
done
# A second four ingots: the one-master tank is already full, so they stay in
# the port; a second controller's own tank would take them and simulate too.
ctl container $J_PORT bigreactors:yellorium_ingot 4 >/dev/null
ctl wait 10
line=$(status $J_CONTROLLER_A)
echo "  controller A after the second feed: $line"
# Near-full, not exactly 4000: the reactor has been on (and burning ~0.028 mB/t)
# since the clicks above, so a few mB are already waste. What matters is that
# the second feed found no room for a whole ingot in the one tank.
awk -v fuel="$(fuel_of "$line")" 'BEGIN { exit !(fuel >= 3990 && fuel <= 4000) }' \
    || fail "controller A does not read a near-full tank after the feeds: $line"
ctl wait 300
line=$(status $J_CONTROLLER_A)
tap_line=$(status $J_TAP)
sink_line=$(status $J_E_CONTROLLER)
total0=$(( $(energy_of "$line" || echo 0) + $(energy_of "$tap_line" || echo 0) + $(energy_of "$sink_line" || echo 0) ))
fuel_a0=$(fuel_of "$line")
fuel_b0=$(fuel_of "$(status $J_CONTROLLER_B)")
t0=$(field "$tap_line" "t=")
echo "  t=$t0: accounted $total0 FE (reactor $(energy_of "$line") + tap $(energy_of "$tap_line") + sink $(energy_of "$sink_line")), fuel A $fuel_a0 B $fuel_b0 mB"
[ "$(energy_of "$sink_line")" -gt 0 ] \
    || fail "the sink energizer took no FE, so the accounting below is vacuous: $sink_line"
ctl wait 100
line=$(status $J_CONTROLLER_A)
tap_line=$(status $J_TAP)
sink_line=$(status $J_E_CONTROLLER)
line_b=$(status $J_CONTROLLER_B)
total1=$(( $(energy_of "$line" || echo 0) + $(energy_of "$tap_line" || echo 0) + $(energy_of "$sink_line" || echo 0) ))
dt=$(( $(field "$tap_line" "t=") - t0 ))
rate=$(awk -v a="$total0" -v b="$total1" -v d="$dt" 'BEGIN { printf "%.1f", (b - a) / d }')
fuel_a1=$(fuel_of "$line")
fuel_b1=$(fuel_of "$line_b")
echo "  $dt ticks: accounted $total0 -> $total1 FE, $rate FE/t (one simulation 126.8, two ~253.6); fuel A $fuel_a0 -> $fuel_a1, B $fuel_b0 -> $fuel_b1 mB"
echo "  controller B: $line_b"
rate_lo=118
rate_hi=132
if [ "${SELFTEST:-}" = "master-per-reactor" ]; then
    echo "  SELFTEST=master-per-reactor: expecting the doubled rate (selftest: must fail)"
    rate_lo=246
    rate_hi=262
fi
awk -v rate="$rate" -v lo="$rate_lo" -v hi="$rate_hi" 'BEGIN { exit !(rate > lo && rate < hi) }' \
    || fail "a two-controller reactor made $rate FE/t, not one simulation at ~126.8 FE/t: $line"
used_a=$((fuel_a0 - fuel_a1))
used_b=$((fuel_b0 - fuel_b1))
awk -v used="$used_a" -v d="$dt" 'BEGIN { exit !(used >= d * 0.02 && used <= d * 0.04) }' \
    || fail "controller A burned $used_a mB in $dt ticks, not ~0.028 mB/t: $line"
awk -v used="$used_b" -v d="$dt" 'BEGIN { exit !(used >= d * 0.02 && used <= d * 0.04) }' \
    || fail "controller B burned $used_b mB in $dt ticks, not ~0.028 mB/t: $line_b"
[ "$(active_of "$line")" = true ] || fail "controller A does not read the machine on: $line"
[ "$(active_of "$line_b")" = true ] || fail "controller B does not read the machine on: $line_b"
awk -v a="$fuel_a1" -v b="$fuel_b1" 'BEGIN { d = a - b; if (d < 0) d = -d; exit !(d <= 2) }' \
    || fail "controllers A and B read different tanks ($fuel_a1 vs $fuel_b1 mB): $line / $line_b"
echo "  two controllers, one simulation: ~126.8 FE/t and ~0.028 mB/t read from both controllers"
fi

# ---------------------------------------------------------------------------
# K. Control-rod insertion (0.2.8): 50% steady, 100% stops fuel, 0% reproduces
# ---------------------------------------------------------------------------
if want K; then
echo "== K: control-rod insertion scales radiation and fuel use (3x3x3 at 4,000 mB) =="
KX0=105
KZ0=18
K_CONTROLLER="$KX0 $((Y0 + 1)) $KZ0"
K_PORT="$((KX0 + 2)) $((Y0 + 1)) $((KZ0 + 1))"
K_TAP="$((KX0 + 1)) $((Y0 + 1)) $KZ0"
for y in "$Y0" $((Y0 + 1)) $((Y0 + 2)); do
    fill_box "$KX0" "$y" "$KZ0" "$((KX0 + 2))" "$y" "$((KZ0 + 2))" bigreactors:basic_reactorcasing
done
place "$((KX0 + 1))" $((Y0 + 1)) "$((KZ0 + 1))" bigreactors:basic_reactorfuelrod
place "$((KX0 + 1))" $((Y0 + 2)) "$((KZ0 + 1))" bigreactors:basic_reactorcontrolrod
place $K_CONTROLLER bigreactors:basic_reactorcontroller
place $K_PORT bigreactors:basic_reactorsolidaccessport
place $K_TAP bigreactors:basic_reactorpowertapfe_active
ctl wait 8
line=$(status $K_CONTROLLER)
echo "  controller: $line"
case "$line" in
    *"formed 3x3x3, 1 fuel rods, 1 control rods"*) ;;
    *) fail "the phase-K reactor did not form: $line" ;;
esac
# A package with insertion reads 0% on a fresh reactor. The delivered 0.2.7
# status has no insertion field at all: note that and continue, so the leg
# reaches the 50% rate assertion below and fails there at the retracted rate
# (the counterfactual this phase exists for) instead of at a missing field.
k_ins=$(insertion_of "$line")
have_insertion=1
if [ -z "$k_ins" ]; then
    have_insertion=0
    echo "  no insertion field in status (a pre-insertion package); continuing to the rate assertion it must fail"
elif [ "$k_ins" != 0 ]; then
    fail "a fresh reactor reads insertion $k_ins%, not 0%: $line"
fi
say "bigreactors insertion $K_CONTROLLER 50"
ctl wait 6
line=$(status $K_CONTROLLER)
echo "  after insertion 50: $line"
k_ins=$(insertion_of "$line")
if [ "$have_insertion" = 1 ] && [ "$k_ins" != 50 ]; then
    fail "insertion 50 did not take (reads '${k_ins:-missing}%'): $line"
fi
if [ "$have_insertion" = 1 ]; then
    # Clamp control, still off and unfuelled: 150% upstream clamps to 100%.
    say "bigreactors insertion $K_CONTROLLER 150"
    ctl wait 6
    line=$(status $K_CONTROLLER)
    echo "  after insertion 150 (clamp control): $line"
    [ "$(insertion_of "$line")" = 100 ] \
        || fail "insertion 150 did not clamp to 100%: $line"
    say "bigreactors insertion $K_CONTROLLER 50"
    ctl wait 6
    line=$(status $K_CONTROLLER)
    echo "  back at insertion 50: $line"
    [ "$(insertion_of "$line")" = 50 ] \
        || fail "insertion did not return to 50%: $line"
fi
ctl container $K_PORT bigreactors:yellorium_ingot 4 >/dev/null
ctl wait 8
line=$(status $K_CONTROLLER)
echo "  fuelled: $line"
[ "$(fuel_of "$line")" = 4000 ] || fail "the phase-K tank did not take 4,000 mB: $line"
click_from "$((KX0 - 1)).5" 101 "$KZ0.5" $K_CONTROLLER west
line=$(status $K_CONTROLLER)
echo "  switched on: $line"
[ "$(active_of "$line")" = true ] || fail "the phase-K reactor did not switch on: $line"

echo "  -- insertion 50: warm to steady state, then measure a 100-tick window"
ctl wait 300
line=$(status $K_CONTROLLER)
tap_line=$(status $K_TAP)
k_total0=$(( $(energy_of "$line" || echo 0) + $(energy_of "$tap_line" || echo 0) ))
k_fuel0=$(fuel_of "$line")
k_t0=$(field "$tap_line" "t=")
echo "  t=$k_t0: $k_total0 FE total, fuel $k_fuel0 mB: $line"
ctl wait 100
line=$(status $K_CONTROLLER)
tap_line=$(status $K_TAP)
k_total1=$(( $(energy_of "$line" || echo 0) + $(energy_of "$tap_line" || echo 0) ))
k_dt=$(( $(field "$tap_line" "t=") - k_t0 ))
k_rate=$(awk -v a="$k_total0" -v b="$k_total1" -v d="$k_dt" 'BEGIN { printf "%.2f", (d > 0 ? (b - a) / d : 0) }')
k_used=$((k_fuel0 - $(fuel_of "$line")))
echo "  $k_dt ticks: $k_total0 -> $k_total1 FE, $k_rate FE/t at insertion 50 (predicted 90.3, retracted 126.8); fuel $k_fuel0 -> $(fuel_of "$line") mB ($k_used in window)"
echo "  $line"
k_lo=85
k_hi=96
if [ "${SELFTEST:-}" = "insertion" ]; then
    echo "  SELFTEST=insertion: expecting the retracted rate (selftest: must fail)"
    k_lo=123
    k_hi=131
fi
awk -v rate="$k_rate" -v lo="$k_lo" -v hi="$k_hi" 'BEGIN { exit !(rate > lo && rate < hi) }' \
    || fail "insertion 50 made $k_rate FE/t, not the predicted ~90.3 FE/t: $line"
awk -v used="$k_used" -v d="$k_dt" 'BEGIN { r = (d > 0 ? used / d : 0); exit !(r >= 0.005 && r <= 0.025) }' \
    || fail "insertion 50 burned $k_used mB in $k_dt ticks, not the halved ~0.014 mB/t: $line"
awk -v heat="$(heat_of "$line")" 'BEGIN { exit !(heat > 290 && heat < 330) }' \
    || fail "insertion 50 reactor heat is $(heat_of "$line"), not the predicted ~309: $line"
echo "  insertion 50 steady: $k_rate FE/t, $k_used mB in $k_dt ticks, heat $(heat_of "$line")"

echo "  -- insertion 100: no fuel use while the stored heat radiates away"
say "bigreactors insertion $K_CONTROLLER 100"
ctl wait 6
line=$(status $K_CONTROLLER)
echo "  at insertion 100: $line"
if [ "$have_insertion" = 1 ]; then
    [ "$(insertion_of "$line")" = 100 ] \
        || fail "insertion 100 did not take: $line"
fi
k_fuel100=$(fuel_of "$line")
k_waste100=$(waste_of "$line")
k_total100=$(( $(energy_of "$line" || echo 0) + $(energy_of "$(status $K_TAP)" || echo 0) ))
ctl wait 200
line=$(status $K_CONTROLLER)
echo "  after 200 ticks at 100%: $line"
[ "$(fuel_of "$line")" = "$k_fuel100" ] \
    || fail "insertion 100 burned fuel ($k_fuel100 -> $(fuel_of "$line") mB): $line"
[ "$(waste_of "$line")" = "$k_waste100" ] \
    || fail "insertion 100 made waste ($k_waste100 -> $(waste_of "$line")): $line"
k_total200=$(( $(energy_of "$line" || echo 0) + $(energy_of "$(status $K_TAP)" || echo 0) ))
[ "$k_total200" -gt "$k_total100" ] \
    || fail "stored heat did not radiate into FE at insertion 100 ($k_total100 -> $k_total200): $line"
awk -v heat="$(heat_of "$line")" 'BEGIN { exit !(heat < 80) }' \
    || fail "reactor heat at insertion 100 after 200 ticks is $(heat_of "$line"), not radiated below 80: $line"
awk -v heat="$(fuel_heat_of "$line")" 'BEGIN { exit !(heat < 250) }' \
    || fail "fuel heat at insertion 100 after 200 ticks is $(fuel_heat_of "$line"), not radiated below 250: $line"
echo "  stored heat radiated: FE $k_total100 -> $k_total200, heat $(heat_of "$line"), fuel heat $(fuel_heat_of "$line"), fuel unchanged $k_fuel100 mB"
# The FE tail decays: the next 100 ticks must make almost nothing.
line=$(status $K_CONTROLLER)
tap_line=$(status $K_TAP)
k_total0=$(( $(energy_of "$line" || echo 0) + $(energy_of "$tap_line" || echo 0) ))
k_t0=$(field "$tap_line" "t=")
ctl wait 100
line=$(status $K_CONTROLLER)
tap_line=$(status $K_TAP)
k_total1=$(( $(energy_of "$line" || echo 0) + $(energy_of "$tap_line" || echo 0) ))
k_dt=$(( $(field "$tap_line" "t=") - k_t0 ))
k_rate=$(awk -v a="$k_total0" -v b="$k_total1" -v d="$k_dt" 'BEGIN { printf "%.2f", (d > 0 ? (b - a) / d : 0) }')
echo "  $k_dt ticks at 100%: $k_rate FE/t (decayed tail, not 126.8): $line"
awk -v rate="$k_rate" 'BEGIN { exit !(rate >= 0 && rate < 10) }' \
    || fail "insertion 100 still made $k_rate FE/t after 300 ticks: $line"
awk -v heat="$(heat_of "$line")" 'BEGIN { exit !(heat < 50) }' \
    || fail "reactor heat at insertion 100 after 300 ticks is $(heat_of "$line"), not below 50: $line"

echo "  -- insertion 0: the retracted rate reproduces exactly"
say "bigreactors insertion $K_CONTROLLER 0"
ctl wait 6
line=$(status $K_CONTROLLER)
echo "  at insertion 0: $line"
if [ "$have_insertion" = 1 ]; then
    [ "$(insertion_of "$line")" = 0 ] \
        || fail "insertion 0 did not take: $line"
fi
ctl wait 200
line=$(status $K_CONTROLLER)
tap_line=$(status $K_TAP)
k_total0=$(( $(energy_of "$line" || echo 0) + $(energy_of "$tap_line" || echo 0) ))
k_fuel0=$(fuel_of "$line")
k_t0=$(field "$tap_line" "t=")
echo "  rewarmed t=$k_t0: $k_total0 FE total, fuel $k_fuel0 mB: $line"
ctl wait 100
line=$(status $K_CONTROLLER)
tap_line=$(status $K_TAP)
k_total1=$(( $(energy_of "$line" || echo 0) + $(energy_of "$tap_line" || echo 0) ))
k_dt=$(( $(field "$tap_line" "t=") - k_t0 ))
k_rate=$(awk -v a="$k_total0" -v b="$k_total1" -v d="$k_dt" 'BEGIN { printf "%.2f", (d > 0 ? (b - a) / d : 0) }')
k_used=$((k_fuel0 - $(fuel_of "$line")))
echo "  $k_dt ticks: $k_rate FE/t at insertion 0 (upstream 126.8); fuel $k_fuel0 -> $(fuel_of "$line") mB ($k_used)"
echo "  $line"
awk -v rate="$k_rate" 'BEGIN { exit !(rate > 123 && rate < 130) }' \
    || fail "insertion 0 made $k_rate FE/t, not the reproduced 126.8 FE/t: $line"
awk -v used="$k_used" -v d="$k_dt" 'BEGIN { r = (d > 0 ? used / d : 0); exit !(r >= 0.02 && r <= 0.04) }' \
    || fail "insertion 0 burned $k_used mB in $k_dt ticks, not ~0.028 mB/t: $line"
awk -v heat="$(heat_of "$line")" 'BEGIN { exit !(heat > 410 && heat < 432) }' \
    || fail "insertion 0 reactor heat is $(heat_of "$line"), not the upstream ~426: $line"
echo "  insertion 0 reproduces 126.8 FE/t: $k_rate FE/t, heat $(heat_of "$line")"
fi

# ---------------------------------------------------------------------------
# L. Solid moderators (0.2.9): crossed interior cells change the steady rate
# ---------------------------------------------------------------------------
if want L; then
echo "== L: solid moderators in the crossed cells (5x3x5, one rod, 4,000 mB) =="
LX0=110
LZ0=18
L_CONTROLLER="$LX0 $((Y0 + 1)) $((LZ0 + 2))"
L_PORT="$((LX0 + 4)) $((Y0 + 1)) $((LZ0 + 2))"
L_TAP="$((LX0 + 2)) $((Y0 + 1)) $LZ0"
L_FUEL="$((LX0 + 2)) $((Y0 + 1)) $((LZ0 + 2))"
for y in "$Y0" $((Y0 + 1)) $((Y0 + 2)); do
    fill_box "$LX0" "$y" "$LZ0" "$((LX0 + 4))" "$y" "$((LZ0 + 4))" bigreactors:basic_reactorcasing
done
# The fill made the whole box solid; the 3x1x3 interior is air (the swap below
# puts iron in eight of its nine cells).
fill_box "$((LX0 + 1))" $((Y0 + 1)) "$((LZ0 + 1))" "$((LX0 + 3))" $((Y0 + 1)) "$((LZ0 + 3))" minecraft:air
place $L_FUEL bigreactors:basic_reactorfuelrod
place "$((LX0 + 2))" $((Y0 + 2)) "$((LZ0 + 2))" bigreactors:basic_reactorcontrolrod
place $L_CONTROLLER bigreactors:basic_reactorcontroller
place $L_PORT bigreactors:basic_reactorsolidaccessport
place $L_TAP bigreactors:basic_reactorpowertapfe_active
ctl wait 8
line=$(status $L_CONTROLLER)
echo "  controller: $line"
case "$line" in
    *"formed 5x3x5, 1 fuel rods, 1 control rods"*) ;;
    *) fail "the phase-L reactor did not form: $line" ;;
esac
# A package with moderators reads 0 on an air interior. The delivered 0.2.8
# status has no moderators field: note that and continue, so the leg reaches
# the iron-swap assertion below and fails there (0.2.8 refuses the iron
# interior outright) instead of at a missing field.
l_mods=$(moderators_of "$line")
have_moderators=1
if [ -z "$l_mods" ]; then
    have_moderators=0
    echo "  no moderators field in status (a pre-moderator package); continuing to the swap assertion it must fail"
elif [ "$l_mods" != 0 ]; then
    fail "an air interior reads $l_mods moderators, not 0: $line"
fi
ctl container $L_PORT bigreactors:yellorium_ingot 4 >/dev/null
ctl wait 8
line=$(status $L_CONTROLLER)
echo "  fuelled: $line"
[ "$(fuel_of "$line")" = 4000 ] || fail "the phase-L tank did not take 4,000 mB: $line"
click_from "$((LX0 - 1)).5" 101 "$((LZ0 + 2)).5" $L_CONTROLLER west
line=$(status $L_CONTROLLER)
echo "  switched on (air control): $line"
[ "$(active_of "$line")" = true ] || fail "the phase-L reactor did not switch on: $line"

echo "  -- air-only control: warm to steady state, then measure a 100-tick window"
ctl wait 300
line=$(status $L_CONTROLLER)
tap_line=$(status $L_TAP)
l_total0=$(( $(energy_of "$line" || echo 0) + $(energy_of "$tap_line" || echo 0) ))
l_fuel0=$(fuel_of "$line")
l_t0=$(field "$tap_line" "t=")
echo "  t=$l_t0: $l_total0 FE total, fuel $l_fuel0 mB: $line"
ctl wait 100
line=$(status $L_CONTROLLER)
tap_line=$(status $L_TAP)
l_total1=$(( $(energy_of "$line" || echo 0) + $(energy_of "$tap_line" || echo 0) ))
l_dt=$(( $(field "$tap_line" "t=") - l_t0 ))
l_rate=$(awk -v a="$l_total0" -v b="$l_total1" -v d="$l_dt" 'BEGIN { printf "%.2f", (d > 0 ? (b - a) / d : 0) }')
l_used=$((l_fuel0 - $(fuel_of "$line")))
echo "  $l_dt ticks: $l_total0 -> $l_total1 FE, $l_rate FE/t air-only (predicted 145.80); fuel $l_fuel0 -> $(fuel_of "$line") mB ($l_used in window)"
echo "  $line"
awk -v rate="$l_rate" 'BEGIN { exit !(rate > 130 && rate < 160) }' \
    || fail "the air-only 5x3x5 made $l_rate FE/t, not the predicted ~145.80 FE/t: $line"
awk -v used="$l_used" -v d="$l_dt" 'BEGIN { r = (d > 0 ? used / d : 0); exit !(r >= 0.02 && r <= 0.04) }' \
    || fail "the air-only leg burned $l_used mB in $l_dt ticks, not the predicted ~0.028 mB/t: $line"
awk -v heat="$(heat_of "$line")" 'BEGIN { exit !(heat > 105 && heat < 130) }' \
    || fail "air-only reactor heat is $(heat_of "$line"), not the predicted ~117: $line"
awk -v heat="$(fuel_heat_of "$line")" 'BEGIN { exit !(heat > 1850 && heat < 2050) }' \
    || fail "air-only fuel heat is $(fuel_heat_of "$line"), not the predicted ~1943: $line"
echo "  air-only steady: $l_rate FE/t, $l_used mB in $l_dt ticks, heat $(heat_of "$line"), fuel heat $(fuel_heat_of "$line")"

echo "  -- swap the eight crossed interior cells to iron blocks"
for mx in $((LX0 + 1)) $((LX0 + 2)) $((LX0 + 3)); do
    for mz in $((LZ0 + 1)) $((LZ0 + 2)) $((LZ0 + 3)); do
        [ "$mx $mz" = "$((LX0 + 2)) $((LZ0 + 2))" ] && continue
        place "$mx" $((Y0 + 1)) "$mz" minecraft:iron_block
    done
done
ctl wait 8
line=$(status $L_CONTROLLER)
echo "  after the iron swap: $line"
case "$line" in
    *"formed 5x3x5"*) ;;
    *) fail "the moderator arrangement did not form (expected 8 iron moderator cells): $line" ;;
esac
if [ "$have_moderators" = 1 ]; then
    [ "$(moderators_of "$line")" = 8 ] \
        || fail "the iron interior reads $(moderators_of "$line") moderators, not 8: $line"
else
    fail "no moderators field after the iron swap (a pre-moderator package): $line"
fi

echo "  -- iron moderators: re-warm to steady state, then measure a 100-tick window"
ctl wait 300
line=$(status $L_CONTROLLER)
tap_line=$(status $L_TAP)
l_total0=$(( $(energy_of "$line" || echo 0) + $(energy_of "$tap_line" || echo 0) ))
l_fuel0=$(fuel_of "$line")
l_t0=$(field "$tap_line" "t=")
echo "  t=$l_t0: $l_total0 FE total, fuel $l_fuel0 mB: $line"
ctl wait 100
line=$(status $L_CONTROLLER)
tap_line=$(status $L_TAP)
l_total1=$(( $(energy_of "$line" || echo 0) + $(energy_of "$tap_line" || echo 0) ))
l_dt=$(( $(field "$tap_line" "t=") - l_t0 ))
l_rate=$(awk -v a="$l_total0" -v b="$l_total1" -v d="$l_dt" 'BEGIN { printf "%.2f", (d > 0 ? (b - a) / d : 0) }')
l_used=$((l_fuel0 - $(fuel_of "$line")))
echo "  $l_dt ticks: $l_total0 -> $l_total1 FE, $l_rate FE/t with iron moderators (predicted 295.37, air-only 145.80); fuel $l_fuel0 -> $(fuel_of "$line") mB ($l_used in window)"
echo "  $line"
l_lo=280
l_hi=312
if [ "${SELFTEST:-}" = "moderators" ]; then
    echo "  SELFTEST=moderators: expecting the air-only rate (selftest: must fail)"
    l_lo=130
    l_hi=160
fi
awk -v rate="$l_rate" -v lo="$l_lo" -v hi="$l_hi" 'BEGIN { exit !(rate > lo && rate < hi) }' \
    || fail "iron moderators made $l_rate FE/t, not the predicted ~295.37 FE/t: $line"
awk -v used="$l_used" -v d="$l_dt" 'BEGIN { r = (d > 0 ? used / d : 0); exit !(r >= 0.02 && r <= 0.04) }' \
    || fail "the iron leg burned $l_used mB in $l_dt ticks, not the predicted ~0.028 mB/t (burn is moderator-independent): $line"
awk -v heat="$(heat_of "$line")" 'BEGIN { exit !(heat > 200 && heat < 235) }' \
    || fail "iron reactor heat is $(heat_of "$line"), not the predicted ~217: $line"
awk -v heat="$(fuel_heat_of "$line")" 'BEGIN { exit !(heat > 340 && heat < 470) }' \
    || fail "iron fuel heat is $(fuel_heat_of "$line"), not the predicted ~402: $line"
echo "  iron moderators steady: $l_rate FE/t, $l_used mB in $l_dt ticks, heat $(heat_of "$line"), fuel heat $(fuel_heat_of "$line"), moderators $(moderators_of "$line")"
fi

# ---------------------------------------------------------------------------
# M. The reinforced variant (0.2.10): 30,000 FE/part, efficiency 1.0
# ---------------------------------------------------------------------------
if want M; then
echo "== M: the reinforced variant (3x3x3, one rod, 4,000 mB) =="
MX0=118
MZ0=20
M_CONTROLLER="$MX0 $((Y0 + 1)) $MZ0"
M_PORT="$((MX0 + 2)) $((Y0 + 1)) $((MZ0 + 1))"
M_TAP="$((MX0 + 1)) $((Y0 + 1)) $MZ0"
M_FUEL="$((MX0 + 1)) $((Y0 + 1)) $((MZ0 + 1))"
for y in "$Y0" $((Y0 + 1)) $((Y0 + 2)); do
    fill_box "$MX0" "$y" "$MZ0" "$((MX0 + 2))" "$y" "$((MZ0 + 2))" bigreactors:reinforced_reactorcasing
done
place $M_FUEL bigreactors:reinforced_reactorfuelrod
place "$((MX0 + 1))" $((Y0 + 2)) "$((MZ0 + 1))" bigreactors:reinforced_reactorcontrolrod
place $M_CONTROLLER bigreactors:reinforced_reactorcontroller
place $M_PORT bigreactors:reinforced_reactorsolidaccessport
place $M_TAP bigreactors:reinforced_reactorpowertapfe_active
ctl wait 8
line=$(status $M_CONTROLLER)
echo "  controller: $line"
case "$line" in
    *"formed 3x3x3, 1 fuel rods, 1 control rods"*) ;;
    *) fail "the reinforced 3x3x3 did not form: $line" ;;
esac
case "$line" in
    *"variant reinforced"*) ;;
    *) fail "the reinforced reactor does not read variant reinforced: $line" ;;
esac
[ "$(capacity_of "$line")" = 810000 ] \
    || fail "the reinforced capacity is $(capacity_of "$line"), not 810000 (30000 x 27 x 1.0): $line"
echo "  capacity 810000 FE (30000 x 27 x 1.0), variant reinforced"
ctl container $M_PORT bigreactors:yellorium_ingot 4 >/dev/null
ctl wait 8
line=$(status $M_CONTROLLER)
echo "  fuelled: $line"
[ "$(fuel_of "$line")" = 4000 ] || fail "the reinforced tank did not take 4,000 mB: $line"
click_from "$((MX0 - 1)).5" 101 "$MZ0.5" $M_CONTROLLER west
line=$(status $M_CONTROLLER)
echo "  switched on: $line"
[ "$(active_of "$line")" = true ] || fail "the reinforced reactor did not switch on: $line"

echo "  -- warm to steady state, then measure a 100-tick window (predicted 158.50 FE/t)"
ctl wait 300
line=$(status $M_CONTROLLER)
tap_line=$(status $M_TAP)
m_total0=$(( $(energy_of "$line" || echo 0) + $(energy_of "$tap_line" || echo 0) ))
m_fuel0=$(fuel_of "$line")
m_t0=$(field "$tap_line" "t=")
echo "  t=$m_t0: $m_total0 FE total, fuel $m_fuel0 mB: $line"
echo "  tap: $tap_line"
ctl wait 100
line=$(status $M_CONTROLLER)
tap_line=$(status $M_TAP)
m_total1=$(( $(energy_of "$line" || echo 0) + $(energy_of "$tap_line" || echo 0) ))
m_dt=$(( $(field "$tap_line" "t=") - m_t0 ))
m_rate=$(awk -v a="$m_total0" -v b="$m_total1" -v d="$m_dt" 'BEGIN { printf "%.2f", (d > 0 ? (b - a) / d : 0) }')
m_used=$((m_fuel0 - $(fuel_of "$line")))
echo "  $m_dt ticks: $m_total0 -> $m_total1 FE, $m_rate FE/t reinforced (predicted 158.50); fuel $m_fuel0 -> $(fuel_of "$line") mB ($m_used in window)"
echo "  $line"
m_lo=151
m_hi=166
if [ "${SELFTEST:-}" = "reinforced" ]; then
    echo "  SELFTEST=reinforced: expecting the basic rate (selftest: must fail)"
    m_lo=118
    m_hi=132
fi
awk -v rate="$m_rate" -v lo="$m_lo" -v hi="$m_hi" 'BEGIN { exit !(rate > lo && rate < hi) }' \
    || fail "the reinforced reactor made $m_rate FE/t, not the predicted ~158.50 FE/t: $line"
awk -v used="$m_used" -v d="$m_dt" 'BEGIN { r = (d > 0 ? used / d : 0); exit !(r >= 0.02 && r <= 0.04) }' \
    || fail "the reinforced leg burned $m_used mB in $m_dt ticks, not the predicted ~0.028 mB/t: $line"
awk -v heat="$(heat_of "$line")" 'BEGIN { exit !(heat > 415 && heat < 438) }' \
    || fail "reinforced reactor heat is $(heat_of "$line"), not the predicted 426.3: $line"
awk -v heat="$(fuel_heat_of "$line")" 'BEGIN { exit !(heat > 2010 && heat < 2160) }' \
    || fail "reinforced fuel heat is $(fuel_heat_of "$line"), not the predicted 2084.8: $line"
echo "  reinforced steady: $m_rate FE/t, $m_used mB in $m_dt ticks, heat $(heat_of "$line"), fuel heat $(fuel_heat_of "$line"), capacity $(capacity_of "$line")"
fi

# ---------------------------------------------------------------------------
# N. Reactor glass (0.2.11): same-variant glass shell parts, exterior-only
# ---------------------------------------------------------------------------
if want N; then
echo "== N: reactor glass (3x3x3 with a glass panel, both variants) =="
NX0=124
NZ0=20
N_CONTROLLER="$NX0 $((Y0 + 1)) $NZ0"
N_PORT="$((NX0 + 2)) $((Y0 + 1)) $((NZ0 + 1))"
N_TAP="$((NX0 + 1)) $((Y0 + 1)) $NZ0"
N_FUEL="$((NX0 + 1)) $((Y0 + 1)) $((NZ0 + 1))"
for y in "$Y0" $((Y0 + 1)) $((Y0 + 2)); do
    fill_box "$NX0" "$y" "$NZ0" "$((NX0 + 2))" "$y" "$((NZ0 + 2))" bigreactors:basic_reactorcasing
done
# The glass panel: the middle row of the south face.
for x in "$NX0" $((NX0 + 1)) $((NX0 + 2)); do
    place "$x" $((Y0 + 1)) "$((NZ0 + 2))" bigreactors:basic_reactorglass
done
place $N_FUEL bigreactors:basic_reactorfuelrod
place "$((NX0 + 1))" $((Y0 + 2)) "$((NZ0 + 1))" bigreactors:basic_reactorcontrolrod
place $N_CONTROLLER bigreactors:basic_reactorcontroller
place $N_PORT bigreactors:basic_reactorsolidaccessport
place $N_TAP bigreactors:basic_reactorpowertapfe_active
ctl wait 8
line=$(status $N_CONTROLLER)
echo "  controller: $line"
case "$line" in
    *"formed 3x3x3, 1 fuel rods, 1 control rods"*) ;;
    *) fail "the basic glass-panelled 3x3x3 did not form: $line" ;;
esac
[ "$(capacity_of "$line")" = 216000 ] \
    || fail "the basic glass capacity is $(capacity_of "$line"), not 216000 (10000 x 27 x 0.8, glass counts like casing): $line"
echo "  capacity 216000 FE (10000 x 27 x 0.8), glass panel counts as parts"
ctl container $N_PORT bigreactors:yellorium_ingot 4 >/dev/null
ctl wait 8
line=$(status $N_CONTROLLER)
echo "  fuelled: $line"
[ "$(fuel_of "$line")" = 4000 ] || fail "the glass reactor tank did not take 4,000 mB: $line"
click_from "$((NX0 - 1)).5" 101 "$NZ0.5" $N_CONTROLLER west
line=$(status $N_CONTROLLER)
echo "  switched on: $line"
[ "$(active_of "$line")" = true ] || fail "the glass reactor did not switch on: $line"

echo "  -- warm to steady state, then measure a 100-tick window (predicted 126.80 FE/t)"
ctl wait 300
line=$(status $N_CONTROLLER)
tap_line=$(status $N_TAP)
n_total0=$(( $(energy_of "$line" || echo 0) + $(energy_of "$tap_line" || echo 0) ))
n_fuel0=$(fuel_of "$line")
n_t0=$(field "$tap_line" "t=")
echo "  t=$n_t0: $n_total0 FE total, fuel $n_fuel0 mB: $line"
echo "  tap: $tap_line"
ctl wait 100
line=$(status $N_CONTROLLER)
tap_line=$(status $N_TAP)
n_total1=$(( $(energy_of "$line" || echo 0) + $(energy_of "$tap_line" || echo 0) ))
n_dt=$(( $(field "$tap_line" "t=") - n_t0 ))
n_rate=$(awk -v a="$n_total0" -v b="$n_total1" -v d="$n_dt" 'BEGIN { printf "%.2f", (d > 0 ? (b - a) / d : 0) }')
n_used=$((n_fuel0 - $(fuel_of "$line")))
echo "  $n_dt ticks: $n_total0 -> $n_total1 FE, $n_rate FE/t basic glass (predicted 126.80); fuel $n_fuel0 -> $(fuel_of "$line") mB ($n_used in window)"
echo "  $line"
# The window's low edge is wide because the two status reads are ticks apart
# (the L-slice bias): 126.80 predicted read 121.07 (N-only) and 114.70 (full
# run under load). The exact legs are the parsed capacity and both heats.
n_lo=110
n_hi=134
if [ "${SELFTEST:-}" = "glass" ]; then
    echo "  SELFTEST=glass: expecting the reinforced rate (selftest: must fail)"
    n_lo=151
    n_hi=166
fi
awk -v rate="$n_rate" -v lo="$n_lo" -v hi="$n_hi" 'BEGIN { exit !(rate > lo && rate < hi) }' \
    || fail "the basic glass reactor made $n_rate FE/t, not the predicted 126.80 FE/t: $line"
awk -v used="$n_used" -v d="$n_dt" 'BEGIN { r = (d > 0 ? used / d : 0); exit !(r >= 0.02 && r <= 0.04) }' \
    || fail "the basic glass leg burned $n_used mB in $n_dt ticks, not the predicted ~0.028 mB/t: $line"
awk -v heat="$(heat_of "$line")" 'BEGIN { exit !(heat > 415 && heat < 438) }' \
    || fail "basic glass reactor heat is $(heat_of "$line"), not the predicted 426.3: $line"
awk -v heat="$(fuel_heat_of "$line")" 'BEGIN { exit !(heat > 2010 && heat < 2160) }' \
    || fail "basic glass fuel heat is $(fuel_heat_of "$line"), not the predicted 2084.8: $line"
echo "  basic glass steady: $n_rate FE/t, $n_used mB in $n_dt ticks, heat $(heat_of "$line"), capacity $(capacity_of "$line")"

echo "  -- wrong-variant glass in the panel is refused (upstream isPartCompatible)"
place "$((NX0 + 1))" $((Y0 + 1)) "$((NZ0 + 2))" bigreactors:reinforced_reactorglass
ctl wait 8
line=$(status $N_CONTROLLER)
echo "  after the wrong-variant swap: $line"
case "$line" in
    *"not formed (the shell has a hole in it)"*) ;;
    *) fail "wrong-variant glass formed (or refused differently): $line" ;;
esac
place "$((NX0 + 1))" $((Y0 + 1)) "$((NZ0 + 2))" bigreactors:basic_reactorglass
ctl wait 8
line=$(status $N_CONTROLLER)
echo "  after restoring basic glass: $line"
case "$line" in
    *"formed 3x3x3, 1 fuel rods, 1 control rods"*) ;;
    *) fail "the glass panel did not form again after the restore: $line" ;;
esac
[ "$(capacity_of "$line")" = 216000 ] \
    || fail "the restored basic glass capacity is $(capacity_of "$line"), not 216000: $line"

echo "  -- glass in the interior is refused (exterior-only)"
place $N_FUEL bigreactors:basic_reactorglass
ctl wait 8
line=$(status $N_CONTROLLER)
echo "  after interior glass: $line"
case "$line" in
    *"not formed (the inside must be air, fuel rods, control rods or moderator blocks)"*) ;;
    *) fail "interior glass formed (or refused differently): $line" ;;
esac
place $N_FUEL bigreactors:basic_reactorfuelrod
ctl wait 8
line=$(status $N_CONTROLLER)
echo "  after restoring the fuel rod: $line"
case "$line" in
    *"formed 3x3x3, 1 fuel rods, 1 control rods"*) ;;
    *) fail "the reactor did not form again after the fuel rod returned: $line" ;;
esac
[ "$(capacity_of "$line")" = 216000 ] \
    || fail "the restored interior capacity is $(capacity_of "$line"), not 216000: $line"

echo "  -- reinforced glass panel in a reinforced shell (predicted 158.50 FE/t)"
RX0=132
RZ0=20
R_CONTROLLER="$RX0 $((Y0 + 1)) $RZ0"
R_PORT="$((RX0 + 2)) $((Y0 + 1)) $((RZ0 + 1))"
R_TAP="$((RX0 + 1)) $((Y0 + 1)) $RZ0"
R_FUEL="$((RX0 + 1)) $((Y0 + 1)) $((RZ0 + 1))"
for y in "$Y0" $((Y0 + 1)) $((Y0 + 2)); do
    fill_box "$RX0" "$y" "$RZ0" "$((RX0 + 2))" "$y" "$((RZ0 + 2))" bigreactors:reinforced_reactorcasing
done
for x in "$RX0" $((RX0 + 1)) $((RX0 + 2)); do
    place "$x" $((Y0 + 1)) "$((RZ0 + 2))" bigreactors:reinforced_reactorglass
done
place $R_FUEL bigreactors:reinforced_reactorfuelrod
place "$((RX0 + 1))" $((Y0 + 2)) "$((RZ0 + 1))" bigreactors:reinforced_reactorcontrolrod
place $R_CONTROLLER bigreactors:reinforced_reactorcontroller
place $R_PORT bigreactors:reinforced_reactorsolidaccessport
place $R_TAP bigreactors:reinforced_reactorpowertapfe_active
ctl wait 8
line=$(status $R_CONTROLLER)
echo "  controller: $line"
case "$line" in
    *"formed 3x3x3, 1 fuel rods, 1 control rods"*) ;;
    *) fail "the reinforced glass-panelled 3x3x3 did not form: $line" ;;
esac
case "$line" in
    *"variant reinforced"*) ;;
    *) fail "the reinforced glass reactor does not read variant reinforced: $line" ;;
esac
[ "$(capacity_of "$line")" = 810000 ] \
    || fail "the reinforced glass capacity is $(capacity_of "$line"), not 810000 (30000 x 27 x 1.0): $line"
echo "  capacity 810000 FE (30000 x 27 x 1.0), reinforced glass panel"
ctl container $R_PORT bigreactors:yellorium_ingot 4 >/dev/null
ctl wait 8
line=$(status $R_CONTROLLER)
echo "  fuelled: $line"
[ "$(fuel_of "$line")" = 4000 ] || fail "the reinforced glass tank did not take 4,000 mB: $line"
click_from "$((RX0 - 1)).5" 101 "$RZ0.5" $R_CONTROLLER west
line=$(status $R_CONTROLLER)
echo "  switched on: $line"
[ "$(active_of "$line")" = true ] || fail "the reinforced glass reactor did not switch on: $line"
ctl wait 300
line=$(status $R_CONTROLLER)
tap_line=$(status $R_TAP)
g_total0=$(( $(energy_of "$line" || echo 0) + $(energy_of "$tap_line" || echo 0) ))
g_fuel0=$(fuel_of "$line")
g_t0=$(field "$tap_line" "t=")
echo "  t=$g_t0: $g_total0 FE total, fuel $g_fuel0 mB: $line"
echo "  tap: $tap_line"
ctl wait 100
line=$(status $R_CONTROLLER)
tap_line=$(status $R_TAP)
g_total1=$(( $(energy_of "$line" || echo 0) + $(energy_of "$tap_line" || echo 0) ))
g_dt=$(( $(field "$tap_line" "t=") - g_t0 ))
g_rate=$(awk -v a="$g_total0" -v b="$g_total1" -v d="$g_dt" 'BEGIN { printf "%.2f", (d > 0 ? (b - a) / d : 0) }')
g_used=$((g_fuel0 - $(fuel_of "$line")))
echo "  $g_dt ticks: $g_total0 -> $g_total1 FE, $g_rate FE/t reinforced glass (predicted 158.50); fuel $g_fuel0 -> $(fuel_of "$line") mB ($g_used in window)"
echo "  $line"
awk -v rate="$g_rate" 'BEGIN { exit !(rate > 151 && rate < 166) }' \
    || fail "the reinforced glass reactor made $g_rate FE/t, not the predicted ~158.50 FE/t: $line"
awk -v used="$g_used" -v d="$g_dt" 'BEGIN { r = (d > 0 ? used / d : 0); exit !(r >= 0.02 && r <= 0.04) }' \
    || fail "the reinforced glass leg burned $g_used mB in $g_dt ticks, not the predicted ~0.028 mB/t: $line"
awk -v heat="$(heat_of "$line")" 'BEGIN { exit !(heat > 415 && heat < 438) }' \
    || fail "reinforced glass reactor heat is $(heat_of "$line"), not the predicted 426.3: $line"
echo "  reinforced glass steady: $g_rate FE/t, $g_used mB in $g_dt ticks, heat $(heat_of "$line"), capacity $(capacity_of "$line")"
fi

# ---------------------------------------------------------------------------
# O. Charging ports (0.2.12): same-variant shell parts, variant-rate charging
# ---------------------------------------------------------------------------
if want O; then
echo "== O: reactor charging ports (basic 250 FE/t, reinforced 25,000 FE/t) =="
# A chargeable item exists only in the harness game (the harness copy
# registers bigreactors:test_battery; upstream ships no FE item, and the
# shipped package registers none). This phase proves formation, capacity and
# variant refusal on the shipped game either way; the exact increments and
# the full-item eject run when the battery is present.
O_BATTERY=0
ctl command "clear @s" >/dev/null
if ctl give bigreactors:test_battery 1 >/dev/null 2>&1; then
    ctl wait 3
    if [ "$(inventory_count bigreactors:test_battery)" -ge 1 ]; then
        O_BATTERY=1
    fi
fi
echo "  harness battery present: $O_BATTERY"
ctl command "clear @s" >/dev/null

OX0=126
OZ0=-12
O_CONTROLLER="$((OX0 + 2)) $((Y0 + 1)) $OZ0"
O_PORT="$((OX0 + 2)) $((Y0 + 1)) $((OZ0 + 1))"
O_CHARGE="$((OX0 + 1)) $((Y0 + 1)) $OZ0"
O_FUEL="$((OX0 + 1)) $((Y0 + 1)) $((OZ0 + 1))"
for y in "$Y0" $((Y0 + 1)) $((Y0 + 2)); do
    fill_box "$OX0" "$y" "$OZ0" "$((OX0 + 2))" "$y" "$((OZ0 + 2))" bigreactors:basic_reactorcasing
done
place $O_CHARGE bigreactors:basic_reactorchargingportfe
place $O_FUEL bigreactors:basic_reactorfuelrod
place "$((OX0 + 1))" $((Y0 + 2)) "$((OZ0 + 1))" bigreactors:basic_reactorcontrolrod
place $O_CONTROLLER bigreactors:basic_reactorcontroller
place $O_PORT bigreactors:basic_reactorsolidaccessport
ctl wait 8
line=$(status $O_CONTROLLER)
echo "  controller: $line"
case "$line" in
    *"formed 3x3x3, 1 fuel rods, 1 control rods"*) ;;
    *) fail "the basic charging-port 3x3x3 did not form: $line" ;;
esac
case "$line" in
    *"charging ports 1"*) ;;
    *) fail "the basic reactor does not read one charging port: $line" ;;
esac
[ "$(capacity_of "$line")" = 216000 ] \
    || fail "the basic charging-port capacity is $(capacity_of "$line"), not 216000 (10000 x 27 x 0.8, the port counts like casing): $line"
echo "  capacity 216000 FE (10000 x 27 x 0.8), the charging port counts as a part"
cline=$(status $O_CHARGE)
echo "  charging port: $cline"
case "$cline" in
    *"Charging Port at ${O_CHARGE// /,}: empty, out empty, rate 250 FE/t"*) ;;
    *) fail "the basic charging port readout is wrong: $cline" ;;
esac

echo "  -- wrong-variant charging port is refused (upstream isPartCompatible)"
place $O_CHARGE bigreactors:reinforced_reactorchargingportfe
ctl wait 8
line=$(status $O_CONTROLLER)
echo "  after the wrong-variant swap: $line"
case "$line" in
    *"not formed (the shell has a hole in it)"*) ;;
    *) fail "a wrong-variant charging port formed (or refused differently): $line" ;;
esac
place $O_CHARGE bigreactors:basic_reactorchargingportfe
ctl wait 8
line=$(status $O_CONTROLLER)
echo "  after restoring the basic charging port: $line"
case "$line" in
    *"formed 3x3x3, 1 fuel rods, 1 control rods"*) ;;
    *) fail "the basic charging port did not form again after the restore: $line" ;;
esac
[ "$(capacity_of "$line")" = 216000 ] \
    || fail "the restored basic charging-port capacity is $(capacity_of "$line"), not 216000: $line"

echo "  -- reinforced charging port in a reinforced shell"
OX2=134
OZ2=-12
O2_CONTROLLER="$((OX2 + 2)) $((Y0 + 1)) $OZ2"
O2_PORT="$((OX2 + 2)) $((Y0 + 1)) $((OZ2 + 1))"
O2_CHARGE="$((OX2 + 1)) $((Y0 + 1)) $OZ2"
O2_FUEL="$((OX2 + 1)) $((Y0 + 1)) $((OZ2 + 1))"
for y in "$Y0" $((Y0 + 1)) $((Y0 + 2)); do
    fill_box "$OX2" "$y" "$OZ2" "$((OX2 + 2))" "$y" "$((OZ2 + 2))" bigreactors:reinforced_reactorcasing
done
place $O2_CHARGE bigreactors:reinforced_reactorchargingportfe
place $O2_FUEL bigreactors:reinforced_reactorfuelrod
place "$((OX2 + 1))" $((Y0 + 2)) "$((OZ2 + 1))" bigreactors:reinforced_reactorcontrolrod
place $O2_CONTROLLER bigreactors:reinforced_reactorcontroller
place $O2_PORT bigreactors:reinforced_reactorsolidaccessport
ctl wait 8
line=$(status $O2_CONTROLLER)
echo "  controller: $line"
case "$line" in
    *"formed 3x3x3, 1 fuel rods, 1 control rods"*) ;;
    *) fail "the reinforced charging-port 3x3x3 did not form: $line" ;;
esac
case "$line" in
    *"variant reinforced, charging ports 1"*) ;;
    *) fail "the reinforced reactor does not read variant reinforced with one charging port: $line" ;;
esac
[ "$(capacity_of "$line")" = 810000 ] \
    || fail "the reinforced charging-port capacity is $(capacity_of "$line"), not 810000 (30000 x 27 x 1.0): $line"
echo "  capacity 810000 FE (30000 x 27 x 1.0), reinforced charging port"
cline=$(status $O2_CHARGE)
echo "  charging port: $cline"
case "$cline" in
    *"Charging Port at ${O2_CHARGE// /,}: empty, out empty, rate 25000 FE/t"*) ;;
    *) fail "the reinforced charging port readout is wrong: $cline" ;;
esac
place $O2_CHARGE bigreactors:basic_reactorchargingportfe
ctl wait 8
line=$(status $O2_CONTROLLER)
echo "  after the wrong-variant swap: $line"
case "$line" in
    *"not formed (the shell has a hole in it)"*) ;;
    *) fail "a wrong-variant charging port formed the reinforced shell (or refused differently): $line" ;;
esac
place $O2_CHARGE bigreactors:reinforced_reactorchargingportfe
ctl wait 8
line=$(status $O2_CONTROLLER)
echo "  after restoring the reinforced charging port: $line"
case "$line" in
    *"formed 3x3x3, 1 fuel rods, 1 control rods"*) ;;
    *) fail "the reinforced charging port did not form again after the restore: $line" ;;
esac
[ "$(capacity_of "$line")" = 810000 ] \
    || fail "the restored reinforced charging-port capacity is $(capacity_of "$line"), not 810000: $line"

# Fuel and switch on the basic reactor; with no tap its buffer only grows.
ctl container $O_PORT bigreactors:yellorium_ingot 4 >/dev/null
ctl wait 8
line=$(status $O_CONTROLLER)
echo "  fuelled: $line"
[ "$(fuel_of "$line")" = 4000 ] || fail "the charging-port reactor tank did not take 4,000 mB: $line"
click_from "$((OX0 + 3)).5" 101 "$OZ0.5" $O_CONTROLLER east
line=$(status $O_CONTROLLER)
echo "  switched on: $line"
[ "$(active_of "$line")" = true ] || fail "the charging-port reactor did not switch on: $line"
ctl wait 600
line=$(status $O_CONTROLLER)
echo "  warmed: $line"

if [ "$O_BATTERY" = 1 ]; then
    echo "  -- harness battery: exact basic increments at 250 FE/t"
    ctl container $O_CHARGE bigreactors:test_battery 1 >/dev/null
    ctl wait 4
    cline=$(status $O_CHARGE)
    echo "  charging port: $cline"
    o_amt0=$(charge_of "$cline")
    o_t0=$(field "$cline" "t=")
    [ -n "$o_amt0" ] || fail "the battery shows no charge before the basic window: $cline"
    ctl wait 100
    cline=$(status $O_CHARGE)
    echo "  charging port: $cline"
    o_amt1=$(charge_of "$cline")
    o_t1=$(field "$cline" "t=")
    [ -n "$o_amt1" ] || fail "the battery shows no charge after the basic window: $cline"
    o_dt=$((o_t1 - o_t0))
    o_delta=$((o_amt1 - o_amt0))
    o_rate=250
    if [ "${SELFTEST:-}" = "chargingports" ]; then
        echo "  SELFTEST=chargingports: expecting the reinforced rate (selftest: must fail)"
        o_rate=25000
    fi
    echo "  $o_dt ticks: battery $o_amt0 -> $o_amt1 FE (+$o_delta; expected $((o_rate * o_dt)) at $o_rate FE/t)"
    [ "$o_delta" -eq $((o_rate * o_dt)) ] \
        || fail "the basic charging port moved $o_delta FE in $o_dt ticks, not exactly $o_rate FE/t: $cline"

    echo "  -- harness battery: exact reinforced increments at 25,000 FE/t, then full -> output"
    ctl container $O2_PORT bigreactors:yellorium_ingot 4 >/dev/null
    ctl wait 8
    line=$(status $O2_CONTROLLER)
    echo "  fuelled: $line"
    [ "$(fuel_of "$line")" = 4000 ] || fail "the reinforced charging-port tank did not take 4,000 mB: $line"
    click_from "$((OX2 + 3)).5" 101 "$OZ2.5" $O2_CONTROLLER east
    line=$(status $O2_CONTROLLER)
    echo "  switched on: $line"
    [ "$(active_of "$line")" = true ] || fail "the reinforced charging-port reactor did not switch on: $line"
    ctl wait 5000
    line=$(status $O2_CONTROLLER)
    echo "  warmed: $line"
    ctl container $O2_CHARGE bigreactors:test_battery 1 >/dev/null
    ctl wait 4
    cline=$(status $O2_CHARGE)
    echo "  charging port: $cline"
    o_amt0=$(charge_of "$cline")
    o_t0=$(field "$cline" "t=")
    [ -n "$o_amt0" ] || fail "the battery shows no charge before the reinforced window: $cline"
    ctl wait 4
    cline=$(status $O2_CHARGE)
    echo "  charging port: $cline"
    o_amt1=$(charge_of "$cline")
    o_t1=$(field "$cline" "t=")
    [ -n "$o_amt1" ] || fail "the battery shows no charge after the reinforced window: $cline"
    o_dt=$((o_t1 - o_t0))
    o_delta=$((o_amt1 - o_amt0))
    echo "  $o_dt ticks: battery $o_amt0 -> $o_amt1 FE (+$o_delta; expected $((25000 * o_dt)) at 25000 FE/t)"
    [ "$o_delta" -eq $((25000 * o_dt)) ] \
        || fail "the reinforced charging port moved $o_delta FE in $o_dt ticks, not exactly 25000 FE/t: $cline"

    echo "  -- a full battery ejects to the output slot at exactly its capacity"
    o_ejected=0
    for _ in $(seq 1 20); do
        ctl wait 4
        cline=$(status $O2_CHARGE)
        case "$cline" in
            *"out bigreactors:test_battery x1, 600000/600000 FE"*)
                o_ejected=1
                break
                ;;
        esac
    done
    echo "  charging port: $cline"
    [ "$o_ejected" = 1 ] \
        || fail "the full battery never ejected to the output slot at 600000 FE: $cline"
    case "$cline" in
        *"Charging Port at ${O2_CHARGE// /,}: empty, out bigreactors:test_battery"*) ;;
        *) fail "the input slot was not empty after the eject: $cline" ;;
    esac
    echo "  full battery ejected to the output slot at exactly 600000 FE"

    echo "  -- stone control on the reinforced port: left uncharged beside the full battery"
    ctl container $O2_CHARGE minecraft:stone 1 >/dev/null
    ctl wait 20
    cline=$(status $O2_CHARGE)
    echo "  charging port: $cline"
    case "$cline" in
        *"minecraft:stone x1, no energy buffer, out bigreactors:test_battery x1, 600000/600000 FE"*) ;;
        *) fail "the stone was not left uncharged in the reinforced input slot (or the full battery moved): $cline" ;;
    esac
else
    echo "  -- stone control: no energy buffer, no FE taken, right-click ejects"
    ctl container $O_CHARGE minecraft:stone 1 >/dev/null
    ctl wait 20
    cline=$(status $O_CHARGE)
    echo "  charging port: $cline"
    case "$cline" in
        *"minecraft:stone x1, no energy buffer, out empty"*) ;;
        *) fail "the stone was not left uncharged in the input slot: $cline" ;;
    esac
    click_from "$((OX0 + 1)).5" 101 "$((OZ0 - 1)).5" $O_CHARGE north
    cline=$(status $O_CHARGE)
    echo "  after the eject click: $cline"
    case "$cline" in
        *"empty, out minecraft:stone x1, no energy buffer"*) ;;
        *) fail "the eject click did not move the stone to the output slot: $cline" ;;
    esac
    echo "  stone ejected to the output slot, buffer untouched by the stone"
fi
fi

# ---------------------------------------------------------------------------
# P. Energizer charging port (0.2.13): shell part, uncapped gate rate
# ---------------------------------------------------------------------------
if want P; then
echo "== P: energizer charging port (gate rate WideAmount.MAX_VALUE, no finite cap) =="
# A chargeable item exists only in the harness game (the harness copy
# registers bigreactors:test_battery; the shipped package registers none).
# This phase proves formation, capacity and refusals on the shipped game
# either way; the exact fill runs only with the battery present.
P_BATTERY=0
ctl command "clear @s" >/dev/null
if ctl give bigreactors:test_battery 1 >/dev/null 2>&1; then
    ctl wait 3
    if [ "$(inventory_count bigreactors:test_battery)" -ge 1 ]; then
        P_BATTERY=1
    fi
fi
echo "  harness battery present: $P_BATTERY"
ctl command "clear @s" >/dev/null

PX0=141
PZ0=-12
P_CONTROLLER="$((PX0 + 2)) $((Y0 + 1)) $((PZ0 + 1))"
P_CHARGE="$((PX0 + 1)) $((Y0 + 1)) $PZ0"
P_CELL="$((PX0 + 1)) $((Y0 + 1)) $((PZ0 + 1))"
P_INPORT="$PX0 $((Y0 + 1)) $((PZ0 + 1))"
build_energizer3 "$PX0" "$Y0" "$PZ0"
place $P_CONTROLLER bigreactors:energizercontroller
place $P_INPORT bigreactors:energizerpowerportfe
place $P_CHARGE bigreactors:energizerchargingportfe
ctl wait 8
line=$(status $P_CONTROLLER)
echo "  energizer: $line"
case "$line" in
    *"formed 3x3x3, 1 cells"*) ;;
    *) fail "the energizer with a charging port did not form: $line" ;;
esac
case "$line" in
    *"charging ports 1"*) ;;
    *) fail "the energizer does not read one charging port: $line" ;;
esac
[ "$(capacity_of "$line")" = 683212743470724 ] \
    || fail "the energizer charging-port capacity is $(capacity_of "$line"), not 683212743470724 (one cell, the port counts as a shell part): $line"
echo "  capacity 683212743470724 FE (one cell), the charging port counts as a part"
cline=$(status $P_CHARGE)
echo "  energizer charging port: $cline"
case "$cline" in
    *"Energizer Charging Port at ${P_CHARGE// /,}: empty, out empty, rate unlimited FE/t"*) ;;
    *) fail "the energizer charging port readout is wrong: $cline" ;;
esac

echo "  -- a reactor charging port in the energizer shell is refused (wrong machine)"
place $P_CHARGE bigreactors:basic_reactorchargingportfe
ctl wait 8
line=$(status $P_CONTROLLER)
echo "  after the wrong-machine swap: $line"
case "$line" in
    *"not formed (the shell has a hole in it)"*) ;;
    *) fail "a reactor charging port formed the energizer shell (or refused differently): $line" ;;
esac
place $P_CHARGE bigreactors:energizerchargingportfe
ctl wait 8
line=$(status $P_CONTROLLER)
echo "  after restoring the energizer charging port: $line"
case "$line" in
    *"formed 3x3x3, 1 cells"*) ;;
    *) fail "the energizer charging port did not form again after the restore: $line" ;;
esac
[ "$(capacity_of "$line")" = 683212743470724 ] \
    || fail "the restored energizer capacity is $(capacity_of "$line"), not 683212743470724: $line"

echo "  -- a charging port in the interior is refused (cells only inside)"
place $P_CELL bigreactors:energizerchargingportfe
ctl wait 8
line=$(status $P_CONTROLLER)
echo "  after the interior swap: $line"
case "$line" in
    *"not formed (the interior must be filled with energy cells)"*) ;;
    *) fail "an interior charging port formed (or refused differently): $line" ;;
esac
place $P_CELL bigreactors:energizercell
ctl wait 8
line=$(status $P_CONTROLLER)
echo "  after restoring the cell: $line"
case "$line" in
    *"formed 3x3x3, 1 cells"*) ;;
    *) fail "the energizer did not form again after the cell restore: $line" ;;
esac

if [ "$P_BATTERY" = 1 ]; then
    echo "  -- harness battery: charge the energizer past the battery capacity, cut the tap, exact fill"
    # A basic reactor west of the energizer; its tap stands against the
    # energizer's input power port and charges the buffer while both are on.
    RX0=138
    RZ0=-12
    # The controller is the box's west-middle cell so its west face is free
    # for the click (the energizer stands against the reactor's east face).
    R_CONTROLLER="$RX0 $((Y0 + 1)) $((RZ0 + 1))"
    R_TAP="$((RX0 + 2)) $((Y0 + 1)) $((RZ0 + 1))"
    R_PORT="$((RX0 + 1)) $((Y0 + 1)) $((RZ0 + 2))"
    R_FUEL="$((RX0 + 1)) $((Y0 + 1)) $((RZ0 + 1))"
    for y in "$Y0" $((Y0 + 1)) $((Y0 + 2)); do
        fill_box "$RX0" "$y" "$RZ0" "$((RX0 + 2))" "$y" "$((RZ0 + 2))" bigreactors:basic_reactorcasing
    done
    place $R_TAP bigreactors:basic_reactorpowertapfe_active
    place $R_FUEL bigreactors:basic_reactorfuelrod
    place "$((RX0 + 1))" $((Y0 + 2)) "$((RZ0 + 1))" bigreactors:basic_reactorcontrolrod
    place $R_CONTROLLER bigreactors:basic_reactorcontroller
    place $R_PORT bigreactors:basic_reactorsolidaccessport
    ctl container $R_PORT bigreactors:yellorium_ingot 4 >/dev/null
    ctl wait 8
    line=$(status $R_CONTROLLER)
    echo "  charger reactor fuelled: $line"
    [ "$(fuel_of "$line")" = 4000 ] || fail "the charger reactor tank did not take 4,000 mB: $line"
    click_from "$((RX0 - 2)).5" 101 "$((RZ0 + 1)).5" $R_CONTROLLER west
    line=$(status $R_CONTROLLER)
    echo "  charger reactor switched on: $line"
    [ "$(active_of "$line")" = true ] || fail "the charger reactor did not switch on: $line"
    click_from "$((PX0 + 3)).5" 101 "$((PZ0 + 1)).5" $P_CONTROLLER east
    line=$(status $P_CONTROLLER)
    echo "  energizer switched on: $line"
    [ "$(active_of "$line")" = true ] || fail "the phase-P energizer did not switch on: $line"
    p_e=0
    for _ in $(seq 1 16); do
        ctl wait 500
        line=$(status $P_CONTROLLER)
        p_e=$(energy_of "$line")
        echo "  charging up: energizer holds $p_e FE"
        [ -n "$p_e" ] && [ "$p_e" -ge 700000 ] && break
    done
    [ -n "$p_e" ] && [ "$p_e" -ge 700000 ] \
        || fail "the energizer never charged past the battery capacity (holds $p_e FE): $line"
    # Cut the tap: from here the energizer buffer can only fall, by exactly
    # what the battery takes.
    echo "  cutting the tap at $R_TAP"
    place $R_TAP minecraft:stone
    echo "  tap cut; switching the energizer off"
    click_from "$((PX0 + 3)).5" 101 "$((PZ0 + 1)).5" $P_CONTROLLER east
    echo "  energizer off-click done"
    line=$(status $P_CONTROLLER)
    echo "  energizer switched off, tap cut: $line"
    [ "$(active_of "$line")" = false ] || fail "the phase-P energizer did not switch off: $line"

    echo "  -- off gate: a battery in an off energizer reads exactly 0 FE"
    ctl container $P_CHARGE bigreactors:test_battery 1 >/dev/null
    ctl wait 20
    cline=$(status $P_CHARGE)
    echo "  energizer charging port: $cline"
    p_amt0=$(charge_of "$cline")
    p_t0=$(field "$cline" "t=")
    [ "$p_amt0" = 0 ] || fail "the battery shows $p_amt0 FE in an off energizer, not exactly 0: $cline"
    line=$(status $P_CONTROLLER)
    p_e0=$(energy_of "$line")
    echo "  energizer buffer before the fill: $p_e0 FE"

    echo "  -- on: one tick at the uncapped gate rate fills and ejects it at exactly 600000 FE"
    click_from "$((PX0 + 3)).5" 101 "$((PZ0 + 1)).5" $P_CONTROLLER east
    ctl wait 3
    cline=$(status $P_CHARGE)
    echo "  energizer charging port: $cline"
    case "$cline" in
        *"Energizer Charging Port at ${P_CHARGE// /,}: empty, out bigreactors:test_battery x1, 600000/600000 FE"*) ;;
        *) fail "the full battery was not ejected at exactly 600000 FE: $cline" ;;
    esac
    p_t1=$(field "$cline" "t=")
    p_dt=$((p_t1 - p_t0))
    p_rate=4294967295
    if [ "${SELFTEST:-}" = "energizerport" ]; then
        echo "  SELFTEST=energizerport: expecting a finite 250 FE/t rate (selftest: must fail)"
        p_rate=250
    fi
    p_expected=$((p_rate * p_dt))
    [ "$p_expected" -gt 600000 ] && p_expected=600000
    echo "  $p_dt ticks: battery 0 -> 600000 FE (+600000; expected $p_expected at $p_rate FE/t, capped at the 600000 FE room)"
    [ "$p_dt" -ge 1 ] || fail "the fill window has no tick in it (t $p_t0 -> $p_t1): $cline"
    [ "$p_expected" -eq 600000 ] \
        || fail "the energizer moved 600000 FE in $p_dt ticks, not exactly $p_rate FE/t (expected $p_expected): $cline"
    line=$(status $P_CONTROLLER)
    p_e1=$(energy_of "$line")
    echo "  energizer buffer after the fill: $p_e1 FE"
    [ "$p_e1" -eq $((p_e0 - 600000 )) ] \
        || fail "the energizer buffer fell to $p_e1 FE, not exactly 600000 below $p_e0: $line"
    echo "  full battery ejected at exactly 600000 FE; energizer buffer $p_e0 -> $p_e1 FE (-600000)"

    echo "  -- stone control beside the full battery: left uncharged, nothing moves"
    ctl container $P_CHARGE minecraft:stone 1 >/dev/null
    ctl wait 20
    cline=$(status $P_CHARGE)
    echo "  energizer charging port: $cline"
    case "$cline" in
        *"minecraft:stone x1, no energy buffer, out bigreactors:test_battery x1, 600000/600000 FE"*) ;;
        *) fail "the stone was not left uncharged in the energizer input slot (or the full battery moved): $cline" ;;
    esac
else
    echo "  -- stone control: no energy buffer, no FE taken, right-click ejects"
    ctl container $P_CHARGE minecraft:stone 1 >/dev/null
    ctl wait 20
    cline=$(status $P_CHARGE)
    echo "  energizer charging port: $cline"
    case "$cline" in
        *"minecraft:stone x1, no energy buffer, out empty, rate unlimited FE/t"*) ;;
        *) fail "the stone was not left uncharged in the energizer input slot: $cline" ;;
    esac
    click_from "$((PX0 + 1)).5" 101 "$((PZ0 - 1)).5" $P_CHARGE north
    cline=$(status $P_CHARGE)
    echo "  after the eject click: $cline"
    case "$cline" in
        *"empty, out minecraft:stone x1, no energy buffer"*) ;;
        *) fail "the eject click did not move the stone to the output slot: $cline" ;;
    esac
    echo "  stone ejected to the output slot, energizer buffer untouched by the stone"
fi
fi

# ---------------------------------------------------------------------------
# Q. Energizer status display (0.2.14): shell part, exact status readout
# ---------------------------------------------------------------------------
if want Q; then
echo "== Q: energizer status display (EnergizerPartType.StatusDisplay) =="
QX0=141
QZ0=-6
Q_CONTROLLER="$((QX0 + 2)) $((Y0 + 1)) $((QZ0 + 1))"
Q_STATUS="$((QX0 + 1)) $((Y0 + 1)) $QZ0"
Q_CELL="$((QX0 + 1)) $((Y0 + 1)) $((QZ0 + 1))"
Q_INPORT="$QX0 $((Y0 + 1)) $((QZ0 + 1))"
build_energizer3 "$QX0" "$Y0" "$QZ0"
place $Q_CONTROLLER bigreactors:energizercontroller
place $Q_INPORT bigreactors:energizerpowerportfe
place $Q_STATUS bigreactors:energizerstatus
ctl wait 8
line=$(status $Q_CONTROLLER)
echo "  energizer: $line"
case "$line" in
    *"formed 3x3x3, 1 cells"*) ;;
    *) fail "the energizer with a status display did not form: $line" ;;
esac
case "$line" in
    *"status displays 1"*) ;;
    *) fail "the energizer does not read one status display: $line" ;;
esac
[ "$(capacity_of "$line")" = 683212743470724 ] \
    || fail "the energizer status-display capacity is $(capacity_of "$line"), not 683212743470724 (one cell, the display counts as a part): $line"
echo "  capacity 683212743470724 FE (one cell), the status display counts as a part"
dline=$(status $Q_STATUS)
echo "  energizer status display: $dline"
case "$dline" in
    *"Energizer Status Display at ${Q_STATUS// /,}: 0/683212743470724 FE, active false"*) ;;
    *) fail "the status display readout before the charge is wrong: $dline" ;;
esac
[ "$(energy_of "$dline")" = 0 ] \
    || fail "the status display does not read 0 FE before the charge: $dline"
[ "$(capacity_of "$dline")" = 683212743470724 ] \
    || fail "the status display capacity is $(capacity_of "$dline"), not 683212743470724: $dline"
[ "$(active_of "$dline")" = false ] \
    || fail "the status display does not read active false before the charge: $dline"
[ "$(energy_of "$line")" = 0 ] \
    || fail "the controller does not agree on 0 FE before the charge: $line"
echo "  before the charge: display and controller both read 0/683212743470724 FE, active false"

echo "  -- a reactor charging port in the energizer shell is refused (wrong machine)"
place $Q_STATUS bigreactors:basic_reactorchargingportfe
ctl wait 8
line=$(status $Q_CONTROLLER)
echo "  after the wrong-machine swap: $line"
case "$line" in
    *"not formed (the shell has a hole in it)"*) ;;
    *) fail "a reactor charging port formed the energizer shell (or refused differently): $line" ;;
esac
place $Q_STATUS bigreactors:energizerstatus
ctl wait 8
line=$(status $Q_CONTROLLER)
echo "  after restoring the status display: $line"
case "$line" in
    *"formed 3x3x3, 1 cells"*) ;;
    *) fail "the energizer with the status display did not form again after the restore: $line" ;;
esac
[ "$(capacity_of "$line")" = 683212743470724 ] \
    || fail "the restored energizer capacity is $(capacity_of "$line"), not 683212743470724: $line"

echo "  -- a status display in the interior is refused (cells only inside)"
place $Q_CELL bigreactors:energizerstatus
ctl wait 8
line=$(status $Q_CONTROLLER)
echo "  after the interior swap: $line"
case "$line" in
    *"not formed (the interior must be filled with energy cells)"*) ;;
    *) fail "an interior status display formed (or refused differently): $line" ;;
esac
dline=$(status $Q_CELL)
echo "  interior status display: $dline"
case "$dline" in
    *"Energizer Status Display at ${Q_CELL// /,}: not formed (the interior must be filled with energy cells)"*) ;;
    *) fail "the interior display readout refused differently: $dline" ;;
esac
place $Q_CELL bigreactors:energizercell
ctl wait 8
line=$(status $Q_CONTROLLER)
echo "  after restoring the cell: $line"
case "$line" in
    *"formed 3x3x3, 1 cells"*) ;;
    *) fail "the energizer did not form again after the cell restore: $line" ;;
esac

echo "  -- charge it from a reactor tap, then freeze it and read both lines exactly"
QRX0=138
QR_CTRL="$QRX0 $((Y0 + 1)) $((QZ0 + 1))"
QR_TAP="$((QRX0 + 2)) $((Y0 + 1)) $((QZ0 + 1))"
QR_PORT="$((QRX0 + 1)) $((Y0 + 1)) $((QZ0 + 2))"
QR_FUEL="$((QRX0 + 1)) $((Y0 + 1)) $((QZ0 + 1))"
for y in "$Y0" $((Y0 + 1)) $((Y0 + 2)); do
    fill_box "$QRX0" "$y" "$QZ0" "$((QRX0 + 2))" "$y" "$((QZ0 + 2))" bigreactors:basic_reactorcasing
done
place $QR_TAP bigreactors:basic_reactorpowertapfe_active
place $QR_FUEL bigreactors:basic_reactorfuelrod
place "$((QRX0 + 1))" $((Y0 + 2)) "$((QZ0 + 1))" bigreactors:basic_reactorcontrolrod
place $QR_CTRL bigreactors:basic_reactorcontroller
place $QR_PORT bigreactors:basic_reactorsolidaccessport
ctl container $QR_PORT bigreactors:yellorium_ingot 4 >/dev/null
ctl wait 8
line=$(status $QR_CTRL)
echo "  charger reactor fuelled: $line"
[ "$(fuel_of "$line")" = 4000 ] || fail "the charger reactor tank did not take 4,000 mB: $line"
click_from "$((QRX0 - 2)).5" 101 "$((QZ0 + 1)).5" $QR_CTRL west
line=$(status $QR_CTRL)
echo "  charger reactor switched on: $line"
[ "$(active_of "$line")" = true ] || fail "the charger reactor did not switch on: $line"
click_from "$((QX0 + 3)).5" 101 "$((QZ0 + 1)).5" $Q_CONTROLLER east
line=$(status $Q_CONTROLLER)
echo "  energizer switched on: $line"
[ "$(active_of "$line")" = true ] || fail "the phase-Q energizer did not switch on: $line"
q_e=0
for _ in $(seq 1 16); do
    ctl wait 100
    dline=$(status $Q_STATUS)
    q_e=$(energy_of "$dline" || echo 0)
    echo "  charging up: status display reads $q_e FE"
    [ -n "$q_e" ] && [ "$q_e" -ge 1000 ] && break
done
[ -n "$q_e" ] && [ "$q_e" -ge 1000 ] \
    || fail "the status display never read a charge past 1000 FE (reads $q_e FE): $dline"
echo "  cutting the tap at $QR_TAP; switching the energizer off"
place $QR_TAP minecraft:stone
click_from "$((QX0 + 3)).5" 101 "$((QZ0 + 1)).5" $Q_CONTROLLER east
ctl wait 20
dline=$(status $Q_STATUS)
echo "  energizer status display (frozen): $dline"
line=$(status $Q_CONTROLLER)
echo "  energizer (frozen): $line"
q_de=$(energy_of "$dline" || echo -1)
q_dc=$(energy_of "$line" || echo -1)
[ "$(capacity_of "$dline")" = 683212743470724 ] \
    || fail "the frozen display capacity is $(capacity_of "$dline"), not 683212743470724: $dline"
[ "$(capacity_of "$line")" = 683212743470724 ] \
    || fail "the frozen controller capacity is $(capacity_of "$line"), not 683212743470724: $line"
[ "$(active_of "$dline")" = false ] \
    || fail "the frozen display does not read active false: $dline"
[ "$q_dc" -gt 0 ] || fail "the energizer never charged (controller reads $q_dc FE): $line"
q_expected=$q_dc
if [ "${SELFTEST:-}" = "energizerstatus" ]; then
    echo "  SELFTEST=energizerstatus: expecting the charged display to read 0 FE (selftest: must fail)"
    q_expected=0
fi
[ "$q_de" -eq "$q_expected" ] \
    || fail "the status display reads $q_de FE, not the controller's frozen $q_dc FE: $dline / $line"
echo "  after the charge, frozen: display $q_de/683212743470724 FE, active false - exactly the controller's $q_dc FE"
fi

# ---------------------------------------------------------------------------
# T. The reprocessor (0.2.24): the jar's fixed 3x7x3 machine, one operation
# ---------------------------------------------------------------------------
echo "== T1: the 3x7x3 reprocessor forms with one of each part =="
TX0=140; TY0=101; TZ0=-24
T_CTRL="$((TX0 + 1)) $((TY0 + 3)) $((TZ0 + 2))"
T_WASTE="$TX0 $((TY0 + 3)) $((TZ0 + 1))"
T_FLUID="$((TX0 + 2)) $((TY0 + 3)) $((TZ0 + 1))"
T_OUT="$((TX0 + 1)) $((TY0 + 3)) $TZ0"
T_POWER="$TX0 $((TY0 + 2)) $((TZ0 + 1))"
T_COLL="$((TX0 + 1)) $TY0 $((TZ0 + 1))"
for y in $(seq "$TY0" $((TY0 + 6))); do
    fill_box "$TX0" "$y" "$TZ0" "$((TX0 + 2))" "$y" "$((TZ0 + 2))" bigreactors:reprocessorcasing
done
fill_box "$((TX0 + 1))" $((TY0 + 1)) "$((TZ0 + 1))" "$((TX0 + 1))" $((TY0 + 5)) "$((TZ0 + 1))" minecraft:air
place $T_CTRL bigreactors:reprocessorcontroller
place $T_WASTE bigreactors:reprocessorwasteinjector
place $T_FLUID bigreactors:reprocessorfluidinjector
place $T_OUT bigreactors:reprocessoroutputport
place $T_POWER bigreactors:reprocessorpowerport
place $T_COLL bigreactors:reprocessorcollector
ctl wait 6
rp_active() { sed -nE 's/.* active (true|false), [0-9]+\/[0-9]+ FE.*/\1/p' <<<"$1"; }
rp_progress() { sed -nE 's/.* progress ([0-9]+)\/40,.*/\1/p' <<<"$1"; }
rp_fluid() { sed -nE 's/.* fluid ([^,]+), progress.*/\1/p' <<<"$1"; }
line=$(status $T_CTRL)
echo "  status: $line"
case "$line" in
    *"formed 3x7x3"*) ;;
    *) fail "the 3x7x3 reprocessor did not form: $line" ;;
esac
[ "$(rp_active "$line")" = false ] || fail "a fresh reprocessor is on: $line"
[ "$(energy_of "$line" || true)" = 0 ] || fail "a fresh reprocessor holds FE: $line"
[ "$(rp_progress "$line")" = 0 ] || fail "a fresh reprocessor has progress: $line"

echo "== T2: the controller switches the machine on =="
# Stand two blocks south of the shell's south wall (z=TZ0+4.5, cell TZ0+4): the
# 3x7x3 shell is three deep, so the old spot one block off the wall (TZ0+3.5) sat
# inside the wall's casing cell and the aim ray started in the casing.
click_from "$((TX0 + 1)).5" 101 "$((TZ0 + 4)).5" $T_CTRL south
line=$(status $T_CTRL)
echo "  $line"
[ "$(rp_active "$line")" = true ] || fail "the controller did not switch the reprocessor on: $line"

echo "== T3: a water bucket fills the machine's 5000 mB tank =="
ctl command "clear @s" >/dev/null
ctl give minecraft:water_bucket 1 >/dev/null
ctl wait 3
click_from "$((TX0 + 3)).5" 101 "$((TZ0 + 1)).5" $T_FLUID east
line=$(status $T_CTRL)
echo "  after the bucket: $line"
[ "$(rp_fluid "$line")" = "minecraft:water 1000 mB" ] \
    || fail "the fluid injector did not take the bucket: $line"

echo "== T4: a reactor beside the power port charges the buffer =="
RX0=137
fill_box "$RX0" "$TY0" "$TZ0" "$((RX0 + 2))" $((TY0 + 2)) "$((TZ0 + 2))" bigreactors:basic_reactorcasing
place "$RX0" "$TY0" "$TZ0" bigreactors:basic_reactorcontroller
place "$RX0" "$TY0" "$((TZ0 + 2))" bigreactors:basic_reactorsolidaccessport
place "$((RX0 + 1))" $((TY0 + 1)) "$((TZ0 + 1))" bigreactors:basic_reactorfuelrod
place "$((RX0 + 1))" $((TY0 + 2)) "$((TZ0 + 1))" bigreactors:basic_reactorcontrolrod
place "$((RX0 + 2))" $((TY0 + 2)) "$((TZ0 + 1))" bigreactors:basic_reactorpowertapfe_active
ctl wait 6
ctl container "$RX0" "$TY0" "$((TZ0 + 2))" bigreactors:yellorium_ingot 4 >/dev/null
ctl wait 6
click_from "$((RX0 - 2)).5" 101 "$((TZ0 + 1)).5" "$RX0" "$TY0" "$TZ0" west
t_e=0
for _ in $(seq 1 20); do
    ctl wait 20 >/dev/null
    pline=$(status $T_POWER)
    t_e=$(energy_of "$pline" || echo 0)
    [ -n "$t_e" ] && [ "$t_e" -ge 2000 ] && break
done
[ -n "$t_e" ] && [ "$t_e" -ge 2000 ] \
    || fail "the power port never charged past 2000 FE (reads $t_e): $pline"
echo "  power port: $pline"
# Disconnect the source so the buffer only falls by what the machine spends.
place "$((RX0 + 2))" $((TY0 + 2)) "$((TZ0 + 1))" minecraft:air
ctl wait 6
line=$(status $T_POWER)
e0=$(energy_of "$line")
echo "  buffer after disconnecting the tap: $e0 FE"

echo "== T5: one waste ingot is not a recipe - no progress, no FE spent =="
# /item replace goes through the block's container view (a mod block entity's
# slots grow to its container's count when first used); the ctl container
# shortcut indexes the entity's slots directly, which is empty until then.
ctl command "item replace block $T_WASTE container.0 with bigreactors:cyanite_ingot 1" >/dev/null \
    || fail "the waste injector refused the cyanite"
ctl wait 50
line=$(status $T_CTRL)
echo "  $line"
[ "$(rp_progress "$line")" = 0 ] || fail "a single cyanite ingot made progress: $line"
[ "$(energy_of "$line")" = "$e0" ] || fail "the machine spent FE with no matching recipe: $line"
case "$line" in
    *"waste bigreactors:cyanite_ingot x1, output empty"*) ;;
    *) fail "the waste injector did not hold one ingot with an empty output: $line" ;;
esac

echo "== T6: 2 cyanite + 1000 mB water -> 1 blutonium for exactly 1000 FE =="
ctl command "item replace block $T_WASTE container.0 with bigreactors:cyanite_ingot 2" >/dev/null \
    || fail "the waste injector refused the second cyanite"
line=$(status $T_CTRL)
out=""
for _ in $(seq 1 30); do
    ctl wait 10 >/dev/null
    line=$(status $T_CTRL)
    case "$line" in
        *"output bigreactors:blutonium_ingot x1"*) out=bigreactors:blutonium_ingot; break ;;
    esac
done
echo "  $line"
want_out=bigreactors:blutonium_ingot
if [ "${SELFTEST:-}" = reprocessor ]; then
    echo "  SELFTEST=reprocessor: expecting a diamond in the output port (selftest: must fail)"
    want_out=minecraft:diamond
fi
[ "$out" = "$want_out" ] || fail "the output port does not hold one $want_out: $line"
[ "$(rp_fluid "$line")" = "empty" ] || fail "the tank is not empty after the operation: $line"
e1=$(energy_of "$line")
echo "  buffer $e0 -> $e1 FE: the operation spent $((e0 - e1)) (40 ticks x 25)"
[ $((e0 - e1)) -eq 1000 ] || fail "the operation spent $((e0 - e1)) FE, not 1000: $line"
[ "$(rp_progress "$line")" = 0 ] || fail "the operation did not reset its progress: $line"
case "$line" in
    *"waste empty, output bigreactors:blutonium_ingot x1"*) ;;
    *) fail "the operation did not consume the waste" ;;
esac

echo "== T7-T10: the reprocessor's other four jar rows (fluids from the mod's own buckets) =="
# Reconnect the reactor's tap to top the buffer up for the four remaining rows,
# then disconnect it again so every row's 1,000 FE spend is measured exactly.
place "$((RX0 + 2))" $((TY0 + 2)) "$((TZ0 + 1))" bigreactors:basic_reactorpowertapfe_active
for _ in $(seq 1 30); do
    ctl wait 20 >/dev/null
    line=$(status $T_CTRL)
    [ "$(energy_of "$line" || echo 0)" -ge 5000 ] && break
done
place "$((RX0 + 2))" $((TY0 + 2)) "$((TZ0 + 1))" minecraft:air
ctl wait 4
line=$(status $T_CTRL)
e_row0=$(energy_of "$line" || echo 0)
[ "$e_row0" -ge 5000 ] || fail "the reprocessor buffer did not recharge for the remaining rows: $line"
echo "  recharged: $line"

rp_fluid_row() { # LABEL BUCKETS FLUID WASTE WASTE_COUNT RESULT
    local label=$1 buckets=$2 fluid=$3 waste=$4 waste_count=$5 result=$6
    local line out want_out e_before e_after n
    echo "== $label: ${buckets} x bigreactors:${fluid}_bucket + ${waste_count} ${waste} -> ${result} for exactly 1000 FE =="
    ctl command "item replace block $T_OUT container.0 with minecraft:air" >/dev/null \
        || fail "the output port refused to clear its slot"
    for n in $(seq 1 "$buckets"); do
        ctl command "clear @s" >/dev/null
        ctl give "bigreactors:${fluid}_bucket" 1 >/dev/null \
            || fail "give bigreactors:${fluid}_bucket failed"
        ctl wait 3
        click_from "$((TX0 + 3)).5" 101 "$((TZ0 + 1)).5" $T_FLUID east
    done
    line=$(status $T_CTRL)
    echo "  after the bucket(s): $line"
    [ "$(rp_fluid "$line")" = "bigreactors:${fluid} $((1000 * buckets)) mB" ] \
        || fail "the fluid injector did not take the ${fluid} bucket(s): $line"
    ctl command "item replace block $T_WASTE container.0 with $waste $waste_count" >/dev/null \
        || fail "the waste injector refused $waste"
    e_before=$(energy_of "$line")
    out=""
    for _ in $(seq 1 40); do
        ctl wait 10 >/dev/null
        line=$(status $T_CTRL)
        case "$line" in
            *"output $result x1"*) out=$result; break ;;
        esac
    done
    want_out=$result
    if [ "${SELFTEST:-}" = reproc-fluid ] && [ "$label" = T7 ]; then
        echo "  SELFTEST=reproc-fluid: expecting minecraft:diamond in the output port (selftest: must fail)"
        want_out=minecraft:diamond
    fi
    echo "  $line"
    [ "$out" = "$want_out" ] || fail "the output port does not hold one $want_out: $line"
    [ "$(rp_fluid "$line")" = "empty" ] || fail "the tank is not empty after the operation: $line"
    e_after=$(energy_of "$line")
    echo "  buffer $e_before -> $e_after FE: the operation spent $((e_before - e_after)) (40 ticks x 25)"
    [ $((e_before - e_after)) -eq 1000 ] || fail "the operation spent $((e_before - e_after)) FE, not 1000: $line"
    [ "$(rp_progress "$line")" = 0 ] || fail "the operation did not reset its progress: $line"
    case "$line" in
        *"waste empty, output $result x1"*) ;;
        *) fail "the operation did not consume the waste: $line" ;;
    esac
}
rp_fluid_row T7 1 cyanite bigreactors:blutonium_ingot 2 bigreactors:ludicrite_ingot
rp_fluid_row T8 1 magentite bigreactors:ludicrite_ingot 2 bigreactors:ridiculite_ingot
rp_fluid_row T9 1 rossinite bigreactors:ridiculite_ingot 2 bigreactors:inanite_ingot
rp_fluid_row T10 2 rossinite bigreactors:benitoite_crystal 16 bigreactors:insanite_ingot

# U. The fluidizer (0.2.25): the jar's 3..16 box, the solid and mixing rows
# ---------------------------------------------------------------------------
echo "== U0: a standalone fluid injector holds a water bucket =="
F_INJ0="150 101 8"
place 150 101 8 bigreactors:fluidizerfluidinjector
ctl command "clear @s" >/dev/null
ctl give minecraft:water_bucket 1 >/dev/null
ctl wait 3
click_from 150.5 101 9.5 150 101 8 south
line=$(status 150 101 8)
echo "  $line"
case "$line" in
    *"minecraft:water 1000 mB"*) ;;
    *) fail "the fluid injector did not take the bucket: $line" ;;
esac
end "setblock 150 101 8 minecraft:air" >/dev/null
ctl wait 3

echo "== U1: the 5x5x5 fluidizer forms with one solid injector =="
FX0=145; FY0=101; FZ0=4
F_CTRL="$((FX0 + 2)) $((FY0 + 2)) $((FZ0 + 4))"
F_SOLID1="$((FX0 + 2)) $FY0 $((FZ0 + 2))"
F_SOLID2="$((FX0 + 2)) $((FY0 + 4)) $((FZ0 + 2))"
F_OUT="$FX0 $((FY0 + 2)) $((FZ0 + 2))"
F_POWER="$((FX0 + 4)) $((FY0 + 1)) $((FZ0 + 1))"
for y in $(seq "$FY0" $((FY0 + 4))); do
    fill_box "$FX0" "$y" "$FZ0" "$((FX0 + 4))" "$y" "$((FZ0 + 4))" bigreactors:fluidizercasing
done
fill_box "$((FX0 + 1))" $((FY0 + 1)) "$((FZ0 + 1))" "$((FX0 + 3))" $((FY0 + 3)) "$((FZ0 + 3))" minecraft:air
place $F_CTRL bigreactors:fluidizercontroller
place $F_SOLID1 bigreactors:fluidizersolidinjector
place $F_OUT bigreactors:fluidizeroutputport
place $F_POWER bigreactors:fluidizerpowerport
ctl wait 6
fp_active() { sed -nE 's/.* active (true|false), [0-9]+\/[0-9]+ FE.*/\1/p' <<<"$1"; }
fp_fluid() { sed -nE 's/.* fluid ([^,]+), progress.*/\1/p' <<<"$1"; }
fp_progress() { sed -nE 's/.* progress ([0-9]+)\/[0-9]+,.*/\1/p' <<<"$1"; }
line=$(status $F_CTRL)
echo "  status: $line"
case "$line" in
    *"formed 5x5x5"*) ;;
    *) fail "the 5x5x5 fluidizer did not form: $line" ;;
esac
case "$line" in
    *"injectors solid,"*) ;;
    *) fail "the fluidizer does not read one solid injector: $line" ;;
esac
[ "$(fp_active "$line")" = false ] || fail "a fresh fluidizer is on: $line"
[ "$(energy_of "$line" || true)" = 0 ] || fail "a fresh fluidizer holds FE: $line"
[ "$(fp_fluid "$line")" = empty ] || fail "a fresh fluidizer holds fluid: $line"
[ "$(fp_progress "$line")" = 0 ] || fail "a fresh fluidizer has progress: $line"

echo "== U2: the controller switches the machine on =="
click_from "$((FX0 + 2)).5" 101 "$((FZ0 + 5)).5" $F_CTRL south
line=$(status $F_CTRL)
echo "  $line"
[ "$(fp_active "$line")" = true ] || fail "the controller did not switch the fluidizer on: $line"
# The one frame of this leg: the fluidizer's south face from the standing spot,
# read-open after the hosted run (e2e-shots artifact), then deleted.
SHOT_DIR=${SHOT_DIR:-$SCRATCH/shots}
mkdir -p "$SHOT_DIR"
ctl screenshot "$SHOT_DIR/fluidizer.png" >/dev/null 2>&1 \
    || fail "the screenshot failed (offscreen renderer): $SHOT_DIR/fluidizer.png"
echo "  shot: $SHOT_DIR/fluidizer.png (the fluidizer's south face: casing shell, controller with its face)"

echo "== U3: a reactor beside the power port charges the buffer =="
RX0=150
fill_box "$RX0" "$FY0" "$FZ0" "$((RX0 + 2))" $((FY0 + 2)) "$((FZ0 + 2))" bigreactors:basic_reactorcasing
place "$((RX0 + 1))" "$FY0" "$FZ0" bigreactors:basic_reactorcontroller
place "$((RX0 + 1))" "$FY0" "$((FZ0 + 2))" bigreactors:basic_reactorsolidaccessport
place "$((RX0 + 1))" $((FY0 + 1)) "$((FZ0 + 1))" bigreactors:basic_reactorfuelrod
place "$((RX0 + 1))" $((FY0 + 2)) "$((FZ0 + 1))" bigreactors:basic_reactorcontrolrod
place "$RX0" $((FY0 + 1)) "$((FZ0 + 1))" bigreactors:basic_reactorpowertapfe_active
ctl wait 6
ctl container "$((RX0 + 1))" "$FY0" "$((FZ0 + 2))" bigreactors:yellorium_ingot 4 >/dev/null
ctl wait 6
click_from "$((RX0 + 1)).5" 101 "$((FZ0 - 1)).5" "$((RX0 + 1))" "$FY0" "$FZ0" north
charge_fluidizer() { # charge_fluidizer MIN
    local _e=0 _line=
    for _ in $(seq 1 20); do
        ctl wait 20 >/dev/null
        _line=$(status $F_POWER)
        _e=$(energy_of "$_line" || echo 0)
        [ -n "$_e" ] && [ "$_e" -ge "$1" ] && break
    done
    [ -n "$_e" ] && [ "$_e" -ge "$1" ] \
        || fail "the power port never charged past $1 FE (reads $_e): $_line"
    echo "  power port: $_line"
}
charge_fluidizer 2000
# Disconnect the source so the buffer only falls by what the machine spends.
place "$RX0" $((FY0 + 1)) "$((FZ0 + 1))" minecraft:air
ctl wait 6
line=$(status $F_CTRL)
e0=$(energy_of "$line")
echo "  buffer after disconnecting the tap: $e0 FE"

echo "== U4: one cyanite ingot makes 1000 mB for exactly 1000 FE =="
ctl command "item replace block $F_SOLID1 container.0 with bigreactors:cyanite_ingot 1" >/dev/null \
    || fail "the solid injector refused the cyanite"
line=""
for _ in $(seq 1 30); do
    ctl wait 10 >/dev/null
    line=$(status $F_CTRL)
    case "$line" in
        *"fluid bigreactors:cyanite 1000 mB"*) break ;;
    esac
done
echo "  $line"
[ "$(fp_fluid "$line")" = "bigreactors:cyanite 1000 mB" ] || fail "the solid row did not make 1000 mB: $line"
e1=$(energy_of "$line")
echo "  buffer $e0 -> $e1 FE: the operation spent $((e0 - e1)) (40 ticks x 25)"
[ $((e0 - e1)) -eq 1000 ] || fail "the operation spent $((e0 - e1)) FE, not 1000: $line"
[ "$(fp_progress "$line")" = 0 ] || fail "the operation did not reset its progress: $line"
line=$(status $F_SOLID1)
echo "  $line"
case "$line" in
    *": empty,"*) ;;
    *) fail "the solid injector did not consume the ingot: $line" ;;
esac

echo "== U5: a cyanite block makes 9000 mB for exactly 9000 FE =="
place "$RX0" $((FY0 + 1)) "$((FZ0 + 1))" bigreactors:basic_reactorpowertapfe_active
charge_fluidizer 12000
place "$RX0" $((FY0 + 1)) "$((FZ0 + 1))" minecraft:air
ctl wait 6
line=$(status $F_CTRL)
e1=$(energy_of "$line")
echo "  buffer after disconnecting the tap: $e1 FE"
ctl command "item replace block $F_SOLID1 container.0 with bigreactors:cyanite_block 1" >/dev/null \
    || fail "the solid injector refused the cyanite block"
line=""
for _ in $(seq 1 30); do
    ctl wait 10 >/dev/null
    line=$(status $F_CTRL)
    case "$line" in
        *"fluid bigreactors:cyanite 10000 mB"*) break ;;
    esac
done
echo "  $line"
[ "$(fp_fluid "$line")" = "bigreactors:cyanite 10000 mB" ] \
    || fail "the block row did not make 9000 mB on top of the 1000: $line"
e2=$(energy_of "$line")
echo "  buffer $e1 -> $e2 FE: the block operation spent $((e1 - e2)) (40 ticks x 225)"
[ $((e1 - e2)) -eq 9000 ] || fail "the block operation spent $((e1 - e2)) FE, not 9000: $line"

echo "== U6: two solid injectors run the mixing row: yellorium + blutonium -> 2000 mB verderium =="
# A fresh controller: the tank and the buffer start empty again (the block is
# broken and placed, so its block entity compound is new).
end "setblock $F_CTRL minecraft:air" >/dev/null
ctl wait 3
place $F_CTRL bigreactors:fluidizercontroller
place $F_SOLID2 bigreactors:fluidizersolidinjector
ctl wait 6
line=$(status $F_CTRL)
echo "  $line"
case "$line" in
    *"injectors solid mixing,"*) ;;
    *) fail "two solid injectors do not read as the mixing machine: $line" ;;
esac
[ "$(fp_fluid "$line")" = empty ] || fail "the fresh controller is not empty: $line"
echo "== U6a: with no FE the operation pauses - no progress, no fluid =="
click_from "$((FX0 + 2)).5" 101 "$((FZ0 + 5)).5" $F_CTRL south
ctl command "item replace block $F_SOLID1 container.0 with bigreactors:yellorium_ingot 1" >/dev/null \
    || fail "the solid injector refused the yellorium"
ctl wait 40
line=$(status $F_CTRL)
echo "  $line"
[ "$(fp_active "$line")" = true ] || fail "the controller did not switch the fluidizer on: $line"
[ "$(fp_progress "$line")" = 0 ] || fail "an unpowered fluidizer made progress: $line"
[ "$(fp_fluid "$line")" = empty ] || fail "an unpowered fluidizer made fluid: $line"
echo "== U6b: the mixing operation spends exactly 4000 FE =="
place "$RX0" $((FY0 + 1)) "$((FZ0 + 1))" bigreactors:basic_reactorpowertapfe_active
charge_fluidizer 6000
place "$RX0" $((FY0 + 1)) "$((FZ0 + 1))" minecraft:air
ctl wait 6
line=$(status $F_CTRL)
e3=$(energy_of "$line")
echo "  buffer after disconnecting the tap: $e3 FE"
ctl command "item replace block $F_SOLID2 container.0 with bigreactors:blutonium_ingot 1" >/dev/null \
    || fail "the second solid injector refused the blutonium"
line=""
for _ in $(seq 1 40); do
    ctl wait 10 >/dev/null
    line=$(status $F_CTRL)
    case "$line" in
        *"fluid bigreactors:verderium 2000 mB"*) break ;;
    esac
done
echo "  $line"
[ "$(fp_fluid "$line")" = "bigreactors:verderium 2000 mB" ] || fail "the mixing row did not make 2000 mB: $line"
e4=$(energy_of "$line")
echo "  buffer $e3 -> $e4 FE: the mixing operation spent $((e3 - e4)) (80 ticks x 50)"
[ $((e3 - e4)) -eq 4000 ] || fail "the mixing operation spent $((e3 - e4)) FE, not 4000: $line"
[ "$(status $F_SOLID1 | sed -nE 's/.*: ([^,]+), t=.*/\1/p')" = "empty" ] || fail "the first injector kept its item"
[ "$(status $F_SOLID2 | sed -nE 's/.*: ([^,]+), t=.*/\1/p')" = "empty" ] || fail "the second injector kept its item"

echo "== U7: a solid and a fluid injector together do not form =="
place "$((FX0 + 1))" "$((FY0 + 4))" "$((FZ0 + 2))" bigreactors:fluidizerfluidinjector
line=$(status $F_CTRL)
echo "  $line"
case "$line" in
    *"not formed"*"injector"*) ;;
    *) fail "a mixed injector pair formed: $line" ;;
esac
place "$((FX0 + 1))" "$((FY0 + 4))" "$((FZ0 + 2))" bigreactors:fluidizercasing
line=$(status $F_CTRL)
case "$line" in
    *"formed 5x5x5"*) ;;
    *) fail "the fluidizer did not re-form after the fluid injector was removed: $line" ;;
esac

# ---------------------------------------------------------------------------
# V. The turbine and the reactor's active (steam) mode (0.2.26)
# ---------------------------------------------------------------------------
echo "== V1: a 5x5x5 turbine forms with three shafts, four blades and four iron coils =="
TX0=133; TY0=101; TZ0=0
T_CTRL="$((TX0 + 2)) $((TY0 + 1)) $((TZ0 + 4))"
T_BEARING="$((TX0 + 4)) $((TY0 + 2)) $((TZ0 + 2))"
T_POWER="$((TX0 + 2)) $((TY0 + 3)) $((TZ0 + 4))"
T_FLUID="$TX0 $TY0 $TZ0"
T_SHAFT1="$((TX0 + 3)) $((TY0 + 2)) $((TZ0 + 2))"
T_SHAFT2="$((TX0 + 2)) $((TY0 + 2)) $((TZ0 + 2))"
T_SHAFT3="$((TX0 + 1)) $((TY0 + 2)) $((TZ0 + 2))"
VX0=$((TX0 - 3)); VY0=$TY0; VZ0=$TZ0
V_CTRL="$((VX0 + 1)) $((VY0 + 1)) $((VZ0 + 2))"
V_PORT="$((VX0 + 2)) $VY0 $VZ0"
V_ACCESS="$((VX0 + 1)) $((VY0 + 1)) $VZ0"
V_CONTROL_ROD="$((VX0 + 1)) $((VY0 + 2)) $((VZ0 + 1))"
V_FUEL_ROD="$((VX0 + 1)) $((VY0 + 1)) $((VZ0 + 1))"
tb_speed() { sed -nE 's/.* speed ([0-9.]+), rotor energy.*/\1/p' <<<"$1"; }
tb_rotor() { sed -nE 's/.* rotor energy ([0-9.]+),.*/\1/p' <<<"$1"; }
tb_steam() { sed -nE 's/.* FE, steam ([0-9]+), water.*/\1/p' <<<"$1"; }
tb_water() { sed -nE 's/.* FE, steam [0-9]+, water ([0-9]+),.*/\1/p' <<<"$1"; }
tb_inductor() { sed -nE 's/.* inductor (true|false), active.*/\1/p' <<<"$1"; }
positive() { awk -v v="$1" 'BEGIN { exit !(v > 0) }'; }
for y in $(seq "$TY0" $((TY0 + 4))); do
    fill_box "$TX0" "$y" "$TZ0" "$((TX0 + 4))" "$y" "$((TZ0 + 4))" bigreactors:basic_turbinecasing
done
fill_box "$((TX0 + 1))" $((TY0 + 1)) "$((TZ0 + 1))" "$((TX0 + 3))" $((TY0 + 3)) "$((TZ0 + 3))" minecraft:air
place $T_FLUID bigreactors:basic_turbinefluidport_forge_active
place $T_BEARING bigreactors:basic_turbinerotorbearing
place $T_CTRL bigreactors:basic_turbinecontroller
place $T_POWER bigreactors:basic_turbinepowertapfe_active
place $T_SHAFT1 bigreactors:basic_turbinerotorshaft
place $T_SHAFT2 bigreactors:basic_turbinerotorshaft
place $T_SHAFT3 bigreactors:basic_turbinerotorshaft
for at in "$((TX0 + 3)) $((TY0 + 3)) $((TZ0 + 2))" "$((TX0 + 3)) $((TY0 + 1)) $((TZ0 + 2))" \
          "$((TX0 + 3)) $((TY0 + 2)) $((TZ0 + 1))" "$((TX0 + 3)) $((TY0 + 2)) $((TZ0 + 3))"; do
    place $at bigreactors:basic_turbinerotorblade
done
for at in "$((TX0 + 2)) $((TY0 + 3)) $((TZ0 + 2))" "$((TX0 + 2)) $((TY0 + 1)) $((TZ0 + 2))" \
          "$((TX0 + 2)) $((TY0 + 2)) $((TZ0 + 1))" "$((TX0 + 2)) $((TY0 + 2)) $((TZ0 + 3))"; do
    place $at minecraft:iron_block
done
ctl wait 8
line=$(status $T_CTRL)
echo "  $line"
case "$line" in
    *"formed 5x5x5, 3 shafts, 4 blades, 4 coils"*) ;;
    *) fail "the 5x5x5 turbine did not form with its rotor and coils: $line" ;;
esac
[ "$(tb_speed "$line")" = 0.0 ] || fail "a fresh turbine's rotor turns: $line"
[ "$(energy_of "$line" || true)" = 0 ] || fail "a fresh turbine holds FE: $line"
[ "$(active_of "$line")" = false ] || fail "a fresh turbine is on: $line"
[ "$(tb_inductor "$line")" = false ] || fail "a fresh turbine's inductor is engaged: $line"

echo "== V2: the controller switches it on and the bearing engages the inductor =="
ctl command "clear @s" >/dev/null
click_from "$((TX0 + 2)).5" 101 "$((TZ0 + 5)).5" $T_CTRL south
line=$(status $T_CTRL)
echo "  $line"
[ "$(active_of "$line")" = true ] || fail "the controller did not switch the turbine on: $line"
SHOT_DIR=${SHOT_DIR:-$SCRATCH/shots}
mkdir -p "$SHOT_DIR"
ctl screenshot "$SHOT_DIR/turbine.png" >/dev/null 2>&1 \
    || fail "the screenshot failed (offscreen renderer): $SHOT_DIR/turbine.png"
echo "  shot: $SHOT_DIR/turbine.png (the turbine's south face: controller and power tap)"
bearing_click() {
    click_from "$((TX0 + 5)).5" 101 "$((TZ0 + 2)).5" $T_BEARING east
    ctl wait 2
    echo "  bearing click action bar: $(ctl messages 10 | jq -c '.actionbar')"
    echo "  bearing: $(status $T_BEARING)"
}
bearing_click
line=$(status $T_CTRL)
echo "  $line"
if [ "$(tb_inductor "$line")" != true ]; then
    echo "  the first bearing click did not engage the inductor; one retry"
    bearing_click
    line=$(status $T_CTRL)
    echo "  $line"
fi
[ "$(tb_inductor "$line")" = true ] || fail "the bearing did not engage the inductor: $line"

echo "== V3: the active reactor fills its steam tank =="
for y in $(seq "$VY0" $((VY0 + 2))); do
    fill_box "$VX0" "$y" "$VZ0" "$((VX0 + 2))" "$y" "$((VZ0 + 2))" bigreactors:reinforced_reactorcasing
done
place $V_CTRL bigreactors:reinforced_reactorcontroller
place $V_ACCESS bigreactors:reinforced_reactorsolidaccessport
place $V_PORT bigreactors:reinforced_reactorfluidport_forge_active
place $V_CONTROL_ROD bigreactors:reinforced_reactorcontrolrod
place $V_FUEL_ROD bigreactors:reinforced_reactorfuelrod
ctl wait 6
line=$(status $V_CTRL)
echo "  $line"
case "$line" in
    *"formed 3x3x3"*"mode active"*) ;;
    *) fail "the 3x3x3 reactor with a fluid port did not form as an active (steam) reactor: $line" ;;
esac
ctl container $V_ACCESS bigreactors:yellorium_ingot 4 >/dev/null
ctl wait 6
for _ in $(seq 1 12); do
    ctl command "clear @s" >/dev/null
    ctl give minecraft:water_bucket 1 >/dev/null
    ctl wait 3
    click_from 132.5 101 -0.5 $V_PORT north
done
line=$(status $V_CTRL)
echo "  $line"
v_water=$(sed -nE 's/.* water ([0-9]+), steam.*/\1/p' <<<"$line")
[ "${v_water:-0}" -ge 12000 ] || fail "the reactor did not take the twelve water buckets: $line"
ctl command "clear @s" >/dev/null
click_from 131.5 101 3.5 $V_CTRL south
line=""
for _ in $(seq 1 60); do
    ctl wait 10 >/dev/null
    line=$(status $V_CTRL)
    v_steam=$(sed -nE 's/.* steam ([0-9]+), mode.*/\1/p' <<<"$line")
    [ "${v_steam:-0}" -gt 0 ] && break
done
echo "  $line"
v_steam=$(sed -nE 's/.* steam ([0-9]+), mode.*/\1/p' <<<"$line")
[ "${v_steam:-0}" -gt 0 ] || fail "the active reactor made no steam: $line"

echo "== V3b: the active reactor's redstone port reads its coolant and vapor tanks =="
# The reactor's coolant (liquid) and vapor (gas) outputs are 0 in a passive
# reactor and the tanks in an active one; the two tanks share one capacity
# (parts x 1000 mB), so topping the water up until the pool stops growing
# settles them exactly (no room left to boil). The port goes in a free shell
# cell of the same formed reactor, with a comparator, wire and lamp to its west
# (the Y phases' rig). SELFTEST=coolant flips the coolant band (it must fail).
V_RPORT="$VX0 $((VY0 + 1)) $((VZ0 + 1))"
V_RCOMP="$((VX0 - 1)) $((VY0 + 1)) $((VZ0 + 1))"
V_RWIRE="$((VX0 - 2)) $((VY0 + 1)) $((VZ0 + 1))"
V_RLAMP="$((VX0 - 3)) $((VY0 + 1)) $((VZ0 + 1))"
v_coolant() { sed -nE 's/.* water ([0-9]+), steam.*/\1/p' <<<"$1"; }
v_vapor() { sed -nE 's/.* steam ([0-9]+), mode.*/\1/p' <<<"$1"; }
# rs_state lives in the X section below; this phase runs before it.
v_rs_state() { ctl block "$1" "$2" "$3" | jq -r '.state // empty'; }
fill_box "$((VX0 - 3))" $VY0 "$((VZ0 + 1))" "$((VX0 - 1))" $VY0 "$((VZ0 + 1))" minecraft:stone
place $V_RPORT bigreactors:reinforced_reactorredstoneport
end "setblock $V_RCOMP minecraft:comparator[facing=east,mode=compare,powered=false]" >/dev/null
end "setblock $V_RWIRE minecraft:redstone_wire" >/dev/null
end "setblock $V_RLAMP minecraft:redstone_lamp" >/dev/null
ctl wait 8
line=$(status $V_CTRL)
echo "  with a redstone port in the shell: $line"
case "$line" in
    *"formed 3x3x3"*) ;;
    *) fail "the active reactor did not form with a redstone port: $line" ;;
esac
say "bigreactors insertion $V_CTRL 100"
ctl wait 6
# Top the water up until the shared pool stops growing AND the reactor has
# cooled below boiling (100 C): at ee172b7 the steam tank can hit its cap while
# the reactor is still hot, so the pool plateaus with every new bucket boiling
# away and the loop must keep feeding and waiting for the heat to fall.
prev_total=-1
for _ in $(seq 1 40); do
    line=$(status $V_CTRL)
    w=$(v_coolant "$line"); s=$(v_vapor "$line")
    total=$(( ${w:-0} + ${s:-0} ))
    [ "$total" = "$prev_total" ] && awk -v h="$(heat_of "$line" || echo 9999)" 'BEGIN { exit !(h < 100) }' && break
    prev_total=$total
    ctl command "clear @s" >/dev/null
    ctl give minecraft:water_bucket 1 >/dev/null
    ctl wait 3
    click_from 132.5 101 -0.5 $V_PORT north
    ctl wait 20 >/dev/null
done
echo "  topped-up tanks: $line"
prev_w=""; prev_s=""; settled=0
for _ in $(seq 1 60); do
    ctl wait 20 >/dev/null
    line=$(status $V_CTRL)
    w=$(v_coolant "$line"); s=$(v_vapor "$line")
    if [ -n "$w" ] && [ "$w" = "$prev_w" ] && [ "$s" = "$prev_s" ]; then settled=1; break; fi
    prev_w=$w; prev_s=$s
done
echo "  settled tanks: $line"
[ "$settled" = 1 ] || fail "the active reactor's tanks never settled: $line"
w=${w:-0}; s=${s:-0}
[ "$w" -gt 0 ] || fail "the coolant tank is empty after the top-up: $line"
# One band read per tank: the exact status value lit, a value 1,000 above dark.
for pair in "outputCoolantAmount:$w" "outputVaporAmount:$s"; do
    sensor=${pair%%:*}; value=${pair##*:}
    say "bigreactors redstone $V_RPORT $sensor ActiveWhileBetween $value $value"
    ctl wait 6
    wire=$(v_rs_state $V_RWIRE); lamp=$(v_rs_state $V_RLAMP)
    echo "  $sensor $value between $value..$value: wire $wire lamp $lamp"
    if [ "${SELFTEST:-}" = coolant ] && [ "$sensor" = outputCoolantAmount ]; then
        echo "  SELFTEST: expecting the coolant band to be dark (selftest: must fail)"
        case "$wire" in *"power=0"*) ;; *) fail "SELFTEST: the coolant sensor drove the wire ($wire), as it must" ;; esac
    else
        case "$wire" in *"power=15"*) ;; *) fail "the $sensor sensor does not read the $value mB the status shows: $wire" ;; esac
        case "$lamp" in *"lit=true"*) ;; *) fail "the $sensor sensor did not light the lamp: $lamp" ;; esac
    fi
    say "bigreactors redstone $V_RPORT $sensor ActiveWhileAbove $((value + 1000))"
    ctl wait 6
    wire=$(v_rs_state $V_RWIRE)
    echo "  $sensor above $((value + 1000)): wire $wire"
    case "$wire" in *"power=0"*) ;; *) fail "the $sensor sensor reads above the status value: $wire" ;; esac
done

echo "== V4: with the reactor port still input, no steam reaches the turbine =="
line=$(status $T_CTRL)
echo "  $line"
[ "$(tb_steam "$line")" = 0 ] || fail "the turbine took steam before the reactor port was set to output: $line"
[ "$(tb_speed "$line")" = 0.0 ] || fail "the turbine turned without steam: $line"

echo "== V5: the reactor's port pushes steam into the turbine: rotor speed and FE rise =="
t0=$(status $T_CTRL)
s0=$(tb_speed "$t0"); e0=$(energy_of "$t0")
ctl command "clear @s" >/dev/null
click_from 132.5 101 -0.5 $V_PORT north
line=$(status $V_PORT)
echo "  reactor fluid port: $line"
[ "$(direction_of "$line")" = output ] || fail "the reactor fluid port did not switch to output: $line"
line=""
for _ in $(seq 1 60); do
    ctl wait 10 >/dev/null
    line=$(status $T_CTRL)
    positive "$(tb_speed "$line")" && break
done
echo "  turbine after the steam push: $line"
line=""; pline=""
for _ in $(seq 1 60); do
    ctl wait 10 >/dev/null
    line=$(status $T_CTRL)
    pline=$(status $T_POWER)
    pt=$(energy_of "$pline" || true)
    [ "${pt:-0}" -gt 0 ] && break
done
sp=$(tb_speed "$line"); w1=$(tb_water "$line"); pt=$(energy_of "$pline" || true)
echo "  turbine before: speed $s0, $e0 FE; after: speed $sp, rotor energy $(tb_rotor "$line"), water $w1: $line"
echo "  power tap: $pline"
echo "  reactor after the steam push: $(status $V_CTRL)"
if [ "${SELFTEST:-}" = turbine ]; then
    echo "  SELFTEST: expecting the rotor speed to stay 0 (selftest: must fail)"
    [ "$sp" = 0.0 ] || fail "SELFTEST: the rotor turned ($sp), as it must"
else
    positive "$sp" || fail "the rotor did not turn on the reactor's steam: $line"
fi
if [ "${SELFTEST:-}" = turbine ]; then
    echo "  SELFTEST: expecting 0 FE in the power tap (selftest: must fail)"
    [ "${pt:-0}" -eq 0 ] || fail "SELFTEST: the inductor made $pt FE, as it must"
else
    [ "${pt:-0}" -gt 0 ] || fail "the engaged inductor made no FE: $pline"
fi
[ "${w1:-0}" -gt 0 ] || fail "no steam was consumed (the water tank is empty): $line"

# ---------------------------------------------------------------------------
# W. The reinforced turbine variant and the remaining parts (0.2.27)
# ---------------------------------------------------------------------------
tb_variant() { sed -nE 's/.* variant ([a-z]+), max extraction.*/\1/p' <<<"$1"; }
tb_maxrate() { sed -nE 's/.* max extraction ([0-9]+) FE\/t,.*/\1/p' <<<"$1"; }
tb_capacity() { sed -nE 's/.* ([0-9]+)\/([0-9]+) FE, steam.*/\2/p' <<<"$1"; }
tb_steam() { sed -nE 's/.* FE, steam ([0-9]+), water.*/\1/p' <<<"$1"; }

echo "== W1: a 7x5x5 reinforced turbine forms at its own capacity and extraction rate =="
WX0=141; WY0=101; WZ0=-12
W_CTRL="$((WX0 + 3)) $WY0 $((WZ0 + 4))"
W_POWER="$((WX0 + 3)) $((WY0 + 1)) $((WZ0 + 4))"
W_BEARING="$((WX0 + 6)) $((WY0 + 2)) $((WZ0 + 2))"
W_FLUID="$WX0 $WY0 $((WZ0 + 2))"
W_CHARGE="$((WX0 + 6)) $((WY0 + 1)) $((WZ0 + 2))"
WRX0=138; WRZ0=-10
W_RCTRL="$((WRX0 + 1)) $((WY0 + 1)) $((WRZ0 + 2))"
W_RACCESS="$((WRX0 + 1)) $((WY0 + 1)) $WRZ0"
W_RPORT="$((WRX0 + 2)) $WY0 $WRZ0"
W_RCONTROL="$((WRX0 + 1)) $((WY0 + 2)) $((WRZ0 + 1))"
W_RFUEL="$((WRX0 + 1)) $((WY0 + 1)) $((WRZ0 + 1))"
# The earlier phases are done with this corner of the arena: clear it first.
fill_box "$WX0" "$WY0" "$WZ0" "$((WX0 + 6))" "$((WY0 + 4))" "$((WZ0 + 4))" minecraft:air
fill_box "$WRX0" "$WY0" "$WRZ0" "$((WRX0 + 2))" "$((WY0 + 2))" "$((WRZ0 + 2))" minecraft:air
for y in $(seq "$WY0" $((WY0 + 4))); do
    fill_box "$WX0" "$y" "$WZ0" "$((WX0 + 6))" "$y" "$((WZ0 + 4))" bigreactors:reinforced_turbinecasing
done
fill_box "$((WX0 + 1))" "$((WY0 + 1))" "$((WZ0 + 1))" "$((WX0 + 5))" "$((WY0 + 3))" "$((WZ0 + 3))" minecraft:air
place $W_FLUID bigreactors:reinforced_turbinefluidport_forge_active
place $W_BEARING bigreactors:reinforced_turbinerotorbearing
place $W_CTRL bigreactors:reinforced_turbinecontroller
place $W_POWER bigreactors:reinforced_turbinepowertapfe_active
place $W_CHARGE bigreactors:reinforced_turbinechargingportfe
for x in $(seq $((WX0 + 5)) -1 $((WX0 + 1))); do
    place "$x" "$((WY0 + 2))" "$((WZ0 + 2))" bigreactors:reinforced_turbinerotorshaft
done
for at in "$((WX0 + 5)) $((WY0 + 3)) $((WZ0 + 2))" "$((WX0 + 5)) $((WY0 + 1)) $((WZ0 + 2))" \
          "$((WX0 + 5)) $((WY0 + 2)) $((WZ0 + 1))" "$((WX0 + 5)) $((WY0 + 2)) $((WZ0 + 3))"; do
    place $at bigreactors:reinforced_turbinerotorblade
done
for at in "$((WX0 + 4)) $((WY0 + 3)) $((WZ0 + 2))" "$((WX0 + 4)) $((WY0 + 1)) $((WZ0 + 2))" \
          "$((WX0 + 4)) $((WY0 + 2)) $((WZ0 + 1))" "$((WX0 + 4)) $((WY0 + 2)) $((WZ0 + 3))"; do
    place $at minecraft:iron_block
done
ctl wait 8
wline=$(status $W_CTRL)
echo "  $wline"
case "$wline" in
    *"formed 7x5x5"*) ;;
    *) fail "the 7x5x5 reinforced turbine did not form: $wline" ;;
esac
w_variant=$(tb_variant "$wline")
w_cap=$(tb_capacity "$wline")
w_max=$(tb_maxrate "$wline")
echo "  variant $w_variant, capacity $w_cap FE, max extraction $w_max FE/t"
[ "$w_variant" = reinforced ] || fail "the reinforced shell reads variant '$w_variant': $wline"
# 139 parts (130 shell + 5 shafts + 4 blades) x 20,000 x 1.0.
[ "$w_cap" = 2780000 ] || fail "the reinforced capacity is $w_cap, not 2780000 (139 parts x 20000 x 1.0): $wline"
[ "$w_max" = 50000000 ] || fail "the reinforced extraction rate is $w_max, not 50000000: $wline"
case "$wline" in
    *"charging ports 1"*) ;;
    *) fail "the charging port is not counted as a part: $wline" ;;
esac
# The basic turbine in the same run is the differential: lower on both.
bline=$(status $T_CTRL)
b_cap=$(tb_capacity "$bline")
b_max=$(tb_maxrate "$bline")
echo "  basic turbine for comparison: capacity $b_cap FE, max extraction $b_max FE/t"
[ "$b_cap" -lt "$w_cap" ] || fail "the basic capacity $b_cap is not lower than the reinforced $w_cap"
[ "$b_max" -lt "$w_max" ] || fail "the basic extraction $b_max is not lower than the reinforced $w_max"

echo "== W2: the reinforced reactor's steam turns the reinforced rotor and fills its tap =="
for y in $(seq "$WY0" $((WY0 + 2))); do
    fill_box "$WRX0" "$y" "$WRZ0" "$((WRX0 + 2))" "$y" "$((WRZ0 + 2))" bigreactors:reinforced_reactorcasing
done
place $W_RCTRL bigreactors:reinforced_reactorcontroller
place $W_RACCESS bigreactors:reinforced_reactorsolidaccessport
place $W_RPORT bigreactors:reinforced_reactorfluidport_forge_active
place $W_RCONTROL bigreactors:reinforced_reactorcontrolrod
place $W_RFUEL bigreactors:reinforced_reactorfuelrod
ctl wait 6
rline=$(status $W_RCTRL)
echo "  $rline"
case "$rline" in
    *"formed 3x3x3"*"mode active"*) ;;
    *) fail "the reinforced reactor with a fluid port did not form as active: $rline" ;;
esac
ctl container $W_RACCESS bigreactors:yellorium_ingot 4 >/dev/null
ctl wait 6
for _ in $(seq 1 12); do
    ctl command "clear @s" >/dev/null
    ctl give minecraft:water_bucket 1 >/dev/null
    ctl wait 3
    click_from 140.5 101 -10.5 $W_RPORT north
done
# Switch the turbine on and engage its inductor before the steam arrives.
ctl command "clear @s" >/dev/null
click_from 144.5 101 -6.5 $W_CTRL south
click_from 148.5 101 -9.5 $W_BEARING east
line=$(status $W_CTRL)
if [ "$(tb_inductor "$line")" != true ]; then
    echo "  the first reinforced bearing click did not engage the inductor; one retry"
    click_from 148.5 101 -9.5 $W_BEARING east
    line=$(status $W_CTRL)
fi
[ "$(tb_inductor "$line")" = true ] || fail "the reinforced bearing did not engage the inductor: $line"
[ "$(active_of "$line")" = true ] || fail "the reinforced controller did not switch the turbine on: $line"
# Switch the reactor on, let it heat, then set its port to output.
click_from 139.5 101 -6.5 $W_RCTRL south
ctl command "clear @s" >/dev/null
click_from 140.5 101 -10.5 $W_RPORT north
rline=$(status $W_RPORT)
echo "  reinforced reactor fluid port: $rline"
[ "$(direction_of "$rline")" = output ] || fail "the reactor fluid port did not switch to output: $rline"
line=""
for _ in $(seq 1 90); do
    ctl wait 10 >/dev/null
    line=$(status $W_CTRL)
    positive "$(tb_speed "$line")" && break
done
echo "  reinforced turbine after the steam push: $line"
positive "$(tb_speed "$line")" || fail "the reinforced rotor did not turn on the reinforced reactor's steam: $line"
pline=""
for _ in $(seq 1 60); do
    ctl wait 10 >/dev/null
    pline=$(status $W_POWER)
    [ "$(energy_of "$pline" || true)" -gt 0 ] && break
done
echo "  reinforced power tap: $pline"
case "$pline" in
    *"/50000000 FE"*) ;;
    *) fail "the reinforced power tap does not buffer at 50000000 FE: $pline" ;;
esac
positive "$(energy_of "$pline" || true)" || fail "the reinforced tap made no FE: $pline"

echo "== W3: the charging port forms and reports its variant's rate =="
cline=$(status $W_CHARGE)
echo "  $cline"
case "$cline" in
    *"rate 25000 FE/t"*) ;;
    *) fail "the reinforced charging port does not report 25000 FE/t: $cline" ;;
esac
echo "== W4: the creative steam generator fills a closed reinforced turbine's tank =="
CX0=120; CY0=101; CZ0=-22
C_CTRL="$CX0 $CY0 $((CZ0 + 2))"
fill_box "$CX0" "$CY0" "$CZ0" "$((CX0 + 2))" "$((CY0 + 2))" "$((CZ0 + 2))" minecraft:air
for y in $(seq "$CY0" $((CY0 + 2))); do
    fill_box "$CX0" "$y" "$CZ0" "$((CX0 + 2))" "$y" "$((CZ0 + 2))" bigreactors:reinforced_turbinecasing
done
place $C_CTRL bigreactors:reinforced_turbinecontroller
place "$CX0" "$CY0" "$CZ0" bigreactors:reinforced_turbinecreativesteamgenerator
place "$((CX0 + 1))" "$CY0" "$((CZ0 + 1))" bigreactors:reinforced_turbinerotorbearing
place "$((CX0 + 1))" "$((CY0 + 1))" "$((CZ0 + 1))" bigreactors:reinforced_turbinerotorshaft
ctl wait 6
line=$(status $C_CTRL)
case "$line" in
    *"formed 3x3x3"*) ;;
    *) fail "the creative-steam turbine did not form: $line" ;;
esac
c_steam=0
for _ in $(seq 1 20); do
    ctl wait 10 >/dev/null
    line=$(status $C_CTRL)
    c_steam=$(tb_steam "$line")
    [ "${c_steam:-0}" -ge 13000 ] && break
done
echo "  $line"
# The 3x3x3's tank: 26 shell cells x 500 mB, capped by the variant at 300,000.
[ "${c_steam:-0}" = 13000 ] || fail "the creative steam generator did not fill the 13000 mB tank: $line"
echo "== W5: the charging port's stone ejects to its output slot =="
echo "  charging port slots before: $(ctl container $W_CHARGE 2>&1)"
ctl container $W_CHARGE minecraft:stone 1 || fail "ctl container refused a stone at $W_CHARGE"
ctl wait 20
cline=$(status $W_CHARGE)
echo "  $cline"
case "$cline" in
    *"minecraft:stone x1"*) ;;
    *) fail "the stone is not in the charging port: $cline" ;;
esac
click_from 148.5 101 -9.5 $W_CHARGE east
cline=$(status $W_CHARGE)
echo "  $cline"
case "$cline" in
    *"out minecraft:stone"*) ;;
    *) fail "the stone was not ejected to the charging port's output slot: $cline" ;;
esac
if [ "${SELFTEST:-}" = variant ]; then
    echo "  SELFTEST: expecting the reinforced capacity to equal the basic one (selftest: must fail)"
    [ "$w_cap" = "$b_cap" ] || fail "SELFTEST: the reinforced capacity is $w_cap, not the basic $b_cap, as it must be"
fi

# ---------------------------------------------------------------------------
# X. The redstone port's sensor surface (0.2.28)
# ---------------------------------------------------------------------------
rs_state() { ctl block "$1" "$2" "$3" | jq -r '.state // empty'; }
rs_speed_at_least() { awk -v v="$1" -v min="$2" 'BEGIN { exit !(v >= min) }'; }

echo "== X1: a redstone port's rotor-speed output sensor drives its comparator, wire and lamp =="
XX0=146; XY0=101; XZ0=12
X_CTRL="$((XX0 + 2)) $((XY0 + 1)) $((XZ0 + 4))"
X_BEARING="$((XX0 + 4)) $((XY0 + 2)) $((XZ0 + 2))"
X_PORT="$XX0 $((XY0 + 2)) $((XZ0 + 1))"
X_PORT2="$((XX0 + 2)) $((XY0 + 2)) $((XZ0 + 4))"
X_COMP="$((XX0 - 1)) $((XY0 + 2)) $((XZ0 + 1))"
X_WIRE="$((XX0 - 2)) $((XY0 + 2)) $((XZ0 + 1))"
X_LAMP="$((XX0 - 3)) $((XY0 + 2)) $((XZ0 + 1))"
X_SIGNAL="$((XX0 + 2)) $((XY0 + 2)) $((XZ0 + 5))"
for y in $(seq "$XY0" $((XY0 + 4))); do
    fill_box "$XX0" "$y" "$XZ0" "$((XX0 + 4))" "$y" "$((XZ0 + 4))" bigreactors:basic_turbinecasing
done
fill_box "$((XX0 + 1))" $((XY0 + 1)) "$((XZ0 + 1))" "$((XX0 + 3))" $((XY0 + 3)) "$((XZ0 + 3))" minecraft:air
place $X_BEARING bigreactors:basic_turbinerotorbearing
place $X_CTRL bigreactors:basic_turbinecontroller
# Off the rotor's line: the rotor ends against the casing at XX0,XY0+2,XZ0+2,
# so the port sits one cell aside (it still touches the comparator).
place "$XX0" "$((XY0 + 2))" "$((XZ0 + 1))" bigreactors:basic_turbineredstoneport
place "$((XX0 + 2))" "$((XY0 + 2))" "$((XZ0 + 4))" bigreactors:basic_turbineredstoneport
place "$((XX0 + 1))" "$XY0" "$((XZ0 + 1))" bigreactors:basic_turbinecreativesteamgenerator
for at in "$((XX0 + 3)) $((XY0 + 2)) $((XZ0 + 2))" "$((XX0 + 2)) $((XY0 + 2)) $((XZ0 + 2))" "$((XX0 + 1)) $((XY0 + 2)) $((XZ0 + 2))"; do
    place $at bigreactors:basic_turbinerotorshaft
done
for at in "$((XX0 + 3)) $((XY0 + 3)) $((XZ0 + 2))" "$((XX0 + 3)) $((XY0 + 1)) $((XZ0 + 2))" \
          "$((XX0 + 3)) $((XY0 + 2)) $((XZ0 + 1))" "$((XX0 + 3)) $((XY0 + 2)) $((XZ0 + 3))"; do
    place $at bigreactors:basic_turbinerotorblade
done
for at in "$((XX0 + 2)) $((XY0 + 3)) $((XZ0 + 2))" "$((XX0 + 2)) $((XY0 + 1)) $((XZ0 + 2))" \
          "$((XX0 + 2)) $((XY0 + 2)) $((XZ0 + 1))" "$((XX0 + 2)) $((XY0 + 2)) $((XZ0 + 3))"; do
    place $at minecraft:iron_block
done
# The comparator's input is the block on its FACING side (the pin's
# diode_input_signal reads pos.relative(facing)), so facing=east reads the
# port at XX0 and drives the wire at XX0-2.
# Solid support under the diode, the wire and the lamp: a floating wire may
# drop on the first neighbour update it gets.
fill_box "$((XX0 - 3))" "$((XY0 + 1))" "$((XZ0 + 1))" "$((XX0 - 1))" "$((XY0 + 1))" "$((XZ0 + 1))" minecraft:stone
end "setblock $X_COMP minecraft:comparator[facing=east,mode=compare,powered=false]" >/dev/null
end "setblock $X_WIRE minecraft:redstone_wire" >/dev/null
end "setblock $X_LAMP minecraft:redstone_lamp" >/dev/null
ctl wait 8
echo "  placed: comparator $(rs_state $X_COMP) wire $(rs_state $X_WIRE) lamp $(rs_state $X_LAMP)"
line=$(status $X_CTRL)
echo "  $line"
case "$line" in
    *"formed 5x5x5"*) ;;
    *) fail "the redstone-port turbine did not form: $line" ;;
esac
ctl command "clear @s" >/dev/null
click_from "$((XX0 + 2)).5" "$XY0" "$((XZ0 + 5)).5" $X_CTRL south
line=$(status $X_CTRL)
[ "$(active_of "$line")" = true ] || fail "the redstone-port turbine did not switch on: $line"
say "bigreactors redstone $X_PORT outputRotorSpeed ActiveWhileAbove 0"
ctl wait 4
pline=$(status $X_PORT)
echo "  redstone port: $pline"
case "$pline" in
    *"sensor outputRotorSpeed, ActiveWhileAbove 0"*) ;;
    *) fail "the redstone port did not take its sensor: $pline" ;;
esac
speed=0
for _ in $(seq 1 90); do
    ctl wait 10 >/dev/null
    line=$(status $X_CTRL)
    speed=$(tb_speed "$line")
    rs_speed_at_least "${speed:-0}" 5 && break
done
echo "  spinning: $line"
rs_speed_at_least "${speed:-0}" 5 || fail "the turbine never spun: $line"
comp=$(rs_state $X_COMP); wire=$(rs_state $X_WIRE); lamp=$(rs_state $X_LAMP)
echo "  speed $speed -> wire $wire comparator $comp lamp $lamp"
case "$wire" in *"power=15"*) ;; *) fail "the wire beside the port reads no signal: $wire" ;; esac
case "$comp" in *"powered=true"*) ;; *) fail "the comparator reads no signal: $comp" ;; esac
case "$lamp" in *"lit=true"*) ;; *) fail "the lamp did not light: $lamp" ;; esac
if [ "${SELFTEST:-}" = redstone ]; then
    echo "  SELFTEST: expecting the port to emit nothing (selftest: must fail)"
    case "$wire" in *"power=0"*) ;; *) fail "SELFTEST: the port drove the wire ($wire), as it must" ;; esac
fi
say "bigreactors redstone $X_PORT outputRotorSpeed ActiveWhileAbove 100000"
ctl wait 6
wire=$(rs_state $X_WIRE); lamp=$(rs_state $X_LAMP)
echo "  above the threshold: wire $wire lamp $lamp"
case "$wire" in *"power=0"*) ;; *) fail "the port still drives the wire above its threshold: $wire" ;; esac
case "$lamp" in *"lit=false"*) ;; *) fail "the lamp stays lit above the threshold: $lamp" ;; esac
say "bigreactors redstone $X_PORT outputRotorSpeed ActiveWhileBelow 100000"
ctl wait 6
wire=$(rs_state $X_WIRE)
echo "  below the threshold: wire $wire"
case "$wire" in *"power=15"*) ;; *) fail "the port does not drive the wire below its threshold: $wire" ;; esac
say "bigreactors redstone $X_PORT outputRotorSpeed ActiveWhileBetween 100000 200000"
ctl wait 6
wire=$(rs_state $X_WIRE)
echo "  between, outside the band: wire $wire"
case "$wire" in *"power=0"*) ;; *) fail "the port drives the wire outside its between band: $wire" ;; esac
say "bigreactors redstone $X_PORT outputRotorSpeed ActiveWhileBetween 0 1000"
ctl wait 6
wire=$(rs_state $X_WIRE)
echo "  between, inside the band: wire $wire"
case "$wire" in *"power=15"*) ;; *) fail "the port does not drive the wire inside its between band: $wire" ;; esac

echo "== X2: the on/off input sensor: a redstone block beside the port flips the turbine's active =="
ctl command "clear @s" >/dev/null
click_from "$((XX0 + 2)).5" "$XY0" "$((XZ0 + 5)).5" $X_CTRL south
ctl wait 4
line=$(status $X_CTRL)
[ "$(active_of "$line")" = false ] || fail "the turbine did not switch off: $line"
say "bigreactors redstone $X_PORT2 inputActive SetFromSignal 0"
ctl wait 4
place $X_SIGNAL minecraft:redstone_block
ctl wait 6
line=$(status $X_CTRL)
echo "  after the redstone block: $line"
[ "$(active_of "$line")" = true ] || fail "the input sensor did not switch the turbine on: $line"
end "setblock $X_SIGNAL minecraft:air" >/dev/null
ctl wait 6
line=$(status $X_CTRL)
echo "  after removing it: $line"
[ "$(active_of "$line")" = false ] || fail "the input sensor did not switch the turbine off: $line"
say "bigreactors redstone $X_PORT2 inputActive ToggleOnPulse 0"
ctl wait 4
place $X_SIGNAL minecraft:redstone_block
ctl wait 6
line=$(status $X_CTRL)
echo "  pulse on: $line"
[ "$(active_of "$line")" = true ] || fail "the pulse did not toggle the turbine on: $line"
end "setblock $X_SIGNAL minecraft:air" >/dev/null
ctl wait 6
line=$(status $X_CTRL)
echo "  pulse off (no toggle): $line"
[ "$(active_of "$line")" = true ] || fail "the falling edge toggled the turbine: $line"
place $X_SIGNAL minecraft:redstone_block
ctl wait 6
line=$(status $X_CTRL)
echo "  second pulse: $line"
[ "$(active_of "$line")" = false ] || fail "the second rising edge did not toggle the turbine off: $line"
end "setblock $X_SIGNAL minecraft:air" >/dev/null

echo "== X3: the reinforced redstone port: the same part code on the reinforced variant =="
X3X0=146; X3Y0=101; X3Z0=20
X3_CTRL="$((X3X0 + 1)) $X3Y0 $X3Z0"
X3_BEARING="$((X3X0 + 2)) $((X3Y0 + 1)) $((X3Z0 + 1))"
X3_PORT="$X3X0 $X3Y0 $X3Z0"
X3_COMP="$((X3X0 - 1)) $X3Y0 $X3Z0"
X3_WIRE="$((X3X0 - 2)) $X3Y0 $X3Z0"
X3_LAMP="$((X3X0 - 3)) $X3Y0 $X3Z0"
for y in $(seq "$X3Y0" $((X3Y0 + 2))); do
    fill_box "$X3X0" "$y" "$X3Z0" "$((X3X0 + 2))" "$y" "$((X3Z0 + 2))" bigreactors:reinforced_turbinecasing
done
fill_box "$((X3X0 + 1))" $((X3Y0 + 1)) "$((X3Z0 + 1))" "$((X3X0 + 1))" $((X3Y0 + 1)) "$((X3Z0 + 1))" minecraft:air
place $X3_BEARING bigreactors:reinforced_turbinerotorbearing
place $X3_CTRL bigreactors:reinforced_turbinecontroller
place $X3_PORT bigreactors:reinforced_turbineredstoneport
# The rotor is the one interior cell (3x3x3: 26 shell + 1 shaft = the 27-part minimum).
place "$((X3X0 + 1))" $((X3Y0 + 1)) "$((X3Z0 + 1))" bigreactors:reinforced_turbinerotorshaft
# The floor at y=100 supports the diode, the wire and the lamp.
end "setblock $X3_COMP minecraft:comparator[facing=east,mode=compare,powered=false]" >/dev/null
end "setblock $X3_WIRE minecraft:redstone_wire" >/dev/null
end "setblock $X3_LAMP minecraft:redstone_lamp" >/dev/null
ctl wait 8
line=$(status $X3_CTRL)
echo "  $line"
case "$line" in
    *"formed 3x3x3"*"variant reinforced"*) ;;
    *) fail "the reinforced redstone-port turbine did not form: $line" ;;
esac
# At speed 0, `below 1` passes (0 < 1) - the port emits with no rotor motion.
say "bigreactors redstone $X3_PORT outputRotorSpeed ActiveWhileBelow 1"
ctl wait 6
wire=$(rs_state $X3_WIRE); comp=$(rs_state $X3_COMP); lamp=$(rs_state $X3_LAMP)
echo "  reinforced port at speed 0 below 1: wire $wire comparator $comp lamp $lamp"
case "$wire" in *"power=15"*) ;; *) fail "the reinforced port drives no wire: $wire" ;; esac
case "$comp" in *"powered=true"*) ;; *) fail "the reinforced port's comparator reads no signal: $comp" ;; esac
case "$lamp" in *"lit=true"*) ;; *) fail "the reinforced port's lamp did not light: $lamp" ;; esac
say "bigreactors redstone $X3_PORT outputRotorSpeed ActiveWhileAbove 100000"
ctl wait 6
wire=$(rs_state $X3_WIRE); lamp=$(rs_state $X3_LAMP)
echo "  reinforced port above its threshold: wire $wire lamp $lamp"
case "$wire" in *"power=0"*) ;; *) fail "the reinforced port still drives the wire above its threshold: $wire" ;; esac
case "$lamp" in *"lit=false"*) ;; *) fail "the reinforced port's lamp stays lit above its threshold: $lamp" ;; esac
echo "== X4: the remaining sensors: energy/coolant/vapor outputs and the coil/flow inputs =="
tb_intake() { sed -nE 's/.* max intake ([0-9]+),.*/\1/p' <<<"$1"; }
tb_steam() { sed -nE 's/.* steam ([0-9]+),.*/\1/p' <<<"$1"; }
tb_water() { sed -nE 's/.* water ([0-9]+),.*/\1/p' <<<"$1"; }
# The turbine's tank has filled with water and its rotor has stopped, so every
# value here is stable: each band can assert the exact number the status shows.
line=$(status $X_CTRL)
echo "  $line"
water=$(tb_water "$line"); steam=$(tb_steam "$line")
say "bigreactors redstone $X_PORT outputCoolantAmount ActiveWhileBetween $water $water"
ctl wait 6
wire=$(rs_state $X_WIRE)
echo "  coolant exactly $water: wire $wire"
case "$wire" in *"power=15"*) ;; *) fail "the coolant sensor does not read the $water mB the status shows: $wire" ;; esac
say "bigreactors redstone $X_PORT outputCoolantAmount ActiveWhileAbove $water"
ctl wait 6
wire=$(rs_state $X_WIRE)
echo "  coolant above $water: wire $wire"
case "$wire" in *"power=0"*) ;; *) fail "the coolant sensor reads above the tank's $water mB: $wire" ;; esac
say "bigreactors redstone $X_PORT outputVaporAmount ActiveWhileBetween $steam $steam"
ctl wait 6
wire=$(rs_state $X_WIRE)
echo "  vapor exactly $steam: wire $wire"
case "$wire" in *"power=15"*) ;; *) fail "the vapor sensor does not read the $steam mB the status shows: $wire" ;; esac
say "bigreactors redstone $X_PORT outputVaporAmount ActiveWhileAbove $steam"
ctl wait 6
wire=$(rs_state $X_WIRE)
echo "  vapor above $steam: wire $wire"
case "$wire" in *"power=0"*) ;; *) fail "the vapor sensor reads above the tank's $steam mB: $wire" ;; esac
say "bigreactors redstone $X_PORT outputEnergyAmount ActiveWhileBetween 0 0"
ctl wait 6
wire=$(rs_state $X_WIRE)
echo "  energy under 1% between 0 0: wire $wire"
case "$wire" in *"power=15"*) ;; *) fail "the energy sensor is not 0% under 1% of the buffer: $wire" ;; esac
say "bigreactors redstone $X_PORT outputEnergyAmount ActiveWhileAbove 0"
ctl wait 6
wire=$(rs_state $X_WIRE)
echo "  energy under 1% above 0: wire $wire"
case "$wire" in *"power=0"*) ;; *) fail "the energy sensor reads above 0 under 1% of the buffer: $wire" ;; esac
# The positive legs: a fresh controller buffer fills from the spinning rotor.
echo "  -- a fresh controller buffer: the percentage and vapor above zero --"
# The regulator goes first: the fresh tank fills with steam in a few ticks and
# turns to water at the old 1000 mB intake before the rotor can charge
# (measured in run 50293988131). A small rate keeps the tank for thousands of
# ticks; a closed turbine stalls when it fills with condensate.
say "bigreactors redstone $X_PORT2 inputFlowRegulator SetFromSignal 2 2"
place $X_CTRL minecraft:air
ctl wait 2
place $X_CTRL bigreactors:basic_turbinecontroller
ctl wait 4
place $X_SIGNAL minecraft:redstone_block
ctl wait 6
line=$(status $X_CTRL)
echo "  the regulator at 2: $line"
[ "$(tb_intake "$line")" = 2 ] || fail "the regulator is not 2: $line"
click_from "$((XX0 + 2)).5" "$XY0" "$((XZ0 + 5)).5" $X_CTRL south
ctl wait 4
line=$(status $X_CTRL)
echo "  after the reset: $line"
[ "$(active_of "$line")" = true ] || fail "the reset turbine did not switch on: $line"
say "bigreactors redstone $X_PORT2 inputEngageCoils SetFromSignal 0"
end "setblock $X_SIGNAL minecraft:air" >/dev/null
ctl wait 2
place $X_SIGNAL minecraft:redstone_block
ctl wait 6
line=$(status $X_BEARING)
echo "  coils from the signal: $line"
[ "$(tb_inductor "$line")" = true ] || fail "inputEngageCoils SetFromSignal did not engage the inductor: $line"
pct=0
# The rotor ramps with a ~560-tick time constant, so the wait is in long chunks.
for _ in $(seq 1 60); do
    ctl wait 100 >/dev/null
    line=$(status $X_CTRL)
    fe=$(energy_of "$line")
    cap=$(capacity_of "$line")
    pct=$(( ${fe:-0} * 100 / ${cap:-1} ))
    [ "$pct" -ge 1 ] && break
done
echo "  charged: $fe/$cap FE (${pct}%)"
[ "$pct" -ge 1 ] || fail "the engaged inductor did not charge 1% of the buffer: $line"
say "bigreactors redstone $X_PORT outputEnergyAmount ActiveWhileAbove 0"
ctl wait 6
wire=$(rs_state $X_WIRE)
echo "  energy $pct above 0: wire $wire"
case "$wire" in *"power=15"*) ;; *) fail "the energy sensor reads 0 at $fe FE: $wire" ;; esac
say "bigreactors redstone $X_PORT outputEnergyAmount ActiveWhileAbove 100"
ctl wait 6
wire=$(rs_state $X_WIRE)
echo "  energy above 100: wire $wire"
case "$wire" in *"power=0"*) ;; *) fail "the energy percentage is above 100: $wire" ;; esac
say "bigreactors redstone $X_PORT outputVaporAmount ActiveWhileAbove 0"
ctl wait 6
wire=$(rs_state $X_WIRE)
echo "  vapor above 0: wire $wire"
case "$wire" in *"power=15"*) ;; *) fail "the vapor sensor reads 0 with steam in the tank: $wire" ;; esac
say "bigreactors redstone $X_PORT outputVaporAmount ActiveWhileAbove 1000000000"
ctl wait 6
wire=$(rs_state $X_WIRE)
echo "  vapor above a billion: wire $wire"
case "$wire" in *"power=0"*) ;; *) fail "the vapor sensor is not the tank's amount: $wire" ;; esac
say "bigreactors redstone $X_PORT outputCoolantAmount ActiveWhileAbove 0"
ctl wait 6
wire=$(rs_state $X_WIRE)
echo "  coolant above 0: wire $wire"
case "$wire" in *"power=15"*) ;; *) fail "the coolant sensor reads 0 with water in the tank: $wire" ;; esac
echo "== X5: the coil toggle and the flow regulator inputs =="
say "bigreactors redstone $X_PORT2 inputEngageCoils ToggleOnPulse 0"
end "setblock $X_SIGNAL minecraft:air" >/dev/null
ctl wait 6
line=$(status $X_BEARING)
echo "  coils toggle, falling edge (no change): $line"
[ "$(tb_inductor "$line")" = true ] || fail "the falling edge toggled the inductor: $line"
place $X_SIGNAL minecraft:redstone_block
ctl wait 6
line=$(status $X_BEARING)
echo "  coils toggle, rising edge: $line"
[ "$(tb_inductor "$line")" = false ] || fail "the rising edge did not toggle the inductor: $line"
end "setblock $X_SIGNAL minecraft:air" >/dev/null
ctl wait 6
line=$(status $X_BEARING)
echo "  coils toggle, second falling edge (no change): $line"
[ "$(tb_inductor "$line")" = false ] || fail "the second falling edge toggled the inductor: $line"
say "bigreactors redstone $X_PORT2 inputFlowRegulator SetFromSignal 200 0"
place $X_SIGNAL minecraft:redstone_block
ctl wait 6
line=$(status $X_CTRL)
echo "  flow SetFromSignal, signal: $line"
[ "$(tb_intake "$line")" = 200 ] || fail "the regulator is not 200 on the signal: $line"
end "setblock $X_SIGNAL minecraft:air" >/dev/null
ctl wait 6
line=$(status $X_CTRL)
echo "  flow SetFromSignal, no signal: $line"
[ "$(tb_intake "$line")" = 0 ] || fail "the regulator is not 0 without a signal: $line"
say "bigreactors redstone $X_PORT2 inputFlowRegulator SetFromSignalLevel 0"
place $X_SIGNAL minecraft:redstone_block
ctl wait 6
line=$(status $X_CTRL)
echo "  flow SetFromSignalLevel at 15: $line"
[ "$(tb_intake "$line")" = 1000 ] || fail "the level did not set 100% of the 1000 mB hard limit: $line"
end "setblock $X_SIGNAL minecraft:air" >/dev/null
ctl wait 6
line=$(status $X_CTRL)
echo "  flow SetFromSignalLevel at 0: $line"
[ "$(tb_intake "$line")" = 0 ] || fail "the level did not set 0% at no signal: $line"
say "bigreactors redstone $X_PORT2 inputFlowRegulator AugmentOnPulse 300"
place $X_SIGNAL minecraft:redstone_block
ctl wait 6
line=$(status $X_CTRL)
echo "  augment, rising edge: $line"
[ "$(tb_intake "$line")" = 300 ] || fail "the rising edge did not augment 0 by 300: $line"
end "setblock $X_SIGNAL minecraft:air" >/dev/null
ctl wait 6
line=$(status $X_CTRL)
echo "  augment, falling edge (no change): $line"
[ "$(tb_intake "$line")" = 300 ] || fail "the falling edge ran the pulse action: $line"
say "bigreactors redstone $X_PORT2 inputFlowRegulator ReduceOnPulse 100"
place $X_SIGNAL minecraft:redstone_block
ctl wait 6
line=$(status $X_CTRL)
echo "  reduce, rising edge: $line"
[ "$(tb_intake "$line")" = 200 ] || fail "the rising edge did not reduce 300 by 100: $line"
end "setblock $X_SIGNAL minecraft:air" >/dev/null
ctl wait 6
line=$(status $X_CTRL)
echo "  reduce, falling edge (no change): $line"
[ "$(tb_intake "$line")" = 200 ] || fail "the falling edge ran the reduce: $line"

# ---------------------------------------------------------------------------
# Y. The reactor's redstone port (0.2.30)
# Y7 (evidence-only): a passive reactor's coolant and vapor output sensors read
# 0 whatever its tank holds (upstream: getOperationalMode().isPassive() ? 0 :
# the tank), proven with 4,000 mB water and 2,000 mB steam seeded into the
# reinforced Y6 reactor's real tank. SELFTEST=coolant-passive expects the
# coolant sensor to read the tank (which must fail).
# ---------------------------------------------------------------------------
echo "== Y1: a reactor redstone port's fuel-amount output drives its comparator, wire and lamp =="
YX0=100; YY0=107; YZ0=18
Y_CTRL="$((YX0 + 2)) $YY0 $YZ0"
Y_PORT="$YX0 $YY0 $YZ0"
Y_PORT2="$YX0 $((YY0 + 1)) $((YZ0 + 2))"
Y_ACCESS="$((YX0 + 1)) $YY0 $((YZ0 + 2))"
Y_COMP="$((YX0 - 1)) $YY0 $YZ0"
Y_WIRE="$((YX0 - 2)) $YY0 $YZ0"
Y_LAMP="$((YX0 - 3)) $YY0 $YZ0"
Y_SIGNAL2="$((YX0 - 1)) $((YY0 + 1)) $((YZ0 + 2))"
# The platform supports the reactor, the comparator line and the player's feet.
fill_box "$((YX0 - 3))" $((YY0 - 1)) $YZ0 "$((YX0 + 11))" $((YY0 - 1)) "$((YZ0 + 2))" minecraft:stone
for y in $(seq "$YY0" $((YY0 + 2))); do
    fill_box "$YX0" "$y" "$YZ0" "$((YX0 + 2))" "$y" "$((YZ0 + 2))" bigreactors:basic_reactorcasing
done
place "$((YX0 + 1))" $((YY0 + 1)) "$((YZ0 + 1))" bigreactors:basic_reactorfuelrod
place "$((YX0 + 1))" $((YY0 + 2)) "$((YZ0 + 1))" bigreactors:basic_reactorcontrolrod
place $Y_CTRL bigreactors:basic_reactorcontroller
place $Y_PORT bigreactors:basic_reactorredstoneport
place $Y_PORT2 bigreactors:basic_reactorredstoneport
place $Y_ACCESS bigreactors:basic_reactorsolidaccessport
end "setblock $Y_COMP minecraft:comparator[facing=east,mode=compare,powered=false]" >/dev/null
end "setblock $Y_WIRE minecraft:redstone_wire" >/dev/null
end "setblock $Y_LAMP minecraft:redstone_lamp" >/dev/null
ctl wait 8
line=$(status $Y_CTRL)
echo "  $line"
case "$line" in
    *"formed 3x3x3"*) ;;
    *) fail "the redstone-port reactor did not form: $line" ;;
esac
ctl container $Y_ACCESS bigreactors:yellorium_ingot 4 >/dev/null
ctl wait 8
line=$(status $Y_CTRL)
echo "  fuelled: $line"
[ "$(fuel_of "$line")" = 4000 ] || fail "the reactor did not take the four ingots: $line"
say "bigreactors redstone $Y_PORT outputFuelAmount ActiveWhileAbove 0"
ctl wait 6
pline=$(status $Y_PORT)
echo "  redstone port: $pline"
case "$pline" in
    *"sensor outputFuelAmount, ActiveWhileAbove 0"*) ;;
    *) fail "the reactor port did not take its sensor: $pline" ;;
esac
wire=$(rs_state $Y_WIRE); comp=$(rs_state $Y_COMP); lamp=$(rs_state $Y_LAMP)
echo "  fuel 4000 above 0: wire $wire comparator $comp lamp $lamp"
case "$wire" in *"power=15"*) ;; *) fail "the reactor port drives no wire: $wire" ;; esac
case "$comp" in *"powered=true"*) ;; *) fail "the reactor port's comparator reads no signal: $comp" ;; esac
case "$lamp" in *"lit=true"*) ;; *) fail "the reactor port's lamp did not light: $lamp" ;; esac
if [ "${SELFTEST:-}" = reactorredstone ]; then
    echo "  SELFTEST: expecting the reactor port to emit nothing (selftest: must fail)"
    case "$wire" in *"power=0"*) ;; *) fail "SELFTEST: the reactor port drove the wire ($wire), as it must" ;; esac
fi
say "bigreactors redstone $Y_PORT outputFuelAmount ActiveWhileAbove 100000"
ctl wait 6
wire=$(rs_state $Y_WIRE); lamp=$(rs_state $Y_LAMP)
echo "  fuel above 100000: wire $wire lamp $lamp"
case "$wire" in *"power=0"*) ;; *) fail "the reactor port still drives the wire above its threshold: $wire" ;; esac
case "$lamp" in *"lit=false"*) ;; *) fail "the reactor port's lamp stays lit above its threshold: $lamp" ;; esac
say "bigreactors redstone $Y_PORT outputFuelAmount ActiveWhileBelow 10000"
ctl wait 6
wire=$(rs_state $Y_WIRE)
echo "  fuel below 10000: wire $wire"
case "$wire" in *"power=15"*) ;; *) fail "the reactor port does not drive the wire below its threshold: $wire" ;; esac
say "bigreactors redstone $Y_PORT outputFuelAmount ActiveWhileBetween 3000 5000"
ctl wait 6
wire=$(rs_state $Y_WIRE)
echo "  fuel between 3000..5000: wire $wire"
case "$wire" in *"power=15"*) ;; *) fail "the reactor port does not drive the wire inside its between band: $wire" ;; esac

echo "== Y2: the heat, richness and energy output sensors read the reactor's own values =="
ctl command "clear @s" >/dev/null
click_from "$((YX0 + 3)).5" $YY0 "$((YZ0 + 0)).5" $Y_CTRL east
line=$(status $Y_CTRL)
[ "$(active_of "$line")" = true ] || fail "the redstone-port reactor did not switch on: $line"
heat=0; prev=0; stable=0
# The heat ramps fast, so a band around a transient read is a race: wait until
# two consecutive reads differ by at most 1 C (steady state), then band it.
for _ in $(seq 1 80); do
    ctl wait 20 >/dev/null
    line=$(status $Y_CTRL)
    heat=$(heat_of "$line")
    [ -n "$heat" ] || continue
    hi=${heat%%.*}
    if [ "$prev" -gt 0 ] && [ $(( hi > prev ? hi - prev : prev - hi )) -le 1 ]; then
        stable=1
        break
    fi
    prev=$hi
done
echo "  hot: $line"
[ "$stable" = 1 ] || fail "the reactor heat never settled: $line"
heat_int=${heat%%.*}; fuel_heat=$(fuel_heat_of "$line"); fuel_heat_int=${fuel_heat%%.*}
energy=$(energy_of "$line"); cap=$(capacity_of "$line"); pct=$((energy * 100 / cap))
say "bigreactors redstone $Y_PORT outputCasingTemperature ActiveWhileBetween $((heat_int - 15)) $((heat_int + 15))"
ctl wait 6
wire=$(rs_state $Y_WIRE)
echo "  casing temperature $heat_int in $((heat_int - 15))..$((heat_int + 15)): wire $wire"
case "$wire" in *"power=15"*) ;; *) fail "the casing sensor does not read the $heat_int C the status shows: $wire" ;; esac
say "bigreactors redstone $Y_PORT outputCasingTemperature ActiveWhileAbove $((heat_int + 500))"
ctl wait 6
wire=$(rs_state $Y_WIRE)
echo "  casing temperature above $((heat_int + 500)): wire $wire"
case "$wire" in *"power=0"*) ;; *) fail "the casing sensor reads far above the status heat: $wire" ;; esac
say "bigreactors redstone $Y_PORT outputFuelTemperature ActiveWhileBetween $((fuel_heat_int - 30)) $((fuel_heat_int + 30))"
ctl wait 6
wire=$(rs_state $Y_WIRE)
echo "  fuel temperature $fuel_heat_int in $((fuel_heat_int - 30))..$((fuel_heat_int + 30)): wire $wire"
case "$wire" in *"power=15"*) ;; *) fail "the fuel sensor does not read the $fuel_heat_int C the status shows: $wire" ;; esac
say "bigreactors redstone $Y_PORT outputFuelTemperature ActiveWhileAbove $((fuel_heat_int + 500))"
ctl wait 6
wire=$(rs_state $Y_WIRE)
echo "  fuel temperature above $((fuel_heat_int + 500)): wire $wire"
case "$wire" in *"power=0"*) ;; *) fail "the fuel sensor reads far above the status heat: $wire" ;; esac
say "bigreactors redstone $Y_PORT outputFuelRichness ActiveWhileAbove 0"
ctl wait 6
wire=$(rs_state $Y_WIRE)
echo "  richness above 0 (fuel $(fuel_of "$line"), waste $(waste_of "$line")): wire $wire"
case "$wire" in *"power=15"*) ;; *) fail "the richness sensor reads 0 with fuel in the tank: $wire" ;; esac
say "bigreactors redstone $Y_PORT outputFuelRichness ActiveWhileAbove 100"
ctl wait 6
wire=$(rs_state $Y_WIRE)
echo "  richness above 100: wire $wire"
case "$wire" in *"power=0"*) ;; *) fail "the richness sensor is not a percentage: $wire" ;; esac
say "bigreactors redstone $Y_PORT outputEnergyAmount ActiveWhileBetween 0 100"
ctl wait 6
wire=$(rs_state $Y_WIRE)
echo "  energy $pct% between 0..100: wire $wire"
case "$wire" in *"power=15"*) ;; *) fail "the energy sensor is outside 0..100 at $pct%: $wire" ;; esac
say "bigreactors redstone $Y_PORT outputEnergyAmount ActiveWhileAbove $((pct - 1))"
ctl wait 6
wire=$(rs_state $Y_WIRE)
echo "  energy $pct% above $((pct - 1)): wire $wire"
case "$wire" in *"power=15"*) ;; *) fail "the energy sensor does not read the buffer's percentage ($pct%): $wire" ;; esac
say "bigreactors redstone $Y_PORT outputEnergyAmount ActiveWhileAbove 100"
ctl wait 6
wire=$(rs_state $Y_WIRE)
echo "  energy above 100: wire $wire"
case "$wire" in *"power=0"*) ;; *) fail "the energy percentage is above 100: $wire" ;; esac

echo "== Y3: the control-rod input sensor drives the reactor's insertion =="
say "bigreactors redstone $Y_PORT2 inputSetControlRod SetFromSignal 50 10"
place $Y_SIGNAL2 minecraft:redstone_block
ctl wait 8
line=$(status $Y_CTRL)
echo "  SetFromSignal, signal: $line"
[ "$(insertion_of "$line")" = 50 ] || fail "the signal did not set insertion 50: $line"
end "setblock $Y_SIGNAL2 minecraft:air" >/dev/null
ctl wait 8
line=$(status $Y_CTRL)
echo "  SetFromSignal, no signal: $line"
[ "$(insertion_of "$line")" = 10 ] || fail "no signal did not set insertion 10: $line"
say "bigreactors redstone $Y_PORT2 inputSetControlRod SetFromSignalLevel 0"
place $Y_SIGNAL2 minecraft:redstone_block
ctl wait 8
line=$(status $Y_CTRL)
echo "  SetFromSignalLevel at 15: $line"
[ "$(insertion_of "$line")" = 100 ] || fail "level 15 did not set 100%: $line"
end "setblock $Y_SIGNAL2 minecraft:air" >/dev/null
ctl wait 8
line=$(status $Y_CTRL)
echo "  SetFromSignalLevel at 0: $line"
[ "$(insertion_of "$line")" = 0 ] || fail "level 0 did not set 0%: $line"
say "bigreactors redstone $Y_PORT2 inputSetControlRod AugmentOnPulse 20"
place $Y_SIGNAL2 minecraft:redstone_block
ctl wait 8
line=$(status $Y_CTRL)
echo "  augment, rising edge: $line"
[ "$(insertion_of "$line")" = 20 ] || fail "the rising edge did not augment 0 by 20: $line"
end "setblock $Y_SIGNAL2 minecraft:air" >/dev/null
ctl wait 8
line=$(status $Y_CTRL)
echo "  augment, falling edge (no change): $line"
[ "$(insertion_of "$line")" = 20 ] || fail "the falling edge ran the pulse action: $line"
say "bigreactors redstone $Y_PORT2 inputSetControlRod ReduceOnPulse 20"
place $Y_SIGNAL2 minecraft:redstone_block
ctl wait 8
line=$(status $Y_CTRL)
echo "  reduce, rising edge: $line"
[ "$(insertion_of "$line")" = 0 ] || fail "the rising edge did not reduce 20 by 20: $line"
end "setblock $Y_SIGNAL2 minecraft:air" >/dev/null

echo "== Y4: the on/off input sensor acts on the reactor's master =="
ctl command "clear @s" >/dev/null
click_from "$((YX0 + 3)).5" $YY0 "$((YZ0 + 0)).5" $Y_CTRL east
line=$(status $Y_CTRL)
[ "$(active_of "$line")" = false ] || fail "the reactor did not switch off: $line"
say "bigreactors redstone $Y_PORT2 inputActive SetFromSignal 0"
place $Y_SIGNAL2 minecraft:redstone_block
ctl wait 8
line=$(status $Y_CTRL)
echo "  after the redstone block: $line"
[ "$(active_of "$line")" = true ] || fail "the input sensor did not switch the reactor on: $line"
end "setblock $Y_SIGNAL2 minecraft:air" >/dev/null
ctl wait 8
line=$(status $Y_CTRL)
echo "  after removing it: $line"
[ "$(active_of "$line")" = false ] || fail "the input sensor did not switch the reactor off: $line"

echo "== Y5: the waste output sensor and the eject pulse in manual mode =="
waste_mode_of() { sed -nE 's/.* waste ejection (automatic|manual).*/\1/p' <<<"$1"; }
cyanite_of() { local k; k=$(sed -nE 's/.*out bigreactors:cyanite_ingot x([0-9]+).*/\1/p' <<<"$1"); echo "${k:-0}"; }
say "bigreactors waste $Y_CTRL manual"
ctl wait 6
line=$(status $Y_CTRL)
echo "  waste mode: $line"
[ "$(waste_mode_of "$line")" = manual ] || fail "the waste ejection mode is not manual: $line"
say "bigreactors insertion $Y_CTRL 100"
ctl wait 6
end "data merge block $Y_CTRL {waste:3000}" >/dev/null
ctl wait 6
line=$(status $Y_CTRL)
echo "  seeded: $line"
[ "$(waste_of "$line")" = 3000 ] || fail "the waste tank is not the seeded 3000 mB: $line"
say "bigreactors redstone $Y_PORT outputWasteAmount ActiveWhileAbove 2500"
ctl wait 6
wire=$(rs_state $Y_WIRE)
echo "  waste 3000 above 2500: wire $wire"
case "$wire" in *"power=15"*) ;; *) fail "the waste sensor does not read the tank's 3000 mB: $wire" ;; esac
pline=$(status $Y_ACCESS)
k0=$(cyanite_of "$pline")
ctl wait 60
line=$(status $Y_CTRL); pline=$(status $Y_ACCESS)
echo "  manual mode, no pulse: $line; access port: $pline"
[ "$(waste_of "$line")" = 3000 ] || fail "manual mode ejected without a pulse: $line"
[ "$(cyanite_of "$pline")" = "$k0" ] || fail "manual mode moved cyanite without a pulse: $pline"
say "bigreactors redstone $Y_PORT2 inputEjectWaste PerformOnPulse 0"
place $Y_SIGNAL2 minecraft:redstone_block
ctl wait 8
line=$(status $Y_CTRL); pline=$(status $Y_ACCESS)
k1=$(cyanite_of "$pline")
echo "  after the pulse: $line; access port: $pline"
[ "$k1" -gt "$k0" ] || fail "the eject pulse put no cyanite in the port ($k0 -> $k1): $pline"
[ $((3000 - $(waste_of "$line"))) -eq $((1000 * (k1 - k0))) ] \
    || fail "the tank fell $((3000 - $(waste_of "$line"))) mB for $((k1 - k0)) ingots: $line"
wire=$(rs_state $Y_WIRE)
echo "  waste below 2500 after the ejection: wire $wire"
case "$wire" in *"power=0"*) ;; *) fail "the waste sensor still reads above 2500 after the ejection: $wire" ;; esac
end "setblock $Y_SIGNAL2 minecraft:air" >/dev/null
ctl wait 40
pline=$(status $Y_ACCESS)
k2=$(cyanite_of "$pline")
echo "  no pulse, manual mode: access port $pline"
[ "$k2" = "$k1" ] || fail "a cyanite ingot was ejected without a pulse in manual mode ($k1 -> $k2): $pline"
say "bigreactors waste $Y_CTRL automatic"
ctl wait 10
end "data merge block $Y_CTRL {waste:3000}" >/dev/null
ctl wait 20
line=$(status $Y_CTRL); pline=$(status $Y_ACCESS)
k3=$(cyanite_of "$pline")
echo "  automatic, seeded again: $line; access port: $pline"
[ "$(waste_of "$line")" -lt 1000 ] || fail "automatic ejection did not drain the tank: $line"
[ "$k3" -gt "$k2" ] || fail "automatic ejection did not move cyanite into the port ($k2 -> $k3): $pline"

echo "== Y6: the reinforced reactor's redstone port is its own variant's part =="
Y6X0=$((YX0 + 8))
Y6_CTRL="$((Y6X0 + 2)) $YY0 $YZ0"
Y6_PORT="$Y6X0 $YY0 $YZ0"
Y6_COMP="$((Y6X0 - 1)) $YY0 $YZ0"
Y6_WIRE="$((Y6X0 - 2)) $YY0 $YZ0"
for y in $(seq "$YY0" $((YY0 + 2))); do
    fill_box "$Y6X0" "$y" "$YZ0" "$((Y6X0 + 2))" "$y" "$((YZ0 + 2))" bigreactors:reinforced_reactorcasing
done
place "$((Y6X0 + 1))" $((YY0 + 1)) "$((YZ0 + 1))" bigreactors:reinforced_reactorfuelrod
place "$((Y6X0 + 1))" $((YY0 + 2)) "$((YZ0 + 1))" bigreactors:reinforced_reactorcontrolrod
place $Y6_CTRL bigreactors:reinforced_reactorcontroller
place $Y6_PORT bigreactors:reinforced_reactorredstoneport
end "setblock $Y6_COMP minecraft:comparator[facing=east,mode=compare,powered=false]" >/dev/null
end "setblock $Y6_WIRE minecraft:redstone_wire" >/dev/null
ctl wait 8
line=$(status $Y6_CTRL)
echo "  $line"
case "$line" in
    *"formed 3x3x3"*"variant reinforced"*) ;;
    *) fail "the reinforced redstone-port reactor did not form: $line" ;;
esac
say "bigreactors redstone $Y6_PORT outputCasingTemperature ActiveWhileAbove 0"
ctl wait 8
wire=$(rs_state $Y6_WIRE)
echo "  reinforced port at ambient heat above 0: wire $wire"
case "$wire" in *"power=15"*) ;; *) fail "the reinforced port drives no wire: $wire" ;; esac
say "bigreactors redstone $Y6_PORT outputCasingTemperature ActiveWhileAbove 100000"
ctl wait 6
wire=$(rs_state $Y6_WIRE)
echo "  reinforced port above 100000: wire $wire"
case "$wire" in *"power=0"*) ;; *) fail "the reinforced port still drives the wire: $wire" ;; esac
place $Y6_PORT bigreactors:basic_reactorredstoneport
ctl wait 6
line=$(status $Y6_CTRL)
echo "  basic port in a reinforced shell: $line"
case "$line" in
    *"not formed"*) ;;
    *) fail "a wrong-variant redstone port was accepted: $line" ;;
esac
place $Y6_PORT bigreactors:reinforced_reactorredstoneport
ctl wait 6
line=$(status $Y6_CTRL)
case "$line" in
    *"formed 3x3x3"*) ;;
    *) fail "the reinforced reactor did not form again: $line" ;;
esac
echo "  the reinforced port restored the shell"

echo "== Y7: a passive reactor's coolant and vapor outputs read 0 whatever the tank holds =="
line=$(status $Y6_CTRL)
echo "  passive: $line"
case "$line" in
    *" mode passive"*) ;;
    *) fail "the reinforced redstone-port reactor is not passive: $line" ;;
esac
# The reinforced variant's fluid tank is real (200,000 mB): fill it through a
# fluid port, remove the port, and the reactor is passive with fluid still in
# the tank. Seed that reachable state directly, as Y5 seeds waste.
end "data merge block $Y6_CTRL {liquid:4000, gas:2000}" >/dev/null
ctl wait 6
line=$(status $Y6_CTRL)
echo "  seeded tanks: $line"
y7_water=$(sed -nE 's/.* water ([0-9]+), steam.*/\1/p' <<<"$line")
y7_steam=$(sed -nE 's/.* steam ([0-9]+), mode.*/\1/p' <<<"$line")
[ "$y7_water" = 4000 ] || fail "the liquid tank is not the seeded 4000 mB: $line"
[ "$y7_steam" = 2000 ] || fail "the gas tank is not the seeded 2000 mB: $line"
say "bigreactors redstone $Y6_PORT outputCoolantAmount ActiveWhileBetween 0 0"
ctl wait 6
wire=$(rs_state $Y6_WIRE)
echo "  coolant 0 between 0..0 with 4000 mB in the tank: wire $wire"
case "$wire" in *"power=15"*) ;; *) fail "the passive coolant sensor does not read 0: $wire" ;; esac
say "bigreactors redstone $Y6_PORT outputCoolantAmount ActiveWhileAbove 1000"
ctl wait 6
wire=$(rs_state $Y6_WIRE)
echo "  coolant above 1000 with 4000 mB in the tank: wire $wire"
case "$wire" in *"power=0"*) ;; *) fail "the passive coolant sensor read the tank: $wire" ;; esac
say "bigreactors redstone $Y6_PORT outputVaporAmount ActiveWhileBetween 0 0"
ctl wait 6
wire=$(rs_state $Y6_WIRE)
echo "  vapor 0 between 0..0 with 2000 mB in the tank: wire $wire"
case "$wire" in *"power=15"*) ;; *) fail "the passive vapor sensor does not read 0: $wire" ;; esac
say "bigreactors redstone $Y6_PORT outputVaporAmount ActiveWhileAbove 1000"
ctl wait 6
wire=$(rs_state $Y6_WIRE)
echo "  vapor above 1000 with 2000 mB in the tank: wire $wire"
case "$wire" in *"power=0"*) ;; *) fail "the passive vapor sensor read the tank: $wire" ;; esac
say "bigreactors redstone $Y6_PORT outputCasingTemperature ActiveWhileAbove 0"
ctl wait 6
wire=$(rs_state $Y6_WIRE)
echo "  control, casing temperature above 0: wire $wire"
case "$wire" in *"power=15"*) ;; *) fail "the port stopped driving its wire: $wire" ;; esac
if [ "${SELFTEST:-}" = coolant-passive ]; then
    echo "  SELFTEST: expecting the coolant sensor to read the tank's 4000 (selftest: must fail)"
    say "bigreactors redstone $Y6_PORT outputCoolantAmount ActiveWhileAbove 1000"
    ctl wait 6
    wire=$(rs_state $Y6_WIRE)
    case "$wire" in
        *"power=15"*) ;;
        *) fail "SELFTEST: the coolant sensor stayed passive ($wire), as it must (selftest: must fail)" ;;
    esac
fi

echo "== Z: the creative water generator fills the reactor's coolant tank =="
# The reinforced Y6 reactor (redstone port, no fluid port, so passive) gets
# the carried creative water generator in one shell cell. Upstream
# ReactorCreativeWaterGenerator.onMultiblockServerTick runs after the reactor
# logic and fills 1,000 mB a tick into the coolant tank while the machine is
# active; this port applies the same fill in either operational mode (recorded
# deviation: upstream's input fluid handler exists only in active mode).
# SELFTEST=creativewater flips the 0..0 coolant band (it must fail).
Z_GENERATOR="$((Y6X0 + 2)) $((YY0 + 1)) $((YZ0 + 1))"
place $Z_GENERATOR bigreactors:reinforced_reactorcreativewatergenerator
ctl wait 6
line=$(status $Y6_CTRL)
echo "  with the creative water generator: $line"
case "$line" in
    *"formed 3x3x3"*" variant reinforced"*) ;;
    *) fail "the reinforced reactor did not form with the creative water generator: $line" ;;
esac
[ "$(active_of "$line")" = false ] || fail "the generator reactor starts active: $line"
end "data merge block $Y6_CTRL {liquid:0, gas:0}" >/dev/null
ctl wait 4
line0=$(status $Y6_CTRL)
echo "  off, empty tank: $line0"
z_w0=$(sed -nE 's/.* water ([0-9]+), steam.*/\1/p' <<<"$line0")
z_s0=$(sed -nE 's/.* steam ([0-9]+), mode.*/\1/p' <<<"$line0")
[ "${z_w0:-1}" = 0 ] || fail "the cleared tank is not empty: $line0"
ctl wait 20
line1=$(status $Y6_CTRL)
echo "  off, 20 ticks later: $line1"
z_w1=$(sed -nE 's/.* water ([0-9]+), steam.*/\1/p' <<<"$line1")
[ "${z_w1:-1}" = 0 ] || fail "an off reactor was filled by the generator: $line1"
click_from "$((Y6X0 + 3)).5" $YY0 "$((YZ0 + 0)).5" $Y6_CTRL east
line2=$(status $Y6_CTRL)
echo "  on: $line2"
[ "$(active_of "$line2")" = true ] || fail "the generator reactor did not switch on: $line2"
case "$line2" in *" mode passive"*) ;; *) fail "the generator reactor is not passive: $line2" ;; esac
z_w2=$(sed -nE 's/.* water ([0-9]+), steam.*/\1/p' <<<"$line2")
z_s2=$(sed -nE 's/.* steam ([0-9]+), mode.*/\1/p' <<<"$line2")
# The 3x3x3 tank is 27 parts x 1000 = 27,000 mB and fills in 27 ticks, faster than
# the status round trip (measured 66 ticks in run 50451595558 where the first
# post-switch read was already at capacity), so the rise is asserted against the
# measured off zero and the capacity is asserted after another 20 ticks.
[ "${z_w2:-0}" -gt "${z_w1:-0}" ] || fail "the water tank did not rise ($z_w1 -> $z_w2): $line2"
[ "${z_s2:-0}" = "${z_s0:-0}" ] || fail "the steam tank moved in a passive reactor ($z_s0 -> $z_s2): $line2"
ctl wait 20
line3=$(status $Y6_CTRL)
echo "  on, 20 ticks later: $line3"
z_w3=$(sed -nE 's/.* water ([0-9]+), steam.*/\1/p' <<<"$line3")
z_s3=$(sed -nE 's/.* steam ([0-9]+), mode.*/\1/p' <<<"$line3")
[ "${z_w3:-0}" = 27000 ] || fail "the tank did not reach its 27000 mB capacity (27 parts x 1000): $line3"
[ "${z_s3:-0}" = "${z_s0:-0}" ] || fail "the steam tank moved in a passive reactor ($z_s0 -> $z_s3): $line3"
say "bigreactors redstone $Y6_PORT outputCoolantAmount ActiveWhileBetween 0 0"
ctl wait 6
wire=$(rs_state $Y6_WIRE)
echo "  coolant 0 between 0..0 with $z_w3 mB in the tank: wire $wire"
if [ "${SELFTEST:-}" = creativewater ]; then
    echo "  SELFTEST: expecting the coolant band to be dark (selftest: must fail)"
    case "$wire" in *"power=0"*) ;; *) fail "SELFTEST: the coolant sensor drove the wire ($wire), as it must (selftest: must fail)" ;; esac
else
    case "$wire" in *"power=15"*) ;; *) fail "the passive coolant sensor does not read 0: $wire" ;; esac
fi
mkdir -p "$SHOT_DIR"
ctl screenshot "$SHOT_DIR/creativewater.png" >/dev/null 2>&1 \
    || fail "the screenshot failed (offscreen renderer): $SHOT_DIR/creativewater.png"
echo "  shot: $SHOT_DIR/creativewater.png (the reinforced reactor's east face with the creative water generator in it)"

echo "== AA: the fluid access port - fuel fluid in, waste fluid out =="
# The jar's reinforced_reactorfluidaccessport is ReactorPartType.FluidAccessPort
# (Content.java:282): its input face exposes the fuel tank, its output face the
# waste tank (ReactorFluidAccessPortEntity.getFluidHandler). It is a fuel
# source for the reactor (ReactantHelper.refuelFluid: 1 mB of fluid fuel = 1 mB
# of fuel) and receives the reactor's waste. The jar carries no basic one and
# no yellorium bucket, so the fuel tank is seeded with the /data command (as Y5
# seeds waste) and the port's own status line reports both tanks.
AA_X0=120; AA_Y0=101; AA_Z0=-22
AA_CTRL="$((AA_X0 + 2)) $((AA_Y0 + 1)) $((AA_Z0 + 1))"
AA_PORT="$AA_X0 $((AA_Y0 + 1)) $((AA_Z0 + 1))"
AA_SOLID="$((AA_X0 + 1)) $((AA_Y0 + 1)) $((AA_Z0 + 2))"
AA_ROD="$((AA_X0 + 1)) $((AA_Y0 + 1)) $((AA_Z0 + 1))"
AA_CTRLROD="$((AA_X0 + 1)) $((AA_Y0 + 2)) $((AA_Z0 + 1))"
AA_INJECTOR="$((AA_X0 - 1)) $((AA_Y0 + 1)) $((AA_Z0 + 1))"
aa_fuel_of() { sed -nE 's/.* fuel ([^,]+), waste.*/\1/p' <<<"$1"; }
aa_waste_of() { sed -nE 's/.* waste ([^,]+), t=.*/\1/p' <<<"$1"; }
for y in "$AA_Y0" $((AA_Y0 + 1)) $((AA_Y0 + 2)); do
    fill_box "$AA_X0" "$y" "$AA_Z0" "$((AA_X0 + 2))" "$y" "$((AA_Z0 + 2))" bigreactors:reinforced_reactorcasing
done
place $AA_CTRL bigreactors:reinforced_reactorcontroller
place $AA_PORT bigreactors:reinforced_reactorfluidaccessport
place $AA_SOLID bigreactors:reinforced_reactorsolidaccessport
place $AA_ROD bigreactors:reinforced_reactorfuelrod
place $AA_CTRLROD bigreactors:reinforced_reactorcontrolrod
ctl wait 6
line=$(status $AA_CTRL)
echo "  the reactor with a fluid access port: $line"
case "$line" in
    *"formed 3x3x3"*" variant reinforced"*) ;;
    *) fail "the reinforced reactor did not form with the fluid access port: $line" ;;
esac
line=$(status $AA_PORT)
echo "  the port: $line"
[ "$(direction_of "$line")" = input ] || fail "a fresh access port is not input: $line"
[ "$(aa_fuel_of "$line")" = empty ] || fail "a fresh access port holds fuel: $line"
[ "$(aa_waste_of "$line")" = empty ] || fail "a fresh access port holds waste: $line"

# Control: water is not a fuel fluid, so the bucket stays full and both tanks stay empty.
# The click is not routed through click_from: a refused fluid interaction is not a
# consumed right-click, so only the ctl call itself must succeed.
ctl command "clear @s" >/dev/null
ctl give minecraft:water_bucket 1 >/dev/null
ctl wait 3
end "tp @s 119.5 $AA_Y0 -21.5" >/dev/null
ctl wait 5
ctl look-at-block $AA_PORT west >/dev/null 2>&1 || true
ctl interact $AA_PORT west >/dev/null || true
ctl wait 5
line=$(status $AA_PORT)
echo "  after a water bucket: $line"
[ "$(aa_fuel_of "$line")" = empty ] || fail "the port took water as fuel: $line"
[ "$(inventory_count minecraft:water_bucket)" = 1 ] || fail "the water bucket was emptied by the access port"

# Fuel in: seed the port's fuel tank, the reactor takes it 1:1. The seeded
# value itself cannot be read back through the command round trip (the master
# pulls it within a tick or two, ~66 ticks before a status reply arrives): the
# reactor's own fuel field is the readout, and the port's tank is asserted on
# the waste side, where nothing pulls it.
end "data merge block $AA_PORT {invin:{fluid:\"bigreactors:yellorium\",amount:1000}}" >/dev/null
ctl wait 10
line=$(status $AA_CTRL)
echo "  after the pull: $line"
aa_fuel=$(fuel_of "$line")
aa_port_fuel=$(aa_fuel_of "$(status $AA_PORT)")
if [ "${SELFTEST:-}" = accessport ]; then
    echo "  SELFTEST: expecting the port to still hold its 1000 mB (selftest: must fail)"
    [ "$aa_port_fuel" = "bigreactors:yellorium 1000 mB" ] \
        || fail "SELFTEST: the reactor pulled the port's fuel (port now '$aa_port_fuel', reactor fuel $aa_fuel), as it must (selftest: must fail)"
else
    [ "$aa_fuel" = 1000 ] || fail "the reactor did not take the port's 1000 mB of fuel: $line"
    [ "$aa_port_fuel" = empty ] || fail "the port still holds fuel after the pull: $aa_port_fuel"
fi

# Waste out: seed the reactor's waste tank, switch the port to output and it
# receives the waste; then an adjacent fluid tank takes it through the output face.
ctl command "clear @s" >/dev/null
ctl wait 3
click_from 119.5 $AA_Y0 -21.5 $AA_PORT west
line=$(status $AA_PORT)
echo "  toggled: $line"
[ "$(direction_of "$line")" = output ] || fail "the access port did not switch to output: $line"
end "data merge block $AA_CTRL {waste:3000}" >/dev/null
ctl wait 10
line=$(status $AA_PORT)
echo "  after the ejection: $line"
aa_port_waste=$(aa_waste_of "$line")
[ "$aa_port_waste" = "bigreactors:cyanite 3000 mB" ] \
    || fail "the port did not receive the reactor's 3000 mB of waste: $line"
line=$(status $AA_CTRL)
echo "  the reactor after the ejection: $line"
[ "$(waste_of "$line")" = 0 ] || fail "the reactor kept its waste after the ejection: $line"
place $AA_INJECTOR bigreactors:fluidizerfluidinjector
ctl wait 10
line=$(status $AA_INJECTOR)
echo "  the injector: $line"
case "$line" in
    *"bigreactors:cyanite 3000 mB"*) ;;
    *) fail "the access port's output face did not push its waste: $line" ;;
esac
line=$(status $AA_PORT)
echo "  the port after the push: $line"
[ "$(aa_waste_of "$line")" = empty ] || fail "the port still holds waste after the push: $line"

echo "== AB: the mod's fluid blocks and buckets - place, collect, control =="
# The jar's ten world fluids (Content.Fluids): each has a fluid block and a
# filled bucket. The pin derives the block's id from the fluid
# (FluidLook::world_block in horizon-mod-package), so the readback is
# bigreactors:yellorium - the jar calls its block yellorium_fluid.
AB_X0=132; AB_Z0=-22
# Empty the arena's western half above the floor first: earlier phases' machines
# stand here, and a teleport into one blocks the aim (run 50844978105: a casing at
# 138,102,-6 was "in the way"). Nothing after this phase reads them.
end "fill 130 101 -24 152 112 -2 minecraft:air" >/dev/null
ctl wait 4
# A clean stone face and air above it, whatever an earlier phase left here.
place $AB_X0 100 $AB_Z0 minecraft:stone
end "setblock $AB_X0 101 $AB_Z0 minecraft:air" >/dev/null
ctl wait 2
# Control: an empty bucket on stone places nothing and the stone stays.
ctl command "clear @s" >/dev/null
ctl give minecraft:bucket 1 >/dev/null
ctl wait 5
echo "  inventory after give: $(ctl inventory | jq -c '.counts')"
ctl select minecraft:bucket || fail "the empty bucket is not in the hotbar"
ctl wait 2
end "tp @s $((AB_X0)).5 101 $((AB_Z0 - 1)).5" >/dev/null
ctl wait 5
ctl look-at-block $AB_X0 100 $AB_Z0 up >/dev/null 2>&1 || true
ctl interact $AB_X0 100 $AB_Z0 up >/dev/null 2>&1 || true
ctl wait 4
[ "$(block_name $AB_X0 101 $AB_Z0)" = minecraft:air ] \
    || fail "an empty bucket on stone placed $(block_name $AB_X0 101 $AB_Z0)"
[ "$(block_name $AB_X0 100 $AB_Z0)" = minecraft:stone ] || fail "the stone under the empty bucket changed"
# A filled bucket places its fluid on a stone face. A two-block pillar keeps the
# placed fluid above the eye, so the collecting air click crosses it while the
# block pick finds nothing solid within reach behind it.
place $AB_X0 101 $AB_Z0 minecraft:stone
end "setblock $AB_X0 102 $AB_Z0 minecraft:air" >/dev/null
ctl wait 2
ctl command "clear @s" >/dev/null
ctl give bigreactors:yellorium_bucket 1 >/dev/null || fail "give bigreactors:yellorium_bucket failed"
ctl wait 5
ctl select bigreactors:yellorium_bucket || fail "the yellorium bucket is not in the hotbar"
ctl wait 2
[ "$(inventory_count bigreactors:yellorium_bucket)" -ge 1 ] || fail "the yellorium bucket is not in the inventory"
ctl look-at-block $AB_X0 101 $AB_Z0 up >/dev/null 2>&1 || true
ctl interact $AB_X0 101 $AB_Z0 up >/dev/null || fail "the stone did not take the bucket click"
ctl wait 2
placed=$(block_name $AB_X0 102 $AB_Z0)
echo "  the yellorium bucket placed: $placed"
if [ "${SELFTEST:-}" = fluids ]; then
    echo "  SELFTEST: expecting air after placing the bucket (selftest: must fail)"
    [ "$placed" = minecraft:air ] || fail "SELFTEST: the bucket placed $placed, as it must (selftest: must fail)"
else
    [ "$placed" = bigreactors:yellorium ] || fail "the bucket did not place bigreactors:yellorium, got $placed"
fi
# The frame, in the same leg: the tinted fluid surface in front of the camera.
mkdir -p "$SHOT_DIR"
ctl look-at $AB_X0.5 102.5 $AB_Z0.5 >/dev/null 2>&1 || true
ctl screenshot "$SHOT_DIR/fluids.png" >/dev/null 2>&1 \
    || fail "the screenshot failed (offscreen renderer): $SHOT_DIR/fluids.png"
echo "  shot: $SHOT_DIR/fluids.png (the placed yellorium fluid on the pillar)"
# An empty bucket collects the source back: an air click whose ray crosses it.
ctl command "clear @s" >/dev/null
ctl give minecraft:bucket 1 >/dev/null
ctl wait 5
ctl select minecraft:bucket || fail "the empty bucket is not in the hotbar"
ctl wait 2
ctl look-at $AB_X0.5 102.5 $AB_Z0.5 >/dev/null 2>&1 || true
ctl wait 2
ctl use-item || fail "the fluid did not take the bucket click"
ctl wait 4
echo "  after the pickup click: $(ctl block $AB_X0 102 $AB_Z0)"
[ "$(inventory_count bigreactors:yellorium_bucket)" -ge 1 ] || fail "the pickup did not make a yellorium bucket"
# The whole family: every one of the ten buckets places its own fluid block.
# A one-block pillar each, as the round trip's: the top face is above the floor,
# so the aim ray never grazes the floor block in front of it.
i=0
for f in yellorium cyanite blutonium magentite verderium rossinite cryomisi tangerium redfrigium steam; do
    fx=$((AB_X0 + 2 * i)); fz=-4
    place $fx 101 $fz minecraft:stone
    end "setblock $fx 102 $fz minecraft:air" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl give "bigreactors:${f}_bucket" 1 >/dev/null || fail "give bigreactors:${f}_bucket failed"
    ctl wait 5
    ctl select "bigreactors:${f}_bucket" || fail "the ${f} bucket is not in the hotbar"
    ctl wait 2
    end "tp @s $fx.5 101 $((fz - 1)).5" >/dev/null
    ctl wait 3
    if ! reply=$(ctl interact $fx 101 $fz up); then
        echo "  interact at $fx 101 $fz: $reply"
        fail "the stone did not take the ${f} bucket click"
    fi
    ctl wait 2
    got=$(block_name $fx 102 $fz)
    echo "  $f bucket -> $got"
    [ "$got" = "bigreactors:$f" ] || fail "the ${f} bucket placed '$got'"
    i=$((i + 1))
done

echo "== AC: the yellorite ore blocks - drops parsed, stone control =="
# The jar's yellorite_ore and deepslate_yellorite_ore loot tables are
# alternatives[silk_touch -> the block, otherwise raw_yellorium with fortune
# ore_drops + explosion_decay]; both are DropExperienceBlock-strength blocks
# (hardness/resistance 3.0, 0 xp) and the jar tags both needs_iron_tool.
# Broken in survival with an iron pickaxe each must drop raw yellorium; the
# stone control drops cobblestone (26.3's stone table - the brief said
# minecraft:stone, the artefact drops cobblestone without silk touch) and no
# raw yellorium, so the ore assertion cannot pass vacuously.
AC_Z=-22
AC_ORE_X=136
AC_DEEP_X=138
AC_STONE_X=140
for entry in "$AC_ORE_X bigreactors:yellorite_ore" "$AC_DEEP_X bigreactors:deepslate_yellorite_ore" "$AC_STONE_X minecraft:stone"; do
    x=${entry%% *}
    id=${entry#* }
    if [ "$id" = minecraft:stone ]; then
        place "$x" 101 "$AC_Z" "$id"
    else
        ctl command "clear @s" >/dev/null
        ctl give "$id" 1 >/dev/null || fail "give $id failed"
        ctl wait 3
        [ "$(inventory_count "$id")" -ge 1 ] || fail "$id is not in the inventory after give"
        place "$x" 101 "$AC_Z" "$id"
    fi
done
echo "  read back: $(block_name $AC_ORE_X 101 $AC_Z), $(block_name $AC_DEEP_X 101 $AC_Z), $(block_name $AC_STONE_X 101 $AC_Z)"
end "tp @s ${AC_DEEP_X}.5 101 $((AC_Z + 3)).5" >/dev/null
ctl wait 6
ctl look-at $AC_DEEP_X 101 $AC_Z >/dev/null 2>&1 || true
mkdir -p "$SHOT_DIR"
ctl screenshot "$SHOT_DIR/ores.png" >/dev/null 2>&1 \
    || fail "the screenshot failed (offscreen renderer): $SHOT_DIR/ores.png"
echo "  shot: $SHOT_DIR/ores.png (the two ore blocks and the stone control on the arena floor)"

ctl command "gamemode survival @s" >/dev/null
ctl command "clear @s" >/dev/null
ctl give minecraft:iron_pickaxe 1 >/dev/null
ctl wait 4
ctl select minecraft:iron_pickaxe >/dev/null
ctl wait 2
break_one() { # X LABEL
    end "tp @s ${1}.5 101 $((AC_Z + 2)).5" >/dev/null
    ctl wait 6
    ctl look-at-block "$1" 101 "$AC_Z" >/dev/null 2>&1 || true
    reply=$(ctl break "$1" 101 "$AC_Z") || fail "cannot break the $2: $reply"
    echo "  $2: $reply"
}
break_one $AC_STONE_X minecraft:stone
[ "$(jq -r '.drops["minecraft:cobblestone"] // 0' <<<"$reply")" -ge 1 ] \
    || fail "the stone control dropped no cobblestone: $reply"
[ "$(jq -r '.drops["bigreactors:raw_yellorium"] // 0' <<<"$reply")" -eq 0 ] \
    || fail "the stone control dropped raw yellorium: $reply"
ore_drops() { # X LABEL
    break_one "$1" "$2"
    got=$(jq -r '.drops["bigreactors:raw_yellorium"] // 0' <<<"$reply")
    if [ "${SELFTEST:-}" = ore ]; then
        echo "  SELFTEST: expecting no raw yellorium from $2 (selftest: must fail)"
        [ "$got" -eq 0 ] || fail "SELFTEST: the $2 dropped $got raw yellorium, as it must (selftest: must fail)"
    else
        [ "$got" -ge 1 ] || fail "the $2 dropped no raw yellorium: $reply"
    fi
}
ore_drops $AC_ORE_X bigreactors:yellorite_ore
ore_drops $AC_DEEP_X bigreactors:deepslate_yellorite_ore
ctl command "gamemode creative @s" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 3

echo "== AD: the anglesite and benitoite ore blocks - drops parsed, stone control =="
# The jar's anglesite_ore and benitoite_ore loot tables are the yellorite
# shape: alternatives[silk_touch -> the block, otherwise the crystal with
# fortune ore_drops + explosion_decay]. Upstream registers them through the
# same ModOreBlock (3.0/3.0 strength, stone sound, requires tool) and the jar
# tags both needs_iron_tool. Broken in survival with an iron pickaxe each must
# drop its crystal; the second stone control drops cobblestone and no crystal.
AD_Z=-22
AD_ANG_X=144
AD_BEN_X=146
AD_STONE_X=148
for entry in "$AD_ANG_X bigreactors:anglesite_ore" "$AD_BEN_X bigreactors:benitoite_ore" "$AD_STONE_X minecraft:stone"; do
    x=${entry%% *}
    id=${entry#* }
    if [ "$id" = minecraft:stone ]; then
        place "$x" 101 "$AD_Z" "$id"
    else
        ctl command "clear @s" >/dev/null
        ctl give "$id" 1 >/dev/null || fail "give $id failed"
        ctl wait 3
        [ "$(inventory_count "$id")" -ge 1 ] || fail "$id is not in the inventory after give"
        place "$x" 101 "$AD_Z" "$id"
    fi
done
echo "  read back: $(block_name $AD_ANG_X 101 $AD_Z), $(block_name $AD_BEN_X 101 $AD_Z), $(block_name $AD_STONE_X 101 $AD_Z)"
end "tp @s ${AD_BEN_X}.5 101 $((AD_Z + 3)).5" >/dev/null
ctl wait 6
ctl look-at $AD_BEN_X 101 $AD_Z >/dev/null 2>&1 || true
mkdir -p "$SHOT_DIR"
ctl screenshot "$SHOT_DIR/ores2.png" >/dev/null 2>&1 \
    || fail "the screenshot failed (offscreen renderer): $SHOT_DIR/ores2.png"
echo "  shot: $SHOT_DIR/ores2.png (the anglesite and benitoite ores and the stone control on the arena floor)"

ctl command "gamemode survival @s" >/dev/null
ctl command "clear @s" >/dev/null
ctl give minecraft:iron_pickaxe 1 >/dev/null
ctl wait 4
ctl select minecraft:iron_pickaxe >/dev/null
ctl wait 2
break_one $AD_STONE_X minecraft:stone
[ "$(jq -r '.drops["minecraft:cobblestone"] // 0' <<<"$reply")" -ge 1 ] \
    || fail "the second stone control dropped no cobblestone: $reply"
[ "$(jq -r '.drops["bigreactors:anglesite_crystal"] // 0' <<<"$reply")" -eq 0 ] \
    || fail "the second stone control dropped an anglesite crystal: $reply"
[ "$(jq -r '.drops["bigreactors:benitoite_crystal"] // 0' <<<"$reply")" -eq 0 ] \
    || fail "the second stone control dropped a benitoite crystal: $reply"
ore2_drops() { # X LABEL CRYSTAL
    break_one "$1" "$2"
    got=$(jq -r --arg c "bigreactors:$3" '.drops[$c] // 0' <<<"$reply")
    if [ "${SELFTEST:-}" = ores2 ]; then
        echo "  SELFTEST: expecting no $3 from $2 (selftest: must fail)"
        [ "$got" -eq 0 ] || fail "SELFTEST: the $2 dropped $got $3, as it must (selftest: must fail)"
    else
        [ "$got" -ge 1 ] || fail "the $2 dropped no $3: $reply"
    fi
}
ore2_drops $AD_ANG_X bigreactors:anglesite_ore anglesite_crystal
ore2_drops $AD_BEN_X bigreactors:benitoite_ore benitoite_crystal
ctl command "gamemode creative @s" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 3

echo "== AE: ore worldgen - the carried features generate in fresh chunks =="
# The jar's four ore features (yellorite, deepslate yellorite, anglesite,
# benitoite) are carried as 26.3 configured and placed features, and its four
# bigreactors:oregen_* biome modifiers are rewritten to neoforge:add_features
# (the type the pin reads; upstream's OreBiomeModifier appends the placed
# feature to UNDERGROUND_ORES, which add_features does too). Each count below is
# a `fill ... replace <ore>` command's own success count, so it counts the ore
# blocks the generator wrote; a chunk with none answers "No blocks were filled".

ore_count() { # DIM X1 Y1 Z1 X2 Y2 Z2 BLOCK -> the fill's success count (0 when none)
    local dim=$1 x1=$2 y1=$3 z1=$4 x2=$5 y2=$6 z2=$7 block=$8 reply text n
    reply=$(ctl command "execute in $dim run fill $x1 $y1 $z1 $x2 $y2 $z2 minecraft:air replace $block")
    text=$(jq -r '.chat[]?' <<<"$reply")
    if grep -q 'Successfully filled' <<<"$text"; then
        n=$(grep -o 'Successfully filled [0-9]* block' <<<"$text" | head -1 | grep -o '[0-9]*')
        echo "${n:-0}"
    elif grep -q 'No blocks were filled' <<<"$text"; then
        echo 0
    else
        fail "the $dim fill for $block did not report: $reply"
    fi
}

ore_chunk() { # DIM CX CZ BLOCK Y1 Y2 -> the ore count in that chunk's column band
    local dim=$1 cx=$2 cz=$3 block=$4 y=$5 y2=$6 x1 z1 x2 z2 band_top total=0 n
    x1=$((cx * 16)); z1=$((cz * 16)); x2=$((x1 + 15)); z2=$((z1 + 15))
    while [ "$y" -le "$y2" ]; do
        band_top=$((y + 63))
        if [ "$band_top" -gt "$y2" ]; then band_top=$y2; fi
        n=$(ore_count "$dim" "$x1" "$y" "$z1" "$x2" "$band_top" "$z2" "$block")
        total=$((total + n))
        y=$((band_top + 1))
    done
    echo "$total"
}

wait_chunk() { # X Z -> wait until the chunk holding X,Z is loaded
    local i
    for i in $(seq 1 240); do
        if [ "$(ctl block "$1" 0 "$2" | jq -r '.loaded // false')" = true ]; then
            return 0
        fi
        ctl wait 5 >/dev/null
    done
    fail "the chunk at $1 $2 never loaded"
}

# The configured feature alone: on command, its blob replaces stone.
end "fill 96 140 -4 104 148 4 minecraft:stone" >/dev/null
ctl wait 2
reply=$(ctl command "execute in minecraft:the_end run place feature bigreactors:yellorite_ore 100 144 0")
echo "  place feature bigreactors:yellorite_ore: $(jq -r '.chat[0] // empty' <<<"$reply")"
probe=$(ore_count minecraft:the_end 92 136 -8 108 152 8 bigreactors:yellorite_ore)
echo "  the placed blob: $probe bigreactors:yellorite_ore in the stone cube"
[ "$probe" -ge 1 ] || fail "place feature bigreactors:yellorite_ore placed no ore: the carried configured feature does not decode or place"

# The overworld: yellorite (5 x 9 at absolute 0..32) and deepslate yellorite
# (3 x 9 at -64..-48) in a fresh chunk.
ctl command "execute in minecraft:overworld run tp @s 5000 150 5000" >/dev/null
wait_chunk 5000 5000
ow_x=312; ow_z=312
ow_yellorite=$(ore_chunk minecraft:overworld $ow_x $ow_z bigreactors:yellorite_ore -8 35)
ow_deepslate=$(ore_chunk minecraft:overworld $ow_x $ow_z bigreactors:deepslate_yellorite_ore -64 -45)
echo "  overworld chunk $ow_x,$ow_z: yellorite_ore $ow_yellorite, deepslate_yellorite_ore $ow_deepslate"
ctl look-at 5000 60 5000 >/dev/null 2>&1 || true
ctl wait 2
mkdir -p "$SHOT_DIR"
ctl screenshot "$SHOT_DIR/worldgen-overworld.png" >/dev/null 2>&1 \
    || fail "the screenshot failed (offscreen renderer): $SHOT_DIR/worldgen-overworld.png"
echo "  shot: $SHOT_DIR/worldgen-overworld.png (the generated overworld chunk the ores were counted in)"
if [ "${SELFTEST:-}" = worldgen ]; then
    echo "  SELFTEST: expecting no yellorite in the fresh overworld chunk (selftest: must fail)"
    [ "$ow_yellorite" -eq 0 ] || fail "SELFTEST: the chunk has $ow_yellorite yellorite ore, as it must (selftest: must fail)"
else
    [ "$ow_yellorite" -ge 1 ] || fail "no yellorite ore in the fresh overworld chunk: the placed feature or its biome modifier is not applied"
    [ "$ow_deepslate" -ge 1 ] || fail "no deepslate yellorite ore in the fresh overworld chunk"
fi

# The nether: benitoite (10 x 9 at 3..126) in a fresh chunk.
ctl command "execute in minecraft:the_nether run tp @s 8 64 8" >/dev/null
wait_chunk 8 8
nether_benitoite=$(ore_chunk minecraft:the_nether 0 0 bigreactors:benitoite_ore 0 127)
echo "  nether chunk 0,0: benitoite_ore $nether_benitoite"
ctl look-at 8 40 8 >/dev/null 2>&1 || true
ctl wait 2
ctl screenshot "$SHOT_DIR/worldgen-nether.png" >/dev/null 2>&1 \
    || fail "the screenshot failed (offscreen renderer): $SHOT_DIR/worldgen-nether.png"
echo "  shot: $SHOT_DIR/worldgen-nether.png (the generated nether chunk the benitoite was counted in)"
[ "$nether_benitoite" -ge 1 ] || fail "no benitoite ore in the fresh nether chunk: the placed feature or its biome modifier is not applied"

# The end island: anglesite (10 x 9 at 5..200) over four chunks, because a
# 5..200 origin only meets end stone near the island's own height.
ctl command "execute in minecraft:the_end run tp @s 8 90 8" >/dev/null
wait_chunk 8 8
end_anglesite=0
for corner in "0 0" "1 0" "0 1" "1 1"; do
    cx=${corner% *}; cz=${corner#* }
    n=$(ore_chunk minecraft:the_end $cx $cz bigreactors:anglesite_ore 0 127)
    end_anglesite=$((end_anglesite + n))
done
echo "  end island chunks 0..1 x 0..1: anglesite_ore $end_anglesite"
ctl look-at 8 50 8 >/dev/null 2>&1 || true
ctl wait 2
ctl screenshot "$SHOT_DIR/worldgen-end.png" >/dev/null 2>&1 \
    || fail "the screenshot failed (offscreen renderer): $SHOT_DIR/worldgen-end.png"
echo "  shot: $SHOT_DIR/worldgen-end.png (the end island chunks the anglesite was counted in)"
[ "$end_anglesite" -ge 1 ] || fail "no anglesite ore under the end island: the placed feature or its biome modifier is not applied"

echo "PASS: every carried block and item is give-able and place-able, an unknown id is refused, every carried shaped recipe and the two shapeless glass-to-casing recycles craft with their declared id and count and consume their ingredients (two wrong-ingredient controls stay empty), the four graphite cooking recipes produce graphite, every block drops itself, the 3x3x3 reactor forms and holds the upstream 126.8 FE/t and 0.028 mB/t with a working tap and a receive face, and a 3x3x3 energizer forms at 683212743470724 FE, refuses FE while off, charges from the reactor's tap when on, pushes its FE into the reactor through its output port, scales to 27x at 5x5x5, stops pushing when switched off, and keeps its readout across an unrelated break while a broken shell is re-proven, one energizer serves two adjacent reactors, and a tick that invalidates five machines runs only the budgeted four fresh scans while a status read outside a tick still scans, a tank with room for one ingot keeps the other three of a stack in the port, a machine rebuilt smaller leaves its detached old port inert while the new one still passes FE, a two-controller machine serves each port once a tick and none while off, a two-controller reactor simulates once at ~126.8 FE/t and ~0.028 mB/t read from both controllers, insertion 50 steadies at the predicted ~90.3 FE/t with halved burn, 100 stops fuel use while stored heat radiates, 0 reproduces 126.8 FE/t, and solid moderators in the crossed cells move a 5x3x5 from the predicted air-only ~145.8 FE/t to the predicted iron ~295.4 FE/t at the same fuel burn, and the reinforced variant forms a 3x3x3 holding 810000 FE (30000 x 27 x 1.0) and steadies at the predicted ~158.5 FE/t with the same heats and burn, reactor glass panels in basic and reinforced shells form at 27 parts with unchanged capacities (216000 and 810000 FE) and the unchanged steady rates, wrong-variant glass and interior glass are refused with their exact unformed readouts, charging ports in basic and reinforced shells form at 27 parts with unchanged capacities (216000 and 810000 FE), wrong-variant charging ports are refused and restore, a stone in a charging port takes no FE and ejects to the output slot, and in the harness game a battery gains exactly 250 FE/t from a basic port and 25,000 FE/t from a reinforced port and ejects full to the output slot at exactly its capacity, an energizer with a charging port in its shell forms at 683212743470724 FE with the port counted as a part, a wrong-machine charging port and an interior charging port are refused and restore, a stone in the energizer charging port takes no FE and ejects to the output slot, and in the harness game a battery in an off energizer reads exactly 0 FE while one active tick at the uncapped gate rate fills and ejects it at exactly 600000 FE as the energizer buffer falls by exactly 600000 FE, an energizer with a status display in its shell forms at 683212743470724 FE with status displays 1, a wrong-machine reactor part in its shell and a status display in its interior are refused and restore, and the display reads exactly 0/683212743470724 FE with active false before a charge and exactly the controller's frozen energy, capacity and active state after it, while the basic 3x3x3 in the same run still makes 126.8 FE/t, and a graphite storage block gives, places and drops itself, crafts from 9 graphite ingots and unpacks to 9, and a coal block smelts and blasts into one in a furnace and a blast furnace with its ingredients consumed, and a cyanite storage block gives, places and drops itself, crafts from 9 cyanite ingots and unpacks to 9 with its ingredients consumed, and a yellorium storage block gives, places and drops itself, crafts from 9 yellorium ingots and unpacks to 9 with its ingredients consumed, and raw yellorium gives, stores nine-to-one in a raw yellorium block that gives, places and drops itself, and smelts and blasts into one yellorium ingot with its input consumed, and a blutonium storage pair gives, places and drops itself, crafts from 9 blutonium ingots and unpacks to 9 with its ingredients consumed, and a magentite storage pair gives, places and drops itself, crafts from 9 magentite ingots and unpacks to 9 with its ingredients consumed, and the ludicrite, ridiculite, inanite and insanite storage pairs each give, place and drop themselves with no crafting recipes carried (the jar has none for these metals), and anglesite and benitoite crystals and the energy core give and read back, and the energy core and energizer cell shaped recipes craft with their declared ids and counts consuming their ingredients (the energizer cell recipe the jar carries against the previously recipe-less cell block), and a tall reinforced reactor with no access port burns past 2000 mB of waste with the tank intact and frozen exact at insertion 100, then ejects exactly 1000 mB per cyanite ingot into the restored port output slot and resumes burning 1:1 with a rising FE buffer, and a 3x7x3 reprocessor forms with one of each part, refuses a single waste ingot, then turns 2 cyanite ingots and 1000 mB of water into one blutonium ingot for exactly 1000 FE, and a 5x5x5 fluidizer forms with one solid injector, turns a cyanite ingot into 1000 mB for exactly 1000 FE and a cyanite block into 9000 mB more for exactly 9000 FE, pauses with no FE, mixes yellorium and blutonium into 2000 mB verderium for exactly 4000 FE with two solid injectors, and refuses a solid+fluid injector pair, and a 5x5x5 turbine forms with three shafts, four blades and four iron coils, takes the controller's on switch and the bearing's inductor, and on steam from an active reactor its rotor speed and FE rise from zero while the power tap holds FE, and a 7x5x5 reinforced turbine forms as the reinforced variant holding 2780000 FE at a 50000000 FE/t extraction rate (against the basic 840000 and 50000 read in the same run), its charging port counts as a part at 25000 FE/t and ejects its stone to the output slot, and a creative steam generator fills a closed turbine's 13000 mB tank with no reactor, and a redstone port in a spinning turbine's shell drives its comparator, wire and lamp from a rotor-speed output sensor, stops above its threshold and honours its between band, while an on/off input sensor switches the turbine from a redstone block and its pulse behaviour toggles on the rising edge only, and the reinforced variant's redstone port drives its comparator, wire and lamp from a zero-speed output sensor and stops above its threshold, and a redstone port's energy, coolant and vapor output sensors read the buffer's percentage and both tanks at their exact status values (crossing zero once the buffer charges from a fresh controller), while its coil and flow-regulator input sensors set the inductor, the saved intake rate from the signal, its level and a rising-edge augment and reduce, and the reactor's redstone port drives its comparator, wire and lamp from fuel-amount, heat, richness, waste and energy output sensors while its control-rod input sets the insertion from the signal and a level and its eject-waste pulse forces cyanite into the access port in manual mode (automatic ejection resumes without a pulse), and the reinforced variant's port is its own shell part (a wrong-variant port is a hole), and a creative water generator in a reinforced passive reactor's shell fills its coolant tank from zero while the steam stays put and the passive coolant sensor keeps its 0..0 band driving the wire, and a fluid access port in a reinforced passive reactor's shell forms as a part whose input face refuses a water bucket while a seeded 1000 mB of yellorium fuel fluid moves 1:1 into the reactor, and whose output face receives the reactor's 3000 mB of waste and pushes it into an adjacent fluid tank, and the mod's ten world fluids are declared with their buckets, a yellorium bucket places bigreactors:yellorium on a stone face and an empty bucket collects it back while an empty bucket on stone places nothing, and every one of the ten buckets places its own fluid block, and the yellorite ore blocks drop raw yellorium in survival while a stone control drops cobblestone and no raw yellorium, and the anglesite and benitoite ore blocks drop their crystals in survival while a second stone control drops cobblestone and no crystal, and the four ore features generate in fresh chunks (yellorite and deepslate yellorite in an overworld chunk, benitoite in a nether chunk, anglesite under the end island) while the configured feature places its blob on command"
