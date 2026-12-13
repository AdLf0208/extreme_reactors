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
#   ports/tools/launcher-game.sh run bigreactors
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
#     recipes cook in a furnace and a blast furnace;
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
#
# SELFTEST=1 flips the reactor's trajectory assertion; NEGATIVE=1 flips the
# energizer's capacity assertion; PEAK_NEGATIVE=1 expects one fresh scan past the
# budget. Each must FAIL (EXIT:1), proving the assertion can.
set -Eeuo pipefail
export LC_ALL=C

CLONE=${CLONE:-$(cd "$(dirname "$0")/../../.." && pwd)}
PORT=$CLONE/ports/bigreactors
PIN_BIN=$CLONE/ports/_shared/bin/horizon-11cd443
CTL=${CTL:-$PIN_BIN/horizon-ctl}
GAME=${GAME:-}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}}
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
        --wait --resources "$RES" >/dev/null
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
    end "fill 95 100 -24 146 100 24 minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    end "fill 95 101 -24 146 112 24 minecraft:air" >/dev/null
    ctl wait 6 >/dev/null
    end "kill @e[type=!player]" >/dev/null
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
    end "tp @s $1 $2 $3" >/dev/null
    ctl wait 5
    ctl look-at-block $4 $5 $6 $7 >/dev/null 2>&1 || true
    ctl interact $4 $5 $6 $7 >/dev/null || fail "the block at $4,$5,$6 did not take a right click on its $7 face"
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

launch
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
)
ITEMS=(yellorium_ingot graphite_ingot)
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

# The power port's item id is upstream's `energizerpowerport_fe`; its block id is
# `energizerpowerportfe` (the jar declares them differently, and its loot table
# drops the item id).
ctl command "clear @s" >/dev/null
ctl give bigreactors:energizerpowerport_fe 1 >/dev/null || fail "give the power port item failed"
ctl wait 3
[ "$(inventory_count bigreactors:energizerpowerport_fe)" -ge 1 ] || fail "the power port item is missing"
echo "  bigreactors:energizerpowerport_fe is give-able"

# Every block stands where it is put; every block item places its block.
i=0
for id in "${BLOCKS[@]}"; do
    x=$((120 + i))
    place "$x" 101 "$CONTENT_Z" "bigreactors:$id"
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
python3 "$PORT/tools/craft_check.py" "$SOCK" "$CTL" 118 101 "$CONTENT_Z" \
    || fail "the crafting-table recipe check failed"
ctl command "gamemode creative @s" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 3

echo "== B2: the four graphite smelting/blasting recipes =="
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
    x=$((120 + i))
    place "$x" 101 "$LOOT_Z" "bigreactors:$id"
    i=$((i + 1))
done
place 120 101 22 bigreactors:energizerpowerportfe
place 122 101 22 bigreactors:energizerchargingportfe
end "tp @s 119.5 101 13.5" >/dev/null
ctl wait 10
i=0
for id in "${BLOCKS[@]}"; do
    x=$((120 + i))
    end "tp @s $((x - 1)).5 101 13.5" >/dev/null
    ctl wait 6
    ctl look-at-block "$x" 101 "$LOOT_Z" >/dev/null 2>&1 || true
    reply=$(ctl break "$x" 101 "$LOOT_Z") || fail "cannot break bigreactors:$id: $reply"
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
    echo "  SELFTEST: expecting a wildly wrong amount (this must fail)"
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
    echo "  SELFTEST=master-per-reactor: expecting the doubled rate (this must fail)"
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
    echo "  SELFTEST=insertion: expecting the retracted rate (this must fail)"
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
    echo "  SELFTEST=moderators: expecting the air-only rate (this must fail)"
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
    echo "  SELFTEST=reinforced: expecting the basic rate (this must fail)"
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
    echo "  SELFTEST=glass: expecting the reinforced rate (this must fail)"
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
        echo "  SELFTEST=chargingports: expecting the reinforced rate (this must fail)"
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
        echo "  SELFTEST=energizerport: expecting a finite 250 FE/t rate (this must fail)"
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
    echo "  SELFTEST=energizerstatus: expecting the charged display to read 0 FE (this must fail)"
    q_expected=0
fi
[ "$q_de" -eq "$q_expected" ] \
    || fail "the status display reads $q_de FE, not the controller's frozen $q_dc FE: $dline / $line"
echo "  after the charge, frozen: display $q_de/683212743470724 FE, active false - exactly the controller's $q_dc FE"
fi

echo "PASS: every carried block and item is give-able and place-able, an unknown id is refused, all sixteen shaped recipes and the two shapeless glass-to-casing recycles craft with their declared id and count and consume their ingredients (two wrong-ingredient controls stay empty), the four graphite cooking recipes produce graphite, every block drops itself, the 3x3x3 reactor forms and holds the upstream 126.8 FE/t and 0.028 mB/t with a working tap and a receive face, and a 3x3x3 energizer forms at 683212743470724 FE, refuses FE while off, charges from the reactor's tap when on, pushes its FE into the reactor through its output port, scales to 27x at 5x5x5, stops pushing when switched off, and keeps its readout across an unrelated break while a broken shell is re-proven, one energizer serves two adjacent reactors, and a tick that invalidates five machines runs only the budgeted four fresh scans while a status read outside a tick still scans, a tank with room for one ingot keeps the other three of a stack in the port, a machine rebuilt smaller leaves its detached old port inert while the new one still passes FE, a two-controller machine serves each port once a tick and none while off, a two-controller reactor simulates once at ~126.8 FE/t and ~0.028 mB/t read from both controllers, insertion 50 steadies at the predicted ~90.3 FE/t with halved burn, 100 stops fuel use while stored heat radiates, 0 reproduces 126.8 FE/t, and solid moderators in the crossed cells move a 5x3x5 from the predicted air-only ~145.8 FE/t to the predicted iron ~295.4 FE/t at the same fuel burn, and the reinforced variant forms a 3x3x3 holding 810000 FE (30000 x 27 x 1.0) and steadies at the predicted ~158.5 FE/t with the same heats and burn, reactor glass panels in basic and reinforced shells form at 27 parts with unchanged capacities (216000 and 810000 FE) and the unchanged steady rates, wrong-variant glass and interior glass are refused with their exact unformed readouts, charging ports in basic and reinforced shells form at 27 parts with unchanged capacities (216000 and 810000 FE), wrong-variant charging ports are refused and restore, a stone in a charging port takes no FE and ejects to the output slot, and in the harness game a battery gains exactly 250 FE/t from a basic port and 25,000 FE/t from a reinforced port and ejects full to the output slot at exactly its capacity, an energizer with a charging port in its shell forms at 683212743470724 FE with the port counted as a part, a wrong-machine charging port and an interior charging port are refused and restore, a stone in the energizer charging port takes no FE and ejects to the output slot, and in the harness game a battery in an off energizer reads exactly 0 FE while one active tick at the uncapped gate rate fills and ejects it at exactly 600000 FE as the energizer buffer falls by exactly 600000 FE, an energizer with a status display in its shell forms at 683212743470724 FE with status displays 1, a wrong-machine reactor part in its shell and a status display in its interior are refused and restore, and the display reads exactly 0/683212743470724 FE with active false before a charge and exactly the controller's frozen energy, capacity and active state after it, while the basic 3x3x3 in the same run still makes 126.8 FE/t"
