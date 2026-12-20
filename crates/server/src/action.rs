//! crates/server/src/action.rs
//! Shared action executor: kick, limbo, rubberband, cancel, ban.

use crate::modules::entities::player::Player;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    None,
    Kick(String),
    Limbo,
    Rubberband,
    Cancel,
    Ban(String),
}

pub struct ActionExecutor;

impl ActionExecutor {
    pub fn execute(player: &mut Player, action: Action) {
        match action {
            Action::None => {}
            Action::Kick(msg) => {
                player.living.damage(999.0); // instant kill
                tracing::warn!("Kicked player {}: {}", player.username, msg);
            }
            Action::Limbo => {
                crate::limbo::join(player.living.base.id as u32, "unknown".to_string(), player.uuid);
            }
            Action::Rubberband => {
                // Teleport back to safe position (simplified).
                tracing::warn!("Rubberbanding player {}", player.username);
            }
            Action::Cancel => {
                // Cancel current action (simplified).
            }
            Action::Ban(msg) => {
                tracing::warn!("Banned player {}: {}", player.username, msg);
                player.living.damage(999.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::Vec3;
    #[test]
    fn action_kill_on_kick() {
        let mut p = Player::new(1, Vec3::ZERO, "Test");
        ActionExecutor::execute(&mut p, Action::Kick("hacked".to_string()));
        assert!(!p.is_alive());
    }

    #[test]
    fn action_none_no_op() {
        let mut p = Player::new(1, Vec3::ZERO, "Test");
        ActionExecutor::execute(&mut p, Action::None);
        assert!(p.is_alive());
    }
}
