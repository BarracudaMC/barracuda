//! AI goal implementations: special mobs (creeper, phantom, warden, shulker, boss).

use crate::modules::ai::goal::AiGoal;

pub struct CreeperSwellGoal;
impl AiGoal for CreeperSwellGoal {
    fn can_start(&self) -> bool { true }
    fn can_continue(&self) -> bool { true }
    fn start(&mut self) {}
    fn tick(&mut self) {}
    fn stop(&mut self) {}
}

pub struct PhantomCircleGoal;
impl AiGoal for PhantomCircleGoal {
    fn can_start(&self) -> bool { true }
    fn can_continue(&self) -> bool { true }
    fn start(&mut self) {}
    fn tick(&mut self) {}
    fn stop(&mut self) {}
}

pub struct PhantomDiveGoal;
impl AiGoal for PhantomDiveGoal {
    fn can_start(&self) -> bool { true }
    fn can_continue(&self) -> bool { true }
    fn start(&mut self) {}
    fn tick(&mut self) {}
    fn stop(&mut self) {}
}

pub struct WardenDigGoal;
impl AiGoal for WardenDigGoal {
    fn can_start(&self) -> bool { true }
    fn can_continue(&self) -> bool { true }
    fn start(&mut self) {}
    fn tick(&mut self) {}
    fn stop(&mut self) {}
}

pub struct WardenSonicBoomGoal;
impl AiGoal for WardenSonicBoomGoal {
    fn can_start(&self) -> bool { true }
    fn can_continue(&self) -> bool { true }
    fn start(&mut self) {}
    fn tick(&mut self) {}
    fn stop(&mut self) {}
}

pub struct ShulkerHideGoal;
impl AiGoal for ShulkerHideGoal {
    fn can_start(&self) -> bool { true }
    fn can_continue(&self) -> bool { true }
    fn start(&mut self) {}
    fn tick(&mut self) {}
    fn stop(&mut self) {}
}

pub struct ShulkerTeleportGoal;
impl AiGoal for ShulkerTeleportGoal {
    fn can_start(&self) -> bool { true }
    fn can_continue(&self) -> bool { true }
    fn start(&mut self) {}
    fn tick(&mut self) {}
    fn stop(&mut self) {}
}

pub struct DragonBreathGoal;
impl AiGoal for DragonBreathGoal {
    fn can_start(&self) -> bool { true }
    fn can_continue(&self) -> bool { true }
    fn start(&mut self) {}
    fn tick(&mut self) {}
    fn stop(&mut self) {}
}

pub struct DragonFireballGoal;
impl AiGoal for DragonFireballGoal {
    fn can_start(&self) -> bool { true }
    fn can_continue(&self) -> bool { true }
    fn start(&mut self) {}
    fn tick(&mut self) {}
    fn stop(&mut self) {}
}

pub struct WitherSkullGoal;
impl AiGoal for WitherSkullGoal {
    fn can_start(&self) -> bool { true }
    fn can_continue(&self) -> bool { true }
    fn start(&mut self) {}
    fn tick(&mut self) {}
    fn stop(&mut self) {}
}

pub struct VillagerWorkGoal;
impl AiGoal for VillagerWorkGoal {
    fn can_start(&self) -> bool { true }
    fn can_continue(&self) -> bool { true }
    fn start(&mut self) {}
    fn tick(&mut self) {}
    fn stop(&mut self) {}
}

pub struct VillagerGossipGoal;
impl AiGoal for VillagerGossipGoal {
    fn can_start(&self) -> bool { true }
    fn can_continue(&self) -> bool { true }
    fn start(&mut self) {}
    fn tick(&mut self) {}
    fn stop(&mut self) {}
}

pub struct VillagerInteractGoal;
impl AiGoal for VillagerInteractGoal {
    fn can_start(&self) -> bool { true }
    fn can_continue(&self) -> bool { true }
    fn start(&mut self) {}
    fn tick(&mut self) {}
    fn stop(&mut self) {}
}

pub struct VillagerRetaliateGoal;
impl AiGoal for VillagerRetaliateGoal {
    fn can_start(&self) -> bool { true }
    fn can_continue(&self) -> bool { true }
    fn start(&mut self) {}
    fn tick(&mut self) {}
    fn stop(&mut self) {}
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn special_goals_exist() {
        let _c = CreeperSwellGoal;
        let _pc = PhantomCircleGoal;
        let _pd = PhantomDiveGoal;
        let _wd = WardenDigGoal;
        let _wsb = WardenSonicBoomGoal;
        let _sh = ShulkerHideGoal;
        let _st = ShulkerTeleportGoal;
        let _db = DragonBreathGoal;
        let _df = DragonFireballGoal;
        let _ws = WitherSkullGoal;
        let _vw = VillagerWorkGoal;
        let _vg = VillagerGossipGoal;
        let _vi = VillagerInteractGoal;
        let _vr = VillagerRetaliateGoal;
    }
}
