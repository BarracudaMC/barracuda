//! modules/blocks/mod.rs
//! Module entry point for all block modules.

pub mod block;
pub mod blocks;
pub mod stone_block;
pub mod ore_block;
pub mod wood_block;
pub mod nature_dirt;
pub mod nature_sand;
pub mod nature_ice;
pub mod nature_clay;
pub mod nature_plants;
pub mod block_fluid;
pub mod block_redstone;
pub mod block_functional;
pub mod block_mechanic;
pub mod block_decoration;
pub mod block_nether_end;

pub use block::{Block, BlockState, BlockEntry, Material, BlockType};
pub use blocks::register_all as register_all_blocks;
