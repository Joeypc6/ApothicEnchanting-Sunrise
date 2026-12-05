#!/bin/bash
# In-game test of Apothic Enchanting's data layer on Sunrise Dev 814d486, through a running game's control socket.
# Usage: SUNRISE_CONTROL=<control socket> CTL=<sunrise-ctl or ctl.py> bash tests/ingame.sh
# `/enchant` answers 1 when it applied and 0 when it refused (vanilla's compatibility check).
export MSYS_NO_PATHCONV=1
[ -n "$SUNRISE_CONTROL" ] || { echo "set SUNRISE_CONTROL to the game's control file" >&2; exit 2; }
CTL=${CTL:-sunrise-ctl}
c() { "$CTL" "$@"; }
cmd() { c command "$*" >/dev/null; }
result() { c command "$*" | python3 -c "import json,sys; d=json.load(sys.stdin); d=d.get('result',d) if isinstance(d,dict) else d; print(d if isinstance(d,(int,float)) else d.get('result','nan') if isinstance(d,dict) else 'nan')"; }
pass=0; fail=0
is() { if [ "$2" = "$3" ]; then pass=$((pass+1)); echo "PASS $1 ($2)"; else fail=$((fail+1)); echo "FAIL $1: got $2, want $3"; fi; }
hold() { cmd "item replace entity @s weapon.mainhand with $1"; c wait 2 >/dev/null; }

echo "== setup"
c wait-ready >/dev/null
for k in "time set day" "gamerule advance_time false" "difficulty peaceful" "gamemode creative"; do cmd "$k"; done

echo "== Protection with the other protections: Java overrides minecraft:protection (no exclusive_set); Sunrise"
echo "   refuses vanilla data overrides in a mod, so Protection still excludes them (KNOWN GAP, MISSING-APIS)"
hold minecraft:diamond_chestplate
is "protection IV" "$(result enchant @s minecraft:protection 4)" 1
is "fire protection IV still refused (known gap)" "$(result enchant @s minecraft:fire_protection 4)" 0
is "blast protection stays exclusive with fire protection" "$(result enchant @s minecraft:blast_protection 4)" 0

echo "== Sharpness with Smite: same known gap as Protection"
hold minecraft:diamond_sword
is "sharpness V" "$(result enchant @s minecraft:sharpness 5)" 1
is "smite V still refused (known gap)" "$(result enchant @s minecraft:smite 5)" 0
is "bane stays exclusive with smite" "$(result enchant @s minecraft:bane_of_arthropods 5)" 0

echo "== the mod's enchantments load"
hold minecraft:shield
is "shield bash on a shield (#c:tools/shield)" "$(result enchant @s apothic_enchanting:shield_bash 1)" 1
hold minecraft:diamond_chestplate
is "icy thorns on a chestplate" "$(result enchant @s apothic_enchanting:icy_thorns 1)" 1
is "thorns is exclusive with icy thorns" "$(result enchant @s minecraft:thorns 1)" 0
hold minecraft:bow
is "endless quiver on a bow" "$(result enchant @s apothic_enchanting:endless_quiver 1)" 1

echo "== max_eterna attribute"
# /attribute can't name mod attributes on Dev 814d486 (engine bug, MISSING-APIS), and an untouched
# attribute isn't saved, so give a mob a non-default base in summon data and read it back.
cmd "summon pig ~ ~ ~3 {NoAI:1b,Tags:[\"et\"],attributes:[{id:\"apothic_enchanting:max_eterna\",base:50}]}"; c wait 2 >/dev/null
is "max_eterna registered on mobs (base 50 kept)" "$(result 'data get entity @e[tag=et,limit=1] attributes[{id:"apothic_enchanting:max_eterna"}].base 1')" 50
cmd "kill @e[type=pig]"
echo "== result: $pass passed, $fail failed"
