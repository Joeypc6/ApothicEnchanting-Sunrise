# Apothic Enchanting for Sunrise

Work in progress against Apothic Enchanting 2.1.0 for Minecraft Java Edition 26.1.2.
The native package uses Sunrise 26.3 and the public SDK at
`ba1f24e4ad41246b558230aa665539dc768b1287`. Its manifest requires the companion
Apothic Attributes 3.1.0 port. The upstream Java mod requires Apothic
Attributes 3.0.0 or later and Placebo 10.0.0 or later.

The first native pass registers Max Eterna and defines Endless Quiver and Icy
Thorns with their Java IDs, costs, compatibility, and effect parameters. The
Rust table-stat module implements shelf cap ordering, Eterna, Quanta, Arcana,
clues, filtering, treasure, and stability aggregation. The tests cover the
calculation directly.

Java parity is pending for in-world shelf progression, table menus and offer
generation, infusion, anvil and loot rules, the Enchantment Library, and the
remaining enchantments. The public SDK pin exposes reads of vanilla offers and
cost changes, so implementing the full Java offer and clue flow requires a
custom table menu or an API addition.

Run `cargo sunrise-mod build --with ../ApothicAttributes-Sunrise` to create
`target/sunrise-mod/apothic_enchanting.smod`.

The MIT source baseline is [Shadows-of-Fire/Apothic-Enchanting at 4d167fd](https://github.com/Shadows-of-Fire/Apothic-Enchanting/tree/4d167fd44222058819fa70bf99fbc3ab38220e34).
The upstream [asset license](https://github.com/Shadows-of-Fire/Apothic-Enchanting/blob/4d167fd44222058819fa70bf99fbc3ab38220e34/LICENSE_ASSETS)
reserves all rights. This package contains no upstream textures or other media.
