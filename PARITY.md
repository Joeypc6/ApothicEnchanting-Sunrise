# Parity audit: Apothic Enchanting

Audited 2026-12-05. Original: Apothic Enchanting 2.1.0 for Minecraft Java 26.1.2 (Shadows-of-Fire/Apothic-Enchanting at 4d167fd).

**Parity: 1% (1 of 108 rows are Same).**

Same 1, Differs 0, Missing 83, Engine-blocked 18, Untested 6.

Parity is the number of Same rows divided by all rows, rounded to a whole number. A row without test or in-game evidence is Untested and does not count as Same.

Port target: Sunrise Dev 814d486 (2026-12-02). Evidence: unit tests (`cargo test`). In-game evidence counts only from a Windows PC run; tests/ingame.sh passed 11 of 11 on a Linux test machine (2026-12-05), which doesn't count, so those rows are Untested until the PC run.

| Area | Feature | Status | Notes |
|---|---|---|---|
| Block | Apothic Enchanting Table (replaces the vanilla table) | Missing | Needs a custom table menu |
| Block | Raven Enchanting Table | Missing | Not implemented |
| Block | Enchantment Library | Missing | Not implemented |
| Block | Ender Library | Missing | Not implemented |
| Block | Filtering Shelf | Missing | Not implemented |
| Block | Treasure Shelf | Missing | Not implemented |
| Block | Geode Shelf | Missing | Not implemented |
| Block | basic_bookshelf | Missing | Not implemented; needs original textures (upstream art is All Rights Reserved) |
| Block | beeshelf | Missing | Not implemented; needs original textures (upstream art is All Rights Reserved) |
| Block | blazing_hellshelf | Missing | Not implemented; needs original textures (upstream art is All Rights Reserved) |
| Block | crystal_seashelf | Missing | Not implemented; needs original textures (upstream art is All Rights Reserved) |
| Block | deepshelf | Missing | Not implemented; needs original textures (upstream art is All Rights Reserved) |
| Block | dormant_deepshelf | Missing | Not implemented; needs original textures (upstream art is All Rights Reserved) |
| Block | draconic_endshelf | Missing | Not implemented; needs original textures (upstream art is All Rights Reserved) |
| Block | echoing_deepshelf | Missing | Not implemented; needs original textures (upstream art is All Rights Reserved) |
| Block | echoing_sculkshelf | Missing | Not implemented; needs original textures (upstream art is All Rights Reserved) |
| Block | endshelf | Missing | Not implemented; needs original textures (upstream art is All Rights Reserved) |
| Block | glowing_hellshelf | Missing | Not implemented; needs original textures (upstream art is All Rights Reserved) |
| Block | heart_seashelf | Missing | Not implemented; needs original textures (upstream art is All Rights Reserved) |
| Block | hellshelf | Missing | Not implemented; needs original textures (upstream art is All Rights Reserved) |
| Block | infused_hellshelf | Missing | Not implemented; needs original textures (upstream art is All Rights Reserved) |
| Block | infused_seashelf | Missing | Not implemented; needs original textures (upstream art is All Rights Reserved) |
| Block | melonshelf | Missing | Not implemented; needs original textures (upstream art is All Rights Reserved) |
| Block | pearl_endshelf | Missing | Not implemented; needs original textures (upstream art is All Rights Reserved) |
| Block | seashelf | Missing | Not implemented; needs original textures (upstream art is All Rights Reserved) |
| Block | sightshelf | Missing | Not implemented; needs original textures (upstream art is All Rights Reserved) |
| Block | sightshelf_t | Missing | Not implemented; needs original textures (upstream art is All Rights Reserved) |
| Block | soul_touched_deepshelf | Missing | Not implemented; needs original textures (upstream art is All Rights Reserved) |
| Block | soul_touched_sculkshelf | Missing | Not implemented; needs original textures (upstream art is All Rights Reserved) |
| Block | stoneshelf | Missing | Not implemented; needs original textures (upstream art is All Rights Reserved) |
| Item | helmet_tome | Missing | Not implemented |
| Item | chestplate_tome | Missing | Not implemented |
| Item | leggings_tome | Missing | Not implemented |
| Item | boots_tome | Missing | Not implemented |
| Item | weapon_tome | Missing | Not implemented |
| Item | pickaxe_tome | Missing | Not implemented |
| Item | bow_tome | Missing | Not implemented |
| Item | fishing_tome | Missing | Not implemented |
| Item | other_tome | Missing | Not implemented |
| Item | scrap_tome | Missing | Not implemented |
| Item | improved_scrap_tome | Missing | Not implemented |
| Item | extraction_tome | Missing | Not implemented |
| Item | ender_lead | Missing | Not implemented |
| Item | flimsy_ender_lead | Missing | Not implemented |
| Item | occult_ender_lead | Missing | Not implemented |
| Item | inert_trident | Missing | Not implemented |
| Item | infused_breath | Missing | Not implemented |
| Item | prismatic_web | Missing | Not implemented |
| Item | warden_tendril | Missing | Not implemented |
| Item | music_disc_eterna | Missing | Not implemented |
| Item | music_disc_quanta | Missing | Not implemented |
| Item | music_disc_arcana | Missing | Not implemented |
| Enchantment | Endless Quiver | Untested | Defined; applies to a bow in game; its effect is not tested |
| Enchantment | Icy Thorns | Untested | Defined; applies to a chestplate and excludes Thorns in game; its effect is not tested |
| Enchantment | Infusion | Untested | Defined; not tested |
| Enchantment | Shield Bash | Untested | Defined; applies to a shield in game; its effect is not tested |
| Enchantment | Berserker's Fury | Engine-blocked | Mods can't register enchantment effect component types ([sunrise#8070](https://github.com/sunrise-org/sunrise/issues/8070)) |
| Enchantment | Boon of the Earth | Engine-blocked | Mods can't register enchantment effect component types ([sunrise#8070](https://github.com/sunrise-org/sunrise/issues/8070)) |
| Enchantment | Chainsaw | Engine-blocked | Mods can't register enchantment effect component types ([sunrise#8070](https://github.com/sunrise-org/sunrise/issues/8070)) |
| Enchantment | Chromatic | Engine-blocked | Mods can't register enchantment effect component types ([sunrise#8070](https://github.com/sunrise-org/sunrise/issues/8070)) |
| Enchantment | Crescendo of Bolts | Engine-blocked | Mods can't register enchantment effect component types ([sunrise#8070](https://github.com/sunrise-org/sunrise/issues/8070)) |
| Enchantment | Growth Serum | Engine-blocked | Mods can't register enchantment effect component types ([sunrise#8070](https://github.com/sunrise-org/sunrise/issues/8070)) |
| Enchantment | Knowledge of the Ages | Engine-blocked | Mods can't register enchantment effect component types ([sunrise#8070](https://github.com/sunrise-org/sunrise/issues/8070)) |
| Enchantment | Life Mending | Engine-blocked | Mods can't register enchantment effect component types ([sunrise#8070](https://github.com/sunrise-org/sunrise/issues/8070)) |
| Enchantment | Miner's Fervor | Engine-blocked | Mods can't register enchantment effect component types ([sunrise#8070](https://github.com/sunrise-org/sunrise/issues/8070)) |
| Enchantment | Nature's Blessing | Engine-blocked | Mods can't register enchantment effect component types ([sunrise#8070](https://github.com/sunrise-org/sunrise/issues/8070)) |
| Enchantment | Rebounding | Engine-blocked | Mods can't register enchantment effect component types ([sunrise#8070](https://github.com/sunrise-org/sunrise/issues/8070)) |
| Enchantment | Reflective Defenses | Engine-blocked | Mods can't register enchantment effect component types ([sunrise#8070](https://github.com/sunrise-org/sunrise/issues/8070)) |
| Enchantment | Scavenger | Engine-blocked | Mods can't register enchantment effect component types ([sunrise#8070](https://github.com/sunrise-org/sunrise/issues/8070)) |
| Enchantment | Stable Footing | Engine-blocked | Mods can't register enchantment effect component types ([sunrise#8070](https://github.com/sunrise-org/sunrise/issues/8070)) |
| Enchantment | Tempting | Engine-blocked | Mods can't register enchantment effect component types ([sunrise#8070](https://github.com/sunrise-org/sunrise/issues/8070)) |
| Enchantment | Worker Exploitation | Engine-blocked | Mods can't register enchantment effect component types ([sunrise#8070](https://github.com/sunrise-org/sunrise/issues/8070)) |
| Enchantment | Protection and Sharpness lose their exclusive sets | Engine-blocked | A package can't replace vanilla enchantment data; tested in game, still exclusive ([sunrise#8071](https://github.com/sunrise-org/sunrise/issues/8071)) |
| Enchantment | Exponential level-based value type | Engine-blocked | Mods can't register level-based value types ([sunrise#8070](https://github.com/sunrise-org/sunrise/issues/8070)) |
| Enchantment | Enchantment level caps and clamping | Missing | Not implemented |
| Mechanic | Max Eterna attribute | Untested | Registered with Java's range; accepted on mobs in game on the Linux test machine, which doesn't count as evidence; Windows PC run pending |
| Mechanic | Table stats: shelf caps, Eterna, Quanta, Arcana, clues, stability | Same | Unit tests in tests/table_stats.rs against Java's aggregation |
| Mechanic | Enchanting stat data for each shelf block | Missing | Not implemented |
| Mechanic | Offer generation with Quanta and Arcana | Missing | Needs a custom table menu |
| Mechanic | Clues shown in the table | Missing | Needs a custom table menu |
| Mechanic | Infusion crafting in the table | Missing | Not implemented |
| Mechanic | Anvil: combining past vanilla caps, repair rules | Missing | Not implemented |
| Mechanic | Anvil and enchantment-level clamping on load | Missing | Not implemented |
| Mechanic | Crossbow and trident enchantment hooks | Missing | Not implemented |
| Mechanic | Tempting, shearing, candles, gold tools fortune changes | Missing | Not implemented |
| Mechanic | Ender lead captures mobs | Missing | Not implemented |
| Mechanic | Warden tendril drop (loot modifier) | Missing | Not implemented |
| Mechanic | Corrupted damage type and damage-type tags | Untested | Defined; nothing deals it yet |
| Recipe type | infusion | Missing | Not implemented |
| Recipe type | keep_nbt_infusion | Missing | Not implemented |
| Recipe type | Crafting recipes (59) | Missing | Not implemented |
| Recipe type | Block loot tables (33) | Missing | Not implemented |
| GUI and client | Enchanting table screen with stats | Missing | Needs a custom table menu |
| GUI and client | Raven table screen | Missing | Not implemented |
| GUI and client | Library screen | Missing | Not implemented |
| GUI and client | Enchanting info screen | Missing | Not implemented |
| GUI and client | Anvil screen changes | Missing | Not implemented |
| GUI and client | Enchantment particles (end, fire, sculk, water) | Missing | Not implemented |
| GUI and client | Creative tab | Missing | Not implemented |
| GUI and client | Advancements (23) and the enchanted trigger | Missing | Not implemented |
| Command | Dump enchantment info | Missing | Not implemented |
| Config option | Enable Inlined Enchantment Descriptions | Missing | No config file |
| Config option | Sculkshelf Noise Chance | Missing | No config file |
| Config option | Show Enchanted Book Metadata | Missing | No config file |
| Config option | Per-enchantment max level and loot settings | Missing | No config file |
| Integration | JEI plugin and infusion category | Missing | Not implemented |
| Integration | Jade plugin | Missing | Not implemented |
| Integration | Curios | Missing | Not implemented |
