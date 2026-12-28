use super::*;

use crate::config::AccountSettings;

fn mines(plan: &Plan) -> bool {
    plan.slots
        .iter()
        .any(|slot| slot.purpose.kind() == SlotPurposeKind::Drop)
}

// ! Whether a place stays empty for a channel the account left: `back` is the plan that watches it.
// Points or a Drop may take the place; a Drop is watched alone, so it can take the place of two.
pub fn left_empty(settings: &AccountSettings, plan: &Plan, back: &Plan, channel_id: &str) -> bool {
    let places = capacity(settings, plan.slots.iter().map(|slot| &slot.purpose)) as usize;
    let full = plan.slots.len() >= places && (mines(plan) || !mines(back));

    plan.slots.len() < back.slots.len()
        && !full
        && back.slots.iter().any(|slot| slot.channel.id == channel_id)
}
