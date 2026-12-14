//! Port of "Mining & Placing Animations" by Gaura (GPL-3.0) for Horizon.
use mod_api::*;

pub mod anim;
pub mod arms;
pub mod library;
pub mod manager;
pub mod motion;
pub mod rules;
pub mod shared;

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        arms::register(registrar);
    }

    fn use_item_on_block(&self, _: HostSide<'_>, _: &mut UseItemOnBlockEvent<'_>) -> Flow {
        arms::placing();
        Flow::Continue
    }

    fn render_hand(&self, _: &dyn ClientHost, event: &mut RenderHandEvent<'_, '_>) -> Flow {
        arms::render_hand(event);
        Flow::Continue
    }

    fn get_arm_pose(&self, _: &dyn ClientHost, event: &mut GetArmPoseEvent<'_>) -> Option<ArmPose> {
        arms::get_arm_pose(event)
    }

    fn arm_pose_transform(&self, _: &dyn ClientHost, event: &mut ArmPoseTransformEvent<'_>) {
        arms::arm_pose_transform(event);
    }

    fn block_highlight(&self, _: &dyn ClientHost, event: &mut BlockHighlightEvent) -> Flow {
        let pos = event.pos;
        if shared::manager().take_over_outline(pos) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn client_mining_predict(&self, _: &dyn ClientHost, event: &mut ClientMiningPredictEvent) -> Flow {
        arms::mining();
        // A block that breaks at once (creative, soft blocks) gets no animation.
        if event.prediction.progress < 1.0 {
            shared::manager().request(event.prediction.pos, rules::Kind::Mining);
        }
        Flow::Continue
    }

    fn client_tick_post(&self, _: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        arms::tick();
        shared::manager().tick();
    }
}
