//! First-person arms and hands, and the matching third-person poses.
use mod_api::*;

pub mod arms;
pub mod gait;
pub mod motion;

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

    fn client_mining_predict(&self, _: &dyn ClientHost, _: &mut ClientMiningPredictEvent) -> Flow {
        arms::mining();
        Flow::Continue
    }

    fn client_tick_post(&self, _: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        arms::tick();
    }
}
