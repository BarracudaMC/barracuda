//! Mechanics: XP levels, orbs, enchanting cost, repairing.
//! net.minecraft.world.entity.ExperienceOrb / net.minecraft.world.entity.player.ExperienceTracker

pub struct XPMechanic {
    pub level: u32,
    pub progress: f32,
    pub total_xp: u32,
}

impl XPMechanic {
    pub fn new() -> Self {
        Self { level: 0, progress: 0.0, total_xp: 0 }
    }

    pub fn add_xp(&mut self, amount: u32) {
        self.total_xp += amount;
        // Simplified XP formula: each level costs more.
        let mut xp_needed_for_next = (self.level as f32 * 10.0 + 50.0) as u32;
        while self.total_xp >= xp_needed_for_next {
            self.total_xp -= xp_needed_for_next;
            self.level += 1;
            xp_needed_for_next = (self.level as f32 * 10.0 + 50.0) as u32;
        }
        self.progress = self.total_xp as f32 / xp_needed_for_next as f32;
    }

    pub fn xp_cost_for_enchant(&self, level: u32) -> u32 {
        // Vanilla: levels cost increases.
        level * 5 + 10
    }
}

impl Default for XPMechanic {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn xp_levels_up() {
        let mut xp = XPMechanic::new();
        xp.add_xp(1000);
        assert!(xp.level > 0);
    }

    #[test]
    fn enchant_cost() {
        let xp = XPMechanic::new();
        assert_eq!(xp.xp_cost_for_enchant(1), 15);
        assert_eq!(xp.xp_cost_for_enchant(10), 60);
    }
}
