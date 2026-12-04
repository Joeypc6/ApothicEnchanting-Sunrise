pub mod table_stats;

use mod_api::*;

const MAX_ETERNA: &str = "apothic_enchanting:max_eterna";

#[derive(Default)]
struct Enchanting;

#[mod_api::sunrise_mod]
impl Hooks for Enchanting {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        registrar
            .declare_attribute(
                MAX_ETERNA,
                100.0,
                0.0,
                100.0,
                true,
                Sentiment::Positive,
                AttributeTooltip::default(),
            )
            .expect("the Java max eterna attribute must register");

        for entity in include_str!("living_entities.txt").lines() {
            registrar
                .modify_entity_attributes(entity, vec![(MAX_ETERNA.into(), None)])
                .expect("each pinned vanilla entity has a default attribute row");
        }
    }
}
