#[path = "../src/table_stats.rs"]
mod table_stats;

use table_stats::{ShelfStats, TableStats, arcana_weight, quanta_factor};

#[test]
fn low_cap_shelves_contribute_before_high_cap_shelves() {
    let table = TableStats::gather([
        ShelfStats {
            eterna: 6.0,
            max_eterna: 30.0,
            arcana: 85.0,
            clues: 2,
            ..Default::default()
        },
        ShelfStats {
            eterna: 100.0,
            max_eterna: 15.0,
            quanta: -30.0,
            ..Default::default()
        },
        ShelfStats {
            eterna: 5.0,
            max_eterna: 30.0,
            arcana: 25.0,
            stable: true,
            ..Default::default()
        },
    ]);
    assert_eq!(table.eterna, 26.0);
    assert_eq!(table.player_eterna(20.0), 20.0);
    assert_eq!(table.quanta, 0.0);
    assert_eq!(table.arcana, 100.0);
    assert_eq!(table.clues, 3);
    assert!(table.stable);
    assert!(!table.treasure);
}

#[test]
fn arcana_uses_strict_rarity_boundaries_and_maximum_tier_at_99() {
    assert_eq!(arcana_weight(0.0, 11), 10);
    assert_eq!(arcana_weight(0.0, 10), 5);
    assert_eq!(arcana_weight(0.0, 5), 2);
    assert_eq!(arcana_weight(0.0, 2), 1);
    assert_eq!(arcana_weight(98.0, 1), 8);
    assert_eq!(arcana_weight(99.0, 1), 10);
}

#[test]
fn stable_quanta_cannot_lower_power_and_unstable_quanta_is_bounded() {
    assert_eq!(quanta_factor(100.0, true, 0.25), 1.25);
    assert_eq!(quanta_factor(100.0, false, -9.0), 0.0);
    assert_eq!(quanta_factor(100.0, false, 9.0), 2.0);
    assert_eq!(quanta_factor(0.0, false, 9.0), 1.0);
}
