//! net.minecraft.world.entity.Player -> player.rs
//! Player entity: gamemode, inventory, abilities.

use super::living_entity::LivingEntity;
use crate::core::inventory::Inventory;
use crate::math::Vec3;

/// Player gamemode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerGamemode {
    Survival,
    Creative,
    Adventure,
    Spectator,
}

/// Player abilities.
#[derive(Debug, Clone)]
pub struct PlayerAbilities {
    pub can_fly: bool,
    pub is_flying: bool,
    pub can_instant_build: bool,
    pub can_edit_blocks: bool,
}

impl Default for PlayerAbilities {
    fn default() -> Self {
        Self {
            can_fly: false,
            is_flying: false,
            can_instant_build: false,
            can_edit_blocks: true,
        }
    }
}

/// Player entity.
#[derive(Debug, Clone)]
pub struct Player {
    pub living: LivingEntity,
    pub gamemode: PlayerGamemode,
    pub inventory: Inventory,
    pub abilities: PlayerAbilities,
    pub xp_level: u32,
    pub xp_progress: f32,
    pub username: String,
    pub uuid: [u8; 16],
}

impl Player {
    pub fn new(id: u32, pos: Vec3, username: &str) -> Self {
        Self {
            living: LivingEntity::new(id, pos, 20.0),
            gamemode: PlayerGamemode::Survival,
            inventory: Inventory::new(),
            abilities: PlayerAbilities::default(),
            xp_level: 0,
            xp_progress: 0.0,
            username: username.to_string(),
            uuid: [0u8; 16],
        }
    }

    pub fn is_alive(&self) -> bool {
        self.living.is_alive()
    }

    pub fn pos(&self) -> Vec3 {
        self.living.pos()
    }

    pub fn damage(&mut self, amount: f32) {
        self.living.damage(amount);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn player_new() {
        let p = Player::new(1, Vec3::ZERO, "Notch");
        assert_eq!(p.username, "Notch");
        assert_eq!(p.gamemode, PlayerGamemode::Survival);
        assert!(p.is_alive());
    }

    #[test]
    fn player_damage() {
        let mut p = Player::new(1, Vec3::ZERO, "Test");
        p.damage(10.0);
        assert!((p.living.health - 10.0).abs() < 0.01);
    }

    #[test]
    fn player_inventory() {
        let mut p = Player::new(1, Vec3::ZERO, "Test");
        let leftover = p.inventory.add(1, 100);
        assert_eq!(leftover, 36);
    }
}
