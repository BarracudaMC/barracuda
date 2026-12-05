/*
 * Barracuda Engine - Event System
 * Typed events: Rust source of truth, serialized to JSON schema for the VS Code
 * LSP. Hundreds of engine events across player/block/entity/world/server/
 * network/chat categories so .luamc scripts can build complete servers.
 */

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// A player handle.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerRef {
    pub id: Uuid,
    pub name: String,
}

/// An entity handle.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityRef {
    pub id: Uuid,
    pub kind: String,
}

/// A 3D vector.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

/// A block position.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct BlockPos {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

/// A block state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockState {
    pub id: String,
}

/// An item stack.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemStack {
    pub id: String,
    pub count: u8,
    pub nbt: String,
}

/// Damage source.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DamageSource {
    Entity(EntityRef),
    Projectile(EntityRef),
    Environmental,
    Magic,
    Custom(String),
}

/// Command sender.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CommandSender {
    Player(PlayerRef),
    Console,
    CommandBlock(BlockPos),
}

/// The master event enum. Every server event lives here; the Perl proto-gen
/// emits a matching JSON schema so the LSP can autocomplete `on_<event>`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EngineEvent {
    // ---- Player lifecycle ----
    PlayerJoin {
        player: PlayerRef,
    },
    PlayerLeave {
        player: PlayerRef,
        reason: String,
    },
    PlayerSpawn {
        player: PlayerRef,
        pos: Vec3,
    },
    PlayerRespawn {
        player: PlayerRef,
        pos: Vec3,
    },
    PlayerDeath {
        player: PlayerRef,
        source: DamageSource,
        keep_inventory: bool,
    },
    PlayerKick {
        player: PlayerRef,
        reason: String,
    },
    PlayerBan {
        player: PlayerRef,
        reason: String,
        duration: i64,
    },
    PlayerPardon {
        player: PlayerRef,
    },
    PlayerOp {
        player: PlayerRef,
        level: u32,
    },
    PlayerDeop {
        player: PlayerRef,
    },
    PlayerWhitelistAdd {
        player: PlayerRef,
    },
    PlayerWhitelistRemove {
        player: PlayerRef,
    },
    PlayerSleep {
        player: PlayerRef,
        pos: BlockPos,
    },
    PlayerWake {
        player: PlayerRef,
    },
    PlayerBedEnter {
        player: PlayerRef,
        pos: BlockPos,
    },
    PlayerBedExit {
        player: PlayerRef,
        pos: BlockPos,
    },
    PlayerCustomName {
        player: PlayerRef,
        name: String,
    },
    PlayerDisplayName {
        player: PlayerRef,
        name: String,
    },
    PlayerListName {
        player: PlayerRef,
        name: String,
    },
    PlayerSkinChange {
        player: PlayerRef,
    },
    PlayerAchievement {
        player: PlayerRef,
        achievement: String,
    },
    PlayerStatistic {
        player: PlayerRef,
        stat: String,
        value: u32,
    },
    PlayerAdvancement {
        player: PlayerRef,
        advancement: String,
    },
    PlayerRecipeUnlock {
        player: PlayerRef,
        recipe: String,
    },

    // ---- Player movement ----
    PlayerMove {
        player: PlayerRef,
        from: Vec3,
        to: Vec3,
    },
    PlayerTeleport {
        player: PlayerRef,
        to: Vec3,
        cause: String,
    },
    PlayerJump {
        player: PlayerRef,
        pos: Vec3,
    },
    PlayerFall {
        player: PlayerRef,
        distance: f32,
    },
    PlayerLand {
        player: PlayerRef,
        pos: Vec3,
        fall_distance: f32,
    },
    PlayerSwim {
        player: PlayerRef,
    },
    PlayerSprint {
        player: PlayerRef,
        sprinting: bool,
    },
    PlayerSneak {
        player: PlayerRef,
        sneaking: bool,
    },
    PlayerVehicleEnter {
        player: PlayerRef,
        vehicle: EntityRef,
    },
    PlayerVehicleExit {
        player: PlayerRef,
        vehicle: EntityRef,
    },

    // ---- Player combat / health ----
    PlayerDamage {
        player: PlayerRef,
        amount: f32,
        source: DamageSource,
        cancel: bool,
    },
    PlayerHeal {
        player: PlayerRef,
        amount: f32,
    },
    PlayerHealthChange {
        player: PlayerRef,
        before: f32,
        after: f32,
    },
    PlayerFoodChange {
        player: PlayerRef,
        before: u32,
        after: u32,
    },
    PlayerFoodExhaustion {
        player: PlayerRef,
        exhaustion: f32,
    },
    PlayerStarvation {
        player: PlayerRef,
    },
    PlayerDrown {
        player: PlayerRef,
    },
    PlayerSuffocate {
        player: PlayerRef,
    },
    PlayerFreeze {
        player: PlayerRef,
    },
    PlayerLightning {
        player: PlayerRef,
    },
    PlayerXpChange {
        player: PlayerRef,
        before: f32,
        after: f32,
        level: u32,
    },
    PlayerLevelUp {
        player: PlayerRef,
        level: u32,
    },
    PlayerGamemodeChange {
        player: PlayerRef,
        before: u32,
        after: u32,
    },
    PlayerGamemodeSurvival {
        player: PlayerRef,
    },
    PlayerGamemodeCreative {
        player: PlayerRef,
    },
    PlayerGamemodeAdventure {
        player: PlayerRef,
    },
    PlayerGamemodeSpectator {
        player: PlayerRef,
    },

    // ---- Player interaction ----
    PlayerChat {
        player: PlayerRef,
        message: String,
        cancel: bool,
    },
    PlayerCommand {
        player: PlayerRef,
        command: String,
        args: Vec<String>,
        cancel: bool,
    },
    PlayerInteract {
        player: PlayerRef,
        target: EntityRef,
        hand: u8,
        cancel: bool,
    },
    PlayerInteractBlock {
        player: PlayerRef,
        pos: BlockPos,
        block: BlockState,
        hand: u8,
        cancel: bool,
    },
    PlayerInteractItem {
        player: PlayerRef,
        item: ItemStack,
        hand: u8,
        cancel: bool,
    },
    PlayerAttack {
        player: PlayerRef,
        target: EntityRef,
        cancel: bool,
    },
    PlayerSwing {
        player: PlayerRef,
        hand: u8,
    },
    PlayerItemUse {
        player: PlayerRef,
        item: ItemStack,
        hand: u8,
        cancel: bool,
    },
    PlayerItemDrop {
        player: PlayerRef,
        item: ItemStack,
        drop_all: bool,
    },
    PlayerItemPickup {
        player: PlayerRef,
        item: ItemStack,
    },
    PlayerItemConsume {
        player: PlayerRef,
        item: ItemStack,
    },
    PlayerBrewing {
        player: PlayerRef,
        item: ItemStack,
    },
    PlayerFishing {
        player: PlayerRef,
        item: ItemStack,
    },
    PlayerTabComplete {
        player: PlayerRef,
        text: String,
        cancel: bool,
    },

    // ---- Player inventory ----
    PlayerInventoryOpen {
        player: PlayerRef,
        window_id: u32,
    },
    PlayerInventoryClose {
        player: PlayerRef,
        window_id: u32,
    },
    PlayerInventoryClick {
        player: PlayerRef,
        slot: i16,
        item: ItemStack,
        cancel: bool,
    },
    PlayerHotbarSwitch {
        player: PlayerRef,
        slot: u32,
    },
    PlayerCreativePick {
        player: PlayerRef,
        item: ItemStack,
    },
    PlayerAnvilRename {
        player: PlayerRef,
        name: String,
    },
    PlayerEnchant {
        player: PlayerRef,
        item: ItemStack,
        enchantment: String,
        level: u32,
    },
    PlayerAnvilRepair {
        player: PlayerRef,
        item: ItemStack,
    },
    PlayerGrindstone {
        player: PlayerRef,
        item: ItemStack,
    },
    PlayerStonecutter {
        player: PlayerRef,
        recipe: u32,
    },
    PlayerCartography {
        player: PlayerRef,
        item: ItemStack,
    },
    PlayerLoom {
        player: PlayerRef,
        item: ItemStack,
    },
    PlayerSmithing {
        player: PlayerRef,
        item: ItemStack,
    },
    PlayerTrade {
        player: PlayerRef,
        recipe: u32,
    },
    PlayerMerchantOffer {
        player: PlayerRef,
        offer: String,
    },
    PlayerRecipeBook {
        player: PlayerRef,
        recipe: String,
        book_type: u32,
    },

    // ---- Block ----
    BlockBreak {
        player: PlayerRef,
        pos: BlockPos,
        block: BlockState,
        cancel: bool,
    },
    BlockPlace {
        player: PlayerRef,
        pos: BlockPos,
        block: BlockState,
        cancel: bool,
    },
    BlockBreakStart {
        player: PlayerRef,
        pos: BlockPos,
        block: BlockState,
    },
    BlockBreakProgress {
        player: PlayerRef,
        pos: BlockPos,
        progress: f32,
    },
    BlockBreakCancel {
        player: PlayerRef,
        pos: BlockPos,
    },
    BlockBreakFinish {
        player: PlayerRef,
        pos: BlockPos,
        block: BlockState,
        drops: Vec<ItemStack>,
    },
    BlockPlaceMulti {
        player: PlayerRef,
        positions: Vec<BlockPos>,
        block: BlockState,
    },
    BlockInteract {
        player: PlayerRef,
        pos: BlockPos,
        block: BlockState,
        hand: u8,
        cancel: bool,
    },
    BlockRedstone {
        pos: BlockPos,
        power: u32,
    },
    BlockBurn {
        pos: BlockPos,
        block: BlockState,
    },
    BlockSpread {
        from: BlockPos,
        to: BlockPos,
        block: BlockState,
    },
    BlockDecay {
        pos: BlockPos,
        block: BlockState,
    },
    BlockGrow {
        pos: BlockPos,
        block: BlockState,
        stage: u32,
    },
    BlockIgnite {
        pos: BlockPos,
        block: BlockState,
    },
    BlockExtinguish {
        pos: BlockPos,
    },
    BlockExplode {
        pos: BlockPos,
        radius: f32,
        blocks: Vec<BlockPos>,
    },
    BlockPistonExtend {
        pos: BlockPos,
        direction: u32,
        blocks: Vec<BlockPos>,
    },
    BlockPistonRetract {
        pos: BlockPos,
        direction: u32,
    },
    BlockDispense {
        pos: BlockPos,
        item: ItemStack,
    },
    BlockDrop {
        pos: BlockPos,
        item: ItemStack,
    },
    BlockCraft {
        pos: BlockPos,
        item: ItemStack,
    },
    BlockSmelt {
        pos: BlockPos,
        item: ItemStack,
    },
    BlockFurnaceBurn {
        pos: BlockPos,
        fuel: ItemStack,
    },
    BlockBedExplode {
        pos: BlockPos,
    },
    BlockRespawnAnchor {
        pos: BlockPos,
    },
    BlockPortal {
        pos: BlockPos,
        to: String,
    },
    BlockEndPortal {
        pos: BlockPos,
    },
    BlockNetherPortal {
        pos: BlockPos,
    },
    BlockWaterFlow {
        pos: BlockPos,
        level: u32,
    },
    BlockLavaFlow {
        pos: BlockPos,
        level: u32,
    },
    BlockLiquidMix {
        pos: BlockPos,
    },
    BlockIceMelt {
        pos: BlockPos,
    },
    BlockSnowMelt {
        pos: BlockPos,
    },
    BlockFarmlandTrample {
        pos: BlockPos,
    },
    BlockCropGrow {
        pos: BlockPos,
        stage: u32,
    },
    BlockCropHarvest {
        player: PlayerRef,
        pos: BlockPos,
        drops: Vec<ItemStack>,
    },
    BlockTreeGrow {
        pos: BlockPos,
        kind: String,
    },
    BlockLeafDecay {
        pos: BlockPos,
    },
    BlockSpawnerSpawn {
        pos: BlockPos,
        entity: EntityRef,
    },
    BlockConduit {
        pos: BlockPos,
        effect: String,
    },
    BlockBeaconActivate {
        pos: BlockPos,
    },
    BlockBeaconEffect {
        pos: BlockPos,
        effect: String,
    },
    BlockConduitEffect {
        pos: BlockPos,
        effect: String,
    },
    BlockComposter {
        pos: BlockPos,
        level: u32,
    },
    BlockCauldronFill {
        pos: BlockPos,
        liquid: String,
    },
    BlockCauldronEmpty {
        pos: BlockPos,
    },
    BlockBrewingStand {
        pos: BlockPos,
        item: ItemStack,
    },
    BlockNote {
        pos: BlockPos,
        instrument: String,
        note: u32,
    },
    BlockDrum {
        pos: BlockPos,
        note: u32,
    },

    // ---- Entity ----
    EntitySpawn {
        entity: EntityRef,
        pos: Vec3,
        kind: String,
    },
    EntityDespawn {
        entity: EntityRef,
        reason: String,
    },
    EntityDamage {
        entity: EntityRef,
        amount: f32,
        source: DamageSource,
        cancel: bool,
    },
    EntityDeath {
        entity: EntityRef,
        source: DamageSource,
        drops: Vec<ItemStack>,
    },
    EntityHeal {
        entity: EntityRef,
        amount: f32,
    },
    EntityMove {
        entity: EntityRef,
        from: Vec3,
        to: Vec3,
    },
    EntityTeleport {
        entity: EntityRef,
        to: Vec3,
    },
    EntityLook {
        entity: EntityRef,
        yaw: f32,
        pitch: f32,
    },
    EntityVelocity {
        entity: EntityRef,
        velocity: Vec3,
    },
    EntityKnockback {
        entity: EntityRef,
        velocity: Vec3,
    },
    EntityPush {
        entity: EntityRef,
        from: EntityRef,
        velocity: Vec3,
    },
    EntityCollide {
        entity: EntityRef,
        with: EntityRef,
    },
    EntityMount {
        entity: EntityRef,
        vehicle: EntityRef,
    },
    EntityDismount {
        entity: EntityRef,
        vehicle: EntityRef,
    },
    EntityRide {
        entity: EntityRef,
        vehicle: EntityRef,
    },
    EntityLeash {
        entity: EntityRef,
        holder: EntityRef,
    },
    EntityUnleash {
        entity: EntityRef,
    },
    EntityName {
        entity: EntityRef,
        name: String,
    },
    EntityCustomName {
        entity: EntityRef,
        name: String,
    },
    EntityGlowing {
        entity: EntityRef,
        glowing: bool,
    },
    EntityInvulnerable {
        entity: EntityRef,
        invulnerable: bool,
    },
    EntityNoGravity {
        entity: EntityRef,
        no_gravity: bool,
    },
    EntitySilent {
        entity: EntityRef,
        silent: bool,
    },
    EntityFire {
        entity: EntityRef,
        ticks: u32,
    },
    EntityExtinguish {
        entity: EntityRef,
    },
    EntityFreeze {
        entity: EntityRef,
        ticks: u32,
    },
    EntityUnfreeze {
        entity: EntityRef,
    },
    EntityPotion {
        entity: EntityRef,
        effect: String,
        duration: u32,
        amplifier: u32,
    },
    EntityEffectRemove {
        entity: EntityRef,
        effect: String,
    },
    EntityAi {
        entity: EntityRef,
        ai: bool,
    },
    EntityTarget {
        entity: EntityRef,
        target: EntityRef,
    },
    EntityPathfind {
        entity: EntityRef,
        to: Vec3,
    },
    EntityTempt {
        entity: EntityRef,
        player: PlayerRef,
        item: ItemStack,
    },
    EntityBreed {
        entity: EntityRef,
        partner: EntityRef,
    },
    EntityMilk {
        player: PlayerRef,
        entity: EntityRef,
    },
    EntityShear {
        player: PlayerRef,
        entity: EntityRef,
        drops: Vec<ItemStack>,
    },
    EntityTame {
        player: PlayerRef,
        entity: EntityRef,
    },
    EntityFeed {
        player: PlayerRef,
        entity: EntityRef,
        item: ItemStack,
    },
    EntityCatchFish {
        player: PlayerRef,
        entity: EntityRef,
        item: ItemStack,
    },
    EntityPickup {
        entity: EntityRef,
        item: ItemStack,
    },
    EntityArrowHit {
        entity: EntityRef,
        target: EntityRef,
        damage: f32,
    },
    EntityTrident {
        entity: EntityRef,
        target: EntityRef,
    },
    EntityFireball {
        entity: EntityRef,
        target: Vec3,
    },
    EntityWitherSkull {
        entity: EntityRef,
        target: Vec3,
    },
    EntityDragonFireball {
        entity: EntityRef,
        target: Vec3,
    },
    EntityEgg {
        entity: EntityRef,
        target: Vec3,
    },
    EntitySnowball {
        entity: EntityRef,
        target: Vec3,
    },
    EntityEnderPearl {
        player: PlayerRef,
        to: Vec3,
    },
    EntityEyeOfEnder {
        entity: EntityRef,
        target: Vec3,
    },
    EntityBoat {
        entity: EntityRef,
        kind: String,
    },
    EntityMinecart {
        entity: EntityRef,
        kind: String,
    },
    EntityChestMinecart {
        entity: EntityRef,
    },
    EntityFurnaceMinecart {
        entity: EntityRef,
    },
    EntityHopperMinecart {
        entity: EntityRef,
    },
    EntityTntMinecart {
        entity: EntityRef,
    },
    EntitySpawnerMinecart {
        entity: EntityRef,
    },
    EntityCommandMinecart {
        entity: EntityRef,
    },

    // ---- World ----
    WorldLoad {
        world: String,
    },
    WorldUnload {
        world: String,
    },
    WorldSave {
        world: String,
    },
    WorldTick {
        world: String,
        delta_ms: u32,
    },
    WorldTimeSet {
        world: String,
        time: i64,
    },
    WorldWeather {
        world: String,
        weather: String,
        duration: u32,
    },
    WorldThunder {
        world: String,
        thunder: bool,
    },
    WorldDifficulty {
        world: String,
        difficulty: u32,
    },
    WorldGameRule {
        world: String,
        rule: String,
        value: String,
    },
    WorldSpawnSet {
        world: String,
        pos: BlockPos,
    },
    WorldBorderSize {
        world: String,
        size: f64,
    },
    WorldBorderCenter {
        world: String,
        x: f64,
        z: f64,
    },
    WorldChunkLoad {
        world: String,
        chunk_x: i32,
        chunk_z: i32,
    },
    WorldChunkUnload {
        world: String,
        chunk_x: i32,
        chunk_z: i32,
    },
    WorldChunkGenerate {
        world: String,
        chunk_x: i32,
        chunk_z: i32,
    },
    WorldChunkPopulate {
        world: String,
        chunk_x: i32,
        chunk_z: i32,
    },
    WorldStructureGenerate {
        world: String,
        structure: String,
        pos: BlockPos,
    },
    WorldExplosion {
        world: String,
        pos: Vec3,
        radius: f32,
    },
    WorldLightning {
        world: String,
        pos: Vec3,
    },
    WorldDespawn {
        world: String,
        entity: EntityRef,
    },
    WorldSpawn {
        world: String,
        entity: EntityRef,
        pos: Vec3,
    },

    // ---- Server ----
    ServerStart {
        motd: String,
        max_players: u32,
    },
    ServerStop {
        reason: String,
    },
    ServerTick {
        delta_ms: u32,
        tps: f32,
    },
    ServerTickStart {
        tick: u64,
    },
    ServerTickEnd {
        tick: u64,
        duration_ns: u64,
    },
    ServerPluginLoad {
        plugin: String,
        version: String,
    },
    ServerPluginEnable {
        plugin: String,
    },
    ServerPluginDisable {
        plugin: String,
    },
    ServerCommand {
        sender: CommandSender,
        command: String,
        args: Vec<String>,
        cancel: bool,
    },
    ServerConsole {
        line: String,
    },
    ServerTabComplete {
        sender: CommandSender,
        text: String,
        cancel: bool,
    },
    ServerScriptLoad {
        script: String,
    },
    ServerScriptReload {
        script: String,
    },
    ServerScriptUnload {
        script: String,
    },
    ServerScriptError {
        script: String,
        error: String,
    },
    ServerBroadcast {
        message: String,
    },
    ServerOps {
        player: PlayerRef,
    },
    ServerWhitelist {
        enabled: bool,
    },
    ServerOnlineMode {
        enabled: bool,
    },
    ServerPvp {
        enabled: bool,
    },
    ServerMotd {
        motd: String,
    },
    ServerMaxPlayers {
        max: u32,
    },
    ServerViewDistance {
        distance: u32,
    },
    ServerSimulationDistance {
        distance: u32,
    },
    ServerEntityBroadcastRange {
        range: f64,
    },
    ServerMergeRadius {
        radius: f64,
    },
    ServerTickTimeout {
        timeout: u32,
    },
    ServerNetworkCompression {
        threshold: u32,
    },

    // ---- Network ----
    NetworkConnect {
        player: PlayerRef,
        ip: String,
        port: u32,
    },
    NetworkDisconnect {
        player: PlayerRef,
        reason: String,
    },
    NetworkLogin {
        player: PlayerRef,
    },
    NetworkLogout {
        player: PlayerRef,
    },
    NetworkPing {
        player: PlayerRef,
        latency: i64,
    },
    NetworkPacket {
        player: PlayerRef,
        packet_id: u32,
        size: u32,
    },
    NetworkPacketIn {
        player: PlayerRef,
        packet_id: u32,
    },
    NetworkPacketOut {
        player: PlayerRef,
        packet_id: u32,
    },
    NetworkChunkBatch {
        player: PlayerRef,
        chunks: u32,
    },
    NetworkKeepAlive {
        player: PlayerRef,
        timeout: bool,
    },
    NetworkTimeout {
        player: PlayerRef,
    },
    NetworkKick {
        player: PlayerRef,
        reason: String,
    },
    NetworkEncryption {
        player: PlayerRef,
        enabled: bool,
    },
    NetworkCompression {
        player: PlayerRef,
        threshold: u32,
    },
    NetworkProxy {
        player: PlayerRef,
        proxy: String,
    },

    // ---- Chat ----
    ChatGlobal {
        sender: PlayerRef,
        message: String,
        cancel: bool,
    },
    ChatLocal {
        sender: PlayerRef,
        message: String,
        radius: f64,
        cancel: bool,
    },
    ChatWhisper {
        sender: PlayerRef,
        target: PlayerRef,
        message: String,
        cancel: bool,
    },
    ChatTeam {
        sender: PlayerRef,
        team: String,
        message: String,
        cancel: bool,
    },
    ChatShout {
        sender: PlayerRef,
        message: String,
        cancel: bool,
    },
    ChatFilter {
        sender: PlayerRef,
        message: String,
        filtered: String,
        cancel: bool,
    },
    ChatFormat {
        sender: PlayerRef,
        message: String,
        format: String,
    },
    ChatDeath {
        player: PlayerRef,
        message: String,
    },
    ChatJoin {
        player: PlayerRef,
        message: String,
    },
    ChatLeave {
        player: PlayerRef,
        message: String,
    },

    // ---- Custom (script-defined) ----
    Custom {
        name: String,
        data: serde_json::Value,
    },

    // ---- Extended: player interaction (right/left click, drops, swaps) ----
    PlayerRightClick {
        player: PlayerRef,
        hand: u8,
        cancel: bool,
    },
    PlayerLeftClick {
        player: PlayerRef,
        hand: u8,
        cancel: bool,
    },
    PlayerMiddleClick {
        player: PlayerRef,
        target: EntityRef,
    },
    PlayerDropGround {
        player: PlayerRef,
        item: ItemStack,
        pos: Vec3,
    },
    PlayerDropInventory {
        player: PlayerRef,
        slot: i16,
        item: ItemStack,
    },
    PlayerSwapHands {
        player: PlayerRef,
        cancel: bool,
    },
    PlayerSwapItems {
        player: PlayerRef,
        slot_a: i16,
        slot_b: i16,
    },
    PlayerPickBlock {
        player: PlayerRef,
        pos: BlockPos,
        block: BlockState,
    },
    PlayerPlaceBlock {
        player: PlayerRef,
        pos: BlockPos,
        block: BlockState,
        cancel: bool,
    },
    PlayerBreakBlock {
        player: PlayerRef,
        pos: BlockPos,
        block: BlockState,
        cancel: bool,
    },
    PlayerUseBlock {
        player: PlayerRef,
        pos: BlockPos,
        block: BlockState,
        cancel: bool,
    },
    PlayerAttackBlock {
        player: PlayerRef,
        pos: BlockPos,
        block: BlockState,
        cancel: bool,
    },
    PlayerClickBlock {
        player: PlayerRef,
        pos: BlockPos,
        button: u32,
        cancel: bool,
    },
    PlayerLook {
        player: PlayerRef,
        yaw: f32,
        pitch: f32,
    },
    PlayerGlide {
        player: PlayerRef,
        gliding: bool,
    },
    PlayerFly {
        player: PlayerRef,
        flying: bool,
    },
    PlayerWaterEnter {
        player: PlayerRef,
    },
    PlayerWaterExit {
        player: PlayerRef,
    },
    PlayerLavaEnter {
        player: PlayerRef,
    },
    PlayerPortalEnter {
        player: PlayerRef,
        to: String,
    },
    PlayerDimensionChange {
        player: PlayerRef,
        from: String,
        to: String,
    },
    PlayerAbsorption {
        player: PlayerRef,
        amount: f32,
    },
    PlayerSaturationChange {
        player: PlayerRef,
        before: f32,
        after: f32,
    },
    PlayerCombo {
        player: PlayerRef,
        count: u32,
    },
    PlayerCriticalHit {
        player: PlayerRef,
        target: EntityRef,
    },
    PlayerSweep {
        player: PlayerRef,
        target: EntityRef,
    },
    PlayerShieldBlock {
        player: PlayerRef,
        damage: f32,
    },
    PlayerArmorChange {
        player: PlayerRef,
        slot: u32,
        item: ItemStack,
    },
    PlayerOffhandChange {
        player: PlayerRef,
        item: ItemStack,
    },
    PlayerMainhandChange {
        player: PlayerRef,
        item: ItemStack,
    },
    PlayerSlotClick {
        player: PlayerRef,
        slot: i16,
        button: u8,
        mode: u32,
        cancel: bool,
    },
    PlayerDrag {
        player: PlayerRef,
        slots: Vec<i16>,
        cancel: bool,
    },
    PlayerCreativeDrop {
        player: PlayerRef,
        slot: i16,
        item: ItemStack,
    },
    PlayerCreativeSet {
        player: PlayerRef,
        slot: i16,
        item: ItemStack,
    },
    PlayerCraft {
        player: PlayerRef,
        recipe: u32,
        item: ItemStack,
        cancel: bool,
    },
    PlayerSmelt {
        player: PlayerRef,
        item: ItemStack,
        result: ItemStack,
    },
    PlayerEnchantItem {
        player: PlayerRef,
        item: ItemStack,
        enchantment: String,
        level: u32,
        cancel: bool,
    },
    PlayerRenameItem {
        player: PlayerRef,
        item: ItemStack,
        name: String,
    },
    PlayerRepairItem {
        player: PlayerRef,
        item: ItemStack,
        material: ItemStack,
    },
    PlayerBookWrite {
        player: PlayerRef,
        title: String,
        pages: Vec<String>,
    },
    PlayerBookSign {
        player: PlayerRef,
        title: String,
        author: String,
    },
    PlayerNameTag {
        player: PlayerRef,
        entity: EntityRef,
        name: String,
    },
    PlayerBucketFill {
        player: PlayerRef,
        liquid: String,
        pos: BlockPos,
    },
    PlayerBucketEmpty {
        player: PlayerRef,
        liquid: String,
        pos: BlockPos,
    },
    PlayerEat {
        player: PlayerRef,
        item: ItemStack,
    },
    PlayerDrink {
        player: PlayerRef,
        item: ItemStack,
    },
    PlayerThrow {
        player: PlayerRef,
        item: ItemStack,
        velocity: Vec3,
    },
    PlayerShoot {
        player: PlayerRef,
        item: ItemStack,
        velocity: Vec3,
    },
    PlayerChargeBow {
        player: PlayerRef,
        charge: f32,
    },
    PlayerReleaseBow {
        player: PlayerRef,
        charge: f32,
    },
    PlayerFirework {
        player: PlayerRef,
        flight: u32,
    },
    PlayerElytra {
        player: PlayerRef,
        gliding: bool,
    },
    PlayerRiptide {
        player: PlayerRef,
        trident: bool,
    },
    PlayerSoulSpeed {
        player: PlayerRef,
        speed: f32,
    },

    // ---- Extended: entity spawning & mobs ----
    EntitySpawnMob {
        entity: EntityRef,
        kind: String,
        pos: Vec3,
        reason: String,
    },
    EntitySpawnBaby {
        entity: EntityRef,
        parent: EntityRef,
    },
    EntitySpawnItem {
        entity: EntityRef,
        item: ItemStack,
        pos: Vec3,
    },
    EntitySpawnXp {
        entity: EntityRef,
        amount: u32,
        pos: Vec3,
    },
    EntitySpawnTnt {
        entity: EntityRef,
        pos: Vec3,
        fuse: u32,
    },
    EntitySpawnFallingBlock {
        entity: EntityRef,
        block: BlockState,
        pos: Vec3,
    },
    EntityZombify {
        entity: EntityRef,
    },
    EntityConvert {
        entity: EntityRef,
        to: String,
    },
    EntitySlimeSplit {
        entity: EntityRef,
        count: u32,
    },
    EntityBeeSting {
        entity: EntityRef,
        target: EntityRef,
    },
    EntityWolfTame {
        player: PlayerRef,
        entity: EntityRef,
    },
    EntityCatTame {
        player: PlayerRef,
        entity: EntityRef,
    },
    EntityHorseTame {
        player: PlayerRef,
        entity: EntityRef,
    },
    EntityParrotTame {
        player: PlayerRef,
        entity: EntityRef,
    },
    EntityFoxTrust {
        player: PlayerRef,
        entity: EntityRef,
    },
    EntityAllay {
        entity: EntityRef,
        item: ItemStack,
    },
    EntityWarden {
        entity: EntityRef,
        anger: u32,
    },
    EntityShulkerBullet {
        entity: EntityRef,
        target: Vec3,
    },
    EntityArrow {
        entity: EntityRef,
        target: Vec3,
    },
    EntitySpectralArrow {
        entity: EntityRef,
        target: EntityRef,
    },
    EntityTridentHit {
        entity: EntityRef,
        target: EntityRef,
    },
    EntityItemFrame {
        entity: EntityRef,
        item: ItemStack,
        pos: BlockPos,
    },
    EntityPainting {
        entity: EntityRef,
        motive: String,
        pos: BlockPos,
    },
    EntityArmorStand {
        entity: EntityRef,
        pose: String,
    },
    EntityEvokerFangs {
        entity: EntityRef,
        pos: BlockPos,
    },
    EntityAreaEffectCloud {
        entity: EntityRef,
        effect: String,
        radius: f32,
    },
    EntityTnt {
        entity: EntityRef,
        fuse: u32,
    },
    EntityLeashKnot {
        entity: EntityRef,
        pos: BlockPos,
    },
    EntityDragonPhase {
        entity: EntityRef,
        phase: u32,
    },
    EntityWitherHealth {
        entity: EntityRef,
        health: f32,
    },
    EntityDragonEgg {
        entity: EntityRef,
    },
    EntityEndCrystal {
        entity: EntityRef,
        pos: BlockPos,
    },
    EntityBee {
        entity: EntityRef,
        pollinating: bool,
    },
    EntityPanda {
        entity: EntityRef,
        gene: String,
    },
    EntityFox {
        entity: EntityRef,
        kind: String,
    },
    EntityWolf {
        entity: EntityRef,
        tamed: bool,
    },
    EntityCat {
        entity: EntityRef,
        kind: String,
    },
    EntityLlama {
        entity: EntityRef,
        carpet: String,
    },
    EntityHorse {
        entity: EntityRef,
        color: String,
        style: String,
    },
    EntityPig {
        entity: EntityRef,
        saddle: bool,
    },
    EntitySheep {
        entity: EntityRef,
        color: String,
        sheared: bool,
    },
    EntityRabbit {
        entity: EntityRef,
        kind: String,
    },
    EntityTurtle {
        entity: EntityRef,
        egg: bool,
    },
    EntityTurtleEgg {
        entity: EntityRef,
        pos: BlockPos,
    },
    EntityChicken {
        entity: EntityRef,
        egg: bool,
    },
    EntityCow {
        entity: EntityRef,
    },
    EntityGoat {
        entity: EntityRef,
    },
    EntityCamel {
        entity: EntityRef,
    },
    EntitySniffer {
        entity: EntityRef,
    },
    EntityArmadillo {
        entity: EntityRef,
    },
    EntityBreeze {
        entity: EntityRef,
    },
    EntityCreaking {
        entity: EntityRef,
    },
    EntityFrog {
        entity: EntityRef,
    },
    EntityTadpole {
        entity: EntityRef,
    },
    EntityAxolotl {
        entity: EntityRef,
    },
    EntityVillager {
        entity: EntityRef,
        profession: String,
    },
    EntityWanderingTrader {
        entity: EntityRef,
    },
    EntityPillager {
        entity: EntityRef,
    },
    EntityVindicator {
        entity: EntityRef,
    },
    EntityEvoker {
        entity: EntityRef,
    },
    EntityRavager {
        entity: EntityRef,
    },
    EntityPhantom {
        entity: EntityRef,
    },
    EntityShulker {
        entity: EntityRef,
    },
    EntityGuardian {
        entity: EntityRef,
    },
    EntityElderGuardian {
        entity: EntityRef,
    },
    EntityVex {
        entity: EntityRef,
    },
    EntityAllayGive {
        player: PlayerRef,
        entity: EntityRef,
        item: ItemStack,
    },
    EntityGolem {
        entity: EntityRef,
    },
    EntityPiglin {
        entity: EntityRef,
    },
    EntityPiglinBrute {
        entity: EntityRef,
    },
    EntityHoglin {
        entity: EntityRef,
    },
    EntityZoglin {
        entity: EntityRef,
    },
    EntityStrider {
        entity: EntityRef,
    },
    EntityMooshroom {
        entity: EntityRef,
    },
    EntityGhast {
        entity: EntityRef,
    },
    EntityBlaze {
        entity: EntityRef,
    },
    EntityWitherSkeleton {
        entity: EntityRef,
    },
    EntityDolphin {
        entity: EntityRef,
    },
    EntityPolarBear {
        entity: EntityRef,
    },
    EntityOcelot {
        entity: EntityRef,
    },
    EntityBat {
        entity: EntityRef,
    },
    EntityCod {
        entity: EntityRef,
    },
    EntitySalmon {
        entity: EntityRef,
    },
    EntityPufferfish {
        entity: EntityRef,
    },
    EntityTropicalFish {
        entity: EntityRef,
    },
    EntitySquid {
        entity: EntityRef,
    },
    EntityGlowSquid {
        entity: EntityRef,
    },
    EntityDolphinJump {
        entity: EntityRef,
    },

    // ---- Extended: block mechanics ----
    BlockNoteBlock {
        pos: BlockPos,
        instrument: String,
        note: u32,
        powered: bool,
    },
    BlockPiston {
        pos: BlockPos,
        extended: bool,
        sticky: bool,
    },
    BlockDispenser {
        pos: BlockPos,
        facing: u32,
    },
    BlockDropper {
        pos: BlockPos,
        facing: u32,
    },
    BlockObserver {
        pos: BlockPos,
        powered: bool,
    },
    BlockHopper {
        pos: BlockPos,
        facing: u32,
    },
    BlockComparator {
        pos: BlockPos,
        mode: u32,
        powered: bool,
    },
    BlockRepeater {
        pos: BlockPos,
        delay: u32,
        powered: bool,
    },
    BlockRedstoneLamp {
        pos: BlockPos,
        lit: bool,
    },
    BlockRedstoneTorch {
        pos: BlockPos,
        lit: bool,
    },
    BlockLever {
        pos: BlockPos,
        powered: bool,
    },
    BlockButton {
        pos: BlockPos,
        pressed: bool,
    },
    BlockPressurePlate {
        pos: BlockPos,
        pressed: bool,
    },
    BlockTripwire {
        pos: BlockPos,
        triggered: bool,
    },
    BlockTripwireHook {
        pos: BlockPos,
        powered: bool,
    },
    BlockDaylightDetector {
        pos: BlockPos,
        power: u32,
    },
    BlockSculkSensor {
        pos: BlockPos,
        active: bool,
    },
    BlockCalibratedSculkSensor {
        pos: BlockPos,
        frequency: u32,
    },
    BlockTarget {
        pos: BlockPos,
        power: u32,
    },
    BlockRedstoneWire {
        pos: BlockPos,
        power: u32,
    },
    BlockDoor {
        pos: BlockPos,
        open: bool,
        powered: bool,
    },
    BlockTrapdoor {
        pos: BlockPos,
        open: bool,
    },
    BlockFenceGate {
        pos: BlockPos,
        open: bool,
    },
    BlockBell {
        pos: BlockPos,
        ringing: bool,
    },
    BlockLectern {
        pos: BlockPos,
        book: ItemStack,
        page: u32,
    },
    BlockJukebox {
        pos: BlockPos,
        record: ItemStack,
    },
    BlockEnchantingTable {
        pos: BlockPos,
    },
    BlockAnvil {
        pos: BlockPos,
        damage: u32,
    },
    BlockFurnace {
        pos: BlockPos,
        lit: bool,
    },
    BlockSmoker {
        pos: BlockPos,
        lit: bool,
    },
    BlockBlastFurnace {
        pos: BlockPos,
        lit: bool,
    },
    BlockCampfire {
        pos: BlockPos,
        lit: bool,
    },
    BlockSoulCampfire {
        pos: BlockPos,
        lit: bool,
    },
    BlockBeacon {
        pos: BlockPos,
        tier: u32,
    },
    BlockConduitActive {
        pos: BlockPos,
        active: bool,
    },
    BlockEndPortalFrame {
        pos: BlockPos,
        eye: bool,
    },
    BlockSculk {
        pos: BlockPos,
    },
    BlockSculkVein {
        pos: BlockPos,
    },
    BlockSculkCatalyst {
        pos: BlockPos,
    },
    BlockSculkShrieker {
        pos: BlockPos,
        shrieking: bool,
    },
    BlockReinforcedDeepslate {
        pos: BlockPos,
    },
    BlockBuddingAmethyst {
        pos: BlockPos,
    },
    BlockAmethystCluster {
        pos: BlockPos,
        stage: u32,
    },
    BlockPointedDripstone {
        pos: BlockPos,
        thickness: u32,
    },
    BlockDripstone {
        pos: BlockPos,
    },
    BlockMoss {
        pos: BlockPos,
    },
    BlockAzalea {
        pos: BlockPos,
    },
    BlockFloweringAzalea {
        pos: BlockPos,
    },
    BlockMangroveRoots {
        pos: BlockPos,
    },
    BlockMud {
        pos: BlockPos,
    },
    BlockMuddyMangroveRoots {
        pos: BlockPos,
    },
    BlockCherryLeaves {
        pos: BlockPos,
    },
    BlockPaleOak {
        pos: BlockPos,
    },
    BlockCreakingHeart {
        pos: BlockPos,
        active: bool,
    },
    BlockTuff {
        pos: BlockPos,
    },
    BlockCopper {
        pos: BlockPos,
        oxidation: String,
    },
    BlockCopperBulb {
        pos: BlockPos,
        lit: bool,
    },
    BlockCopperGrate {
        pos: BlockPos,
    },
    BlockCopperDoor {
        pos: BlockPos,
        open: bool,
    },
    BlockCopperTrapdoor {
        pos: BlockPos,
        open: bool,
    },
    BlockCrafter {
        pos: BlockPos,
        crafting: bool,
    },
    BlockTrialSpawner {
        pos: BlockPos,
        state: String,
    },
    BlockVault {
        pos: BlockPos,
        state: String,
    },
    BlockHeavyCore {
        pos: BlockPos,
    },
    BlockMaceSmash {
        pos: BlockPos,
        damage: f32,
    },
    BlockWindCharge {
        pos: BlockPos,
    },
    BlockBogged {
        pos: BlockPos,
    },
    BlockBreezeWind {
        pos: BlockPos,
    },
    BlockSponge {
        pos: BlockPos,
        wet: bool,
    },
    BlockIce {
        pos: BlockPos,
    },
    BlockBlueIce {
        pos: BlockPos,
    },
    BlockSnowLayer {
        pos: BlockPos,
        layers: u32,
    },
    BlockPowderSnow {
        pos: BlockPos,
    },
    BlockMagma {
        pos: BlockPos,
    },
    BlockSoulSand {
        pos: BlockPos,
    },
    BlockSoulSoil {
        pos: BlockPos,
    },
    BlockFarmland {
        pos: BlockPos,
        moisture: u32,
    },
    BlockWheat {
        pos: BlockPos,
        age: u32,
    },
    BlockCarrots {
        pos: BlockPos,
        age: u32,
    },
    BlockPotatoes {
        pos: BlockPos,
        age: u32,
    },
    BlockBeetroots {
        pos: BlockPos,
        age: u32,
    },
    BlockNetherWart {
        pos: BlockPos,
        age: u32,
    },
    BlockPumpkin {
        pos: BlockPos,
    },
    BlockMelon {
        pos: BlockPos,
    },
    BlockCactus {
        pos: BlockPos,
        age: u32,
    },
    BlockSugarCane {
        pos: BlockPos,
        age: u32,
    },
    BlockBamboo {
        pos: BlockPos,
        age: u32,
    },
    BlockKelp {
        pos: BlockPos,
        age: u32,
    },
    BlockSeagrass {
        pos: BlockPos,
    },
    BlockCoral {
        pos: BlockPos,
        kind: String,
    },
    BlockCoralFan {
        pos: BlockPos,
        kind: String,
    },
    BlockLeaves {
        pos: BlockPos,
        persistent: bool,
    },
    BlockSapling {
        pos: BlockPos,
        stage: u32,
    },
    BlockWood {
        pos: BlockPos,
        axis: String,
    },

    // ---- Extended: world / structures / weather ----
    WorldBiomeChange {
        world: String,
        pos: BlockPos,
        from: String,
        to: String,
    },
    WorldTemperature {
        world: String,
        pos: BlockPos,
        temp: f32,
    },
    WorldHumidity {
        world: String,
        pos: BlockPos,
        humidity: f32,
    },
    WorldRaidStart {
        world: String,
        pos: BlockPos,
        wave: u32,
    },
    WorldRaidWave {
        world: String,
        wave: u32,
        bad_omen: bool,
    },
    WorldRaidEnd {
        world: String,
        victory: bool,
    },
    WorldPatrolSpawn {
        world: String,
        pos: Vec3,
    },
    WorldWanderingTrader {
        world: String,
        entity: EntityRef,
    },
    WorldTrialChamber {
        world: String,
        pos: BlockPos,
    },
    WorldStronghold {
        world: String,
        pos: BlockPos,
    },
    WorldMineshaft {
        world: String,
        pos: BlockPos,
    },
    WorldVillage {
        world: String,
        pos: BlockPos,
    },
    WorldTemple {
        world: String,
        pos: BlockPos,
    },
    WorldMonument {
        world: String,
        pos: BlockPos,
    },
    WorldMansion {
        world: String,
        pos: BlockPos,
    },
    WorldFortress {
        world: String,
        pos: BlockPos,
    },
    WorldEndCity {
        world: String,
        pos: BlockPos,
    },
    WorldBastion {
        world: String,
        pos: BlockPos,
    },
    WorldShipwreck {
        world: String,
        pos: BlockPos,
    },
    WorldRuins {
        world: String,
        pos: BlockPos,
    },
    WorldDesertPyramid {
        world: String,
        pos: BlockPos,
    },
    WorldJungleTemple {
        world: String,
        pos: BlockPos,
    },
    WorldIgloo {
        world: String,
        pos: BlockPos,
    },
    WorldOceanRuins {
        world: String,
        pos: BlockPos,
    },
    WorldWoodlandMansion {
        world: String,
        pos: BlockPos,
    },
    WorldAncientCity {
        world: String,
        pos: BlockPos,
    },
    WorldTrialChambers {
        world: String,
        pos: BlockPos,
    },
    WorldPillagerOutpost {
        world: String,
        pos: BlockPos,
    },
    WorldNetherFortress {
        world: String,
        pos: BlockPos,
    },
    WorldNetherBastion {
        world: String,
        pos: BlockPos,
    },
    WorldTimeDay {
        world: String,
    },
    WorldTimeNight {
        world: String,
    },
    WorldTimeNoon {
        world: String,
    },
    WorldTimeMidnight {
        world: String,
    },
    WorldDay {
        world: String,
        day: i64,
    },
    WorldFullMoon {
        world: String,
    },
    WorldNewMoon {
        world: String,
    },
    WorldWeatherClear {
        world: String,
    },
    WorldWeatherRain {
        world: String,
    },
    WorldWeatherThunder {
        world: String,
    },
    WorldRainStart {
        world: String,
    },
    WorldRainStop {
        world: String,
    },
    WorldThunderStart {
        world: String,
    },
    WorldThunderStop {
        world: String,
    },
    WorldSnow {
        world: String,
        pos: BlockPos,
    },
    WorldFog {
        world: String,
        density: f32,
    },
    WorldAmbient {
        world: String,
        sound: String,
        pos: BlockPos,
    },
    WorldChunkTick {
        world: String,
        chunk_x: i32,
        chunk_z: i32,
    },
    WorldRandomTick {
        world: String,
        pos: BlockPos,
        block: BlockState,
    },
    WorldScheduledTick {
        world: String,
        pos: BlockPos,
        block: BlockState,
        delay: u32,
    },
    WorldFluidTick {
        world: String,
        pos: BlockPos,
        fluid: String,
    },

    // ---- Extended: server / scoreboard / bossbar / title ----
    ServerTps {
        tps: f32,
    },
    ServerMspt {
        mspt: f32,
    },
    ServerTickTime {
        ns: u64,
    },
    ServerAutosave {
        interval: u32,
    },
    ServerBackup {
        world: String,
    },
    ServerReload {
        plugin: String,
    },
    ServerRestart {
        reason: String,
    },
    ServerShutdown {
        reason: String,
    },
    ServerScriptHotReload {
        script: String,
    },
    ServerPluginHotReload {
        plugin: String,
    },
    ServerResourcePack {
        url: String,
        hash: String,
    },
    ServerResourcePackRemove {},
    ServerTablistHeader {
        header: String,
    },
    ServerTablistFooter {
        footer: String,
    },
    ServerBossbarAdd {
        id: String,
        title: String,
        color: String,
        style: String,
    },
    ServerBossbarRemove {
        id: String,
    },
    ServerBossbarSet {
        id: String,
        health: f32,
    },
    ServerTitle {
        player: PlayerRef,
        title: String,
        sub: String,
        fade_in: u32,
        stay: u32,
        fade_out: u32,
    },
    ServerActionBar {
        player: PlayerRef,
        text: String,
    },
    ServerSubtitle {
        player: PlayerRef,
        text: String,
    },
    ServerBroadcastTitle {
        title: String,
    },
    ServerBroadcastActionBar {
        text: String,
    },
    ServerScoreboardObjective {
        name: String,
        display: String,
        kind: String,
    },
    ServerScoreboardScore {
        entity: String,
        objective: String,
        value: u32,
    },
    ServerScoreboardDisplay {
        slot: u32,
        objective: String,
    },
    ServerScoreboardRemove {
        objective: String,
    },
    ServerTeamCreate {
        team: String,
        display: String,
    },
    ServerTeamRemove {
        team: String,
    },
    ServerTeamJoin {
        team: String,
        player: PlayerRef,
    },
    ServerTeamLeave {
        team: String,
        player: PlayerRef,
    },
    ServerTeamColor {
        team: String,
        color: String,
    },
    ServerTeamPrefix {
        team: String,
        prefix: String,
    },
    ServerTeamSuffix {
        team: String,
        suffix: String,
    },
    ServerTablistPlayer {
        player: PlayerRef,
        action: String,
    },
    ServerPlayerList {
        player: PlayerRef,
        gamemode: u32,
        latency: u32,
        display: String,
    },
    ServerSignedChat {
        player: PlayerRef,
        message: String,
        signature: Vec<u8>,
    },
    ServerDecoratedChat {
        player: PlayerRef,
        message: String,
        format: String,
    },
    ServerFilteredChat {
        player: PlayerRef,
        message: String,
        filtered: String,
    },
    ServerSystemChat {
        message: String,
    },
    ServerCommandBlock {
        pos: BlockPos,
        command: String,
    },
    ServerFunction {
        function: String,
    },
    ServerDatapackLoad {
        datapack: String,
    },
    ServerDatapackEnable {
        datapack: String,
    },
    ServerDatapackDisable {
        datapack: String,
    },
    ServerPluginMessage {
        channel: String,
        data: Vec<u8>,
    },
    ServerCustomPayload {
        channel: String,
        data: Vec<u8>,
    },
    ServerBrand {
        brand: String,
    },
    ServerDebug {
        player: PlayerRef,
        data: String,
    },
    ServerSample {
        player: PlayerRef,
    },
    ServerPingStart {
        time: i64,
    },
    ServerPingEnd {
        time: i64,
    },
    ServerKeepAlive {
        player: PlayerRef,
        id: i64,
    },
    ServerTransfer {
        player: PlayerRef,
        host: String,
        port: u32,
    },
    ServerCookie {
        player: PlayerRef,
        key: String,
        value: Vec<u8>,
    },
    ServerStoreCookie {
        player: PlayerRef,
        key: String,
        value: Vec<u8>,
    },
    ServerTags {
        tag: String,
        values: Vec<String>,
    },
    ServerEntityTags {
        entity: EntityRef,
        tags: Vec<String>,
    },
    ServerScoreboardTags {
        entity: String,
        tags: Vec<String>,
    },
    ServerRespawn {
        player: PlayerRef,
        pos: Vec3,
    },
    ServerDimension {
        player: PlayerRef,
        from: String,
        to: String,
    },
    ServerTeleport {
        player: PlayerRef,
        to: Vec3,
    },
    ServerGamemode {
        player: PlayerRef,
        mode: u32,
    },
    ServerEffect {
        player: PlayerRef,
        effect: String,
        duration: u32,
        amplifier: u32,
    },
    ServerRemoveEffect {
        player: PlayerRef,
        effect: String,
    },
    ServerWeather {
        world: String,
        weather: String,
        duration: u32,
    },
    ServerTime {
        world: String,
        time: i64,
    },
    ServerDifficulty {
        world: String,
        difficulty: u32,
    },
    ServerGamerule {
        world: String,
        rule: String,
        value: String,
    },
    ServerSave {
        world: String,
    },
    ServerSaveAll {
        flush: bool,
    },
    ServerSaveOff {},
    ServerSaveOn {},
    ServerSaving {
        enabled: bool,
    },
}

