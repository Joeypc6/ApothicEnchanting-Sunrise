# Apothic Enchanting for Sunrise

![Apothic Enchanting icon](icon.png)

Work in progress against Apothic Enchanting 2.1.0 for Minecraft Java Edition 26.1.2.
The native package uses Sunrise 26.3 and the public SDK at
`814d486a73389a36d02a4e5b1e04e43edd13a439` (Dev 2026-12-02). Its manifest requires the companion
Apothic Attributes 3.1.0-alpha.1 port. The upstream Java mod requires Apothic
Attributes 3.0.0 or later and Placebo 10.0.0 or later.

The native pass registers Max Eterna and defines Endless Quiver, Icy Thorns,
Infusion and Shield Bash with their Java IDs, costs, compatibility, and effect
parameters. The Corrupted damage type is defined with its tags, and Java's exclusive-set
tag removals are included. Java also overrides vanilla Protection and Sharpness
so that they combine with the other protections and damage enchantments, but a
Sunrise package can't replace vanilla data, so they stay exclusive for now. The
Rust table-stat module implements shelf cap ordering, Eterna, Quanta, Arcana,
clues, filtering, treasure, and stability aggregation. The tests cover the
calculation directly.

Java parity is pending for in-world shelf progression, table menus and offer
generation, infusion, anvil and loot rules, the Enchantment Library, and the
fifteen remaining enchantments. Those need custom level-based value types and
custom enchantment effect components, which the SDK cannot register yet. The
public SDK pin exposes reads of vanilla offers and
cost changes, so implementing the full Java offer and clue flow requires a
custom table menu or an API addition.

**Parity: 1%** (1 of 108 features the same as Java). See [PARITY.md](PARITY.md)
for each row and the known issues, and [CHANGELOG.md](CHANGELOG.md).

![A diamond chestplate tooltip with Protection IV and Icy Thorns III](docs/images/chestplate.png)

Icy Thorns on a diamond chestplate. Protection still can't share the item with
the other protections (see above).

Run `cargo sunrise-mod build --with ../ApothicAttributes-Sunrise` to create
`target/sunrise-mod/apothic_enchanting.smod`.

The MIT source baseline is [Shadows-of-Fire/Apothic-Enchanting at 4d167fd](https://github.com/Shadows-of-Fire/Apothic-Enchanting/tree/4d167fd44222058819fa70bf99fbc3ab38220e34).
The upstream [asset license](https://github.com/Shadows-of-Fire/Apothic-Enchanting/blob/4d167fd44222058819fa70bf99fbc3ab38220e34/LICENSE_ASSETS)
reserves all rights. This package contains no upstream textures or other media.
