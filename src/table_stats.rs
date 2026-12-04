//! Shelf aggregation and enchantment selection inputs from Apothic Enchanting 2.1.0.

use std::collections::BTreeSet;

#[derive(Default)]
pub struct ShelfStats {
    pub eterna: f32,
    pub max_eterna: f32,
    pub quanta: f32,
    pub arcana: f32,
    pub clues: i32,
    pub blacklist: BTreeSet<String>,
    pub treasure: bool,
    pub stable: bool,
}

#[derive(Debug, PartialEq)]
pub struct TableStats {
    pub eterna: f32,
    pub quanta: f32,
    pub arcana: f32,
    pub clues: i32,
    pub blacklist: BTreeSet<String>,
    pub treasure: bool,
    pub stable: bool,
}

impl TableStats {
    pub fn gather(shelves: impl IntoIterator<Item = ShelfStats>) -> Self {
        let mut table = Self {
            eterna: 0.0,
            quanta: 15.0,
            arcana: 0.0,
            clues: 1,
            blacklist: BTreeSet::new(),
            treasure: false,
            stable: false,
        };
        let mut eterna_by_cap: Vec<(f32, f32)> = Vec::new();
        for shelf in shelves {
            if let Some((_, total)) = eterna_by_cap
                .iter_mut()
                .find(|(cap, _)| cap.total_cmp(&shelf.max_eterna).is_eq())
            {
                *total += shelf.eterna;
            } else {
                eterna_by_cap.push((shelf.max_eterna, shelf.eterna));
            }
            table.quanta += shelf.quanta;
            table.arcana += shelf.arcana;
            table.clues = table.clues.wrapping_add(shelf.clues);
            table.blacklist.extend(shelf.blacklist);
            table.treasure |= shelf.treasure;
            table.stable |= shelf.stable;
        }

        eterna_by_cap.sort_unstable_by(|(left, _), (right, _)| left.total_cmp(right));
        for (cap, added) in eterna_by_cap {
            table.eterna += added;
            if cap > 0.0 && table.eterna > cap {
                table.eterna = cap;
            }
        }

        table.eterna = table.eterna.clamp(0.0, 100.0);
        table.quanta = table.quanta.clamp(0.0, 100.0);
        table.arcana = table.arcana.clamp(0.0, 100.0);
        table.clues = table.clues.max(0);
        table
    }

    pub fn player_eterna(&self, max_eterna: f32) -> f32 {
        self.eterna.min(max_eterna)
    }
}

pub fn arcana_weight(arcana: f32, enchantment_weight: i32) -> i32 {
    const TIERS: [(f32, [i32; 4]); 11] = [
        (0.0, [10, 5, 2, 1]),
        (10.0, [8, 5, 3, 1]),
        (20.0, [7, 5, 4, 2]),
        (30.0, [5, 5, 4, 2]),
        (40.0, [5, 5, 4, 3]),
        (50.0, [5, 5, 5, 5]),
        (60.0, [3, 4, 5, 5]),
        (70.0, [2, 4, 5, 5]),
        (80.0, [2, 4, 5, 7]),
        (90.0, [1, 3, 5, 8]),
        (99.0, [1, 2, 5, 10]),
    ];
    let rarity = match enchantment_weight {
        11.. => 0,
        6..=10 => 1,
        3..=5 => 2,
        _ => 3,
    };
    let (_, weights) = TIERS
        .iter()
        .rev()
        .find(|(minimum, _)| arcana >= *minimum)
        .unwrap_or(&TIERS[0]);
    weights[rarity]
}

/// The sample is uniform on [0, 1) for a stable table and standard normal otherwise.
pub fn quanta_factor(quanta: f32, stable: bool, sample: f32) -> f32 {
    let factor = if stable {
        sample
    } else {
        (sample / 3.0).clamp(-1.0, 1.0)
    };
    1.0 + quanta * factor / 100.0
}
