//! network/sync/mod.rs
//! Module entry point for network sync.

pub use sync::SyncRegistry;

mod sync {
    //! Entity/chunk sync networking.

    use crate::math::Vec3;
    use crate::modules::entities::player::Player;

    pub struct SyncRegistry;

    impl SyncRegistry {
        pub fn sync_entity(player: &mut Player, entity_id: u32, pos: Vec3) {
            // Send entity position/velocity packet to player.
            tracing::debug!("Syncing entity {} to player {}: {:?}", entity_id, player.username, pos);
        }

        pub fn sync_chunk(player: &mut Player, cx: i32, cz: i32) {
            // Send chunk data to player.
            tracing::debug!("Syncing chunk ({}, {}) to player {}", cx, cz, player.username);
        }

        pub fn sync_player_list() {
            // Broadcast player list update.
            tracing::debug!("Syncing player list");
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use crate::math::Vec3;
        #[test]
        fn sync_entity_no_panic() {
            let mut p = Player::new(1, Vec3::ZERO, "Test");
            SyncRegistry::sync_entity(&mut p, 42, Vec3::new(10.0, 64.0, 10.0));
        }
    }
}
