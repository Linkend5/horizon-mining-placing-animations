//! Port of "Mining & Placing Animations" by Gaura (GPL-3.0) for Horizon.
use mod_api::*;

pub mod anim;
pub mod library;
pub mod manager;
pub mod rules;
pub mod shared;

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn block_highlight(&self, _: &dyn ClientHost, event: &mut BlockHighlightEvent) -> Flow {
        let pos = event.pos;
        if shared::manager().take_over_outline(pos) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn client_mining_predict(&self, _: &dyn ClientHost, event: &mut ClientMiningPredictEvent) -> Flow {
        // A block that breaks at once (creative, soft blocks) gets no animation.
        if event.prediction.progress < 1.0 {
            shared::manager().request(event.prediction.pos, rules::Kind::Mining);
        }
        Flow::Continue
    }

    fn client_tick_post(&self, _: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        shared::manager().tick();
    }
}