/// Result returned by a Lua event handler.
#[derive(Debug, Clone, Default)]
pub struct HandlerResult {
    pub cancel: bool,
    pub modified: HashMap<String, serde_json::Value>,
}

/// Event bus - dispatch events to subscribed handlers.
pub struct EventBus {
    handlers: Vec<Box<dyn Fn(&EngineEvent) -> HandlerResult + Send + Sync>>,
}

impl EventBus {
    pub fn new() -> Self {
        Self {
            handlers: Vec::new(),
        }
    }

    pub fn register<F>(&mut self, handler: F)
    where
        F: Fn(&EngineEvent) -> HandlerResult + Send + Sync + 'static,
    {
        self.handlers.push(Box::new(handler));
    }

    pub fn dispatch(&self, event: &EngineEvent) -> HandlerResult {
        let mut result = HandlerResult::default();
        for h in &self.handlers {
            let r = h(event);
            result.cancel |= r.cancel;
            for (k, v) in &r.modified {
                result.modified.insert(k.clone(), v.clone());
            }
        }
        result
    }
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new()
    }
}

impl EngineEvent {
    /// The canonical name used by `.luamc` `on_<name>` handlers, e.g.
    /// `PlayerJoin` -> `player_join`, `BlockBreak` -> `block_break`.
    pub fn name(&self) -> String {
        let s = format!("{:?}", self);
        // CamelCase variant -> snake_case
        let mut out = String::new();
        for (i, c) in s.chars().enumerate() {
            if c.is_uppercase() {
                if i != 0 {
                    out.push('_');
                }
                out.push(c.to_ascii_lowercase());
            } else {
                out.push(c);
            }
        }
        out
    }
}
