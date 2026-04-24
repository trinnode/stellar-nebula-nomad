#![no_std]

use soroban_sdk::{contract, contractimpl, Address, Bytes, BytesN, Env, String, Symbol, Vec, symbol_short};

mod blueprint_factory;
mod nebula_explorer;
mod player_profile;
mod referral_system;
mod resource_minter;
mod session_manager;
mod ship_nft;
mod ship_registry;

mod batch_processor;
mod dex_integration;
mod difficulty_scaler;
mod emergency_controls;
mod metadata_resolver;
mod randomness_oracle;
mod treasure_vault;

mod yield_farming;
mod governance;
mod theme_customizer;
mod indexer_callbacks;

mod contract_versioning;
mod gas_recovery;
mod bounty_board;
mod recycling_crafter;

mod energy_manager;
mod environment_simulator;
mod mission_generator;
mod escrow_trader;
mod audit_logger;
mod sustainability_metrics;
mod anomaly_classifier;
mod shared_lib;

mod storage_optim;
mod state_snapshot;

// Issue #118: Cross-chain bridge
mod bridge;
// Issue #116: Rate limiting
mod rate_limiter;
// Issue #121: Enhanced rewards
mod rewards;
// Issue #112: Navigation planner
mod navigation_planner;

pub use nebula_explorer::{
    calculate_rarity_tier, compute_layout_hash, generate_nebula_layout, CellType, NebulaCell,
    NebulaLayout, Rarity, GRID_SIZE, TOTAL_CELLS,
};
pub use resource_minter::{
    auto_list_on_dex, harvest_resources, AssetId, DexOffer, HarvestError, HarvestResult,
    HarvestedResource, Resource,
};
pub use ship_nft::{ShipError, ShipNft};
pub use blueprint_factory::{Blueprint, BlueprintError, BlueprintRarity};
pub use referral_system::{Referral, ReferralError};
pub use player_profile::{PlayerProfile, ProfileError, ProgressUpdate};
pub use session_manager::{Session, SessionError};
pub use ship_registry::Ship;

pub use batch_processor::{
    clear_batch, execute_batch, get_player_batch, queue_batch_operation, BatchError, BatchOp,
    BatchOpType, BatchResult, MAX_BATCH_SIZE,
};
pub use dex_integration::{cancel_listing, harvest_and_list};
pub use difficulty_scaler::{
    apply_scaling_to_layout, calculate_difficulty, DifficultyError, DifficultyResult,
    RarityWeights, MAX_LEVEL,
};
pub use emergency_controls::{
    EmergencyError, execute_unpause, get_admins, initialize_admins, is_paused,
    pause_contract, require_not_paused, schedule_unpause, emergency_withdraw, UNPAUSE_DELAY,
};
pub use metadata_resolver::{
    batch_resolve_metadata, get_current_gateway, resolve_metadata, set_gateway, set_metadata_uri,
    MetadataError, TokenMetadata, MAX_METADATA_BATCH,
};
pub use randomness_oracle::{
    get_entropy_pool, request_random_seed, verify_and_fallback, OracleError,
};
pub use treasure_vault::{
    claim_treasure, deposit_treasure, get_vault, TreasureVault, VaultError,
    DEFAULT_MIN_LOCK_DURATION,
};
pub use contract_versioning::{
    initialize_version, get_version, check_compatibility, set_auto_migrate,
    migrate_data, is_auto_migrate_enabled, get_migration_record,
    CURRENT_VERSION, MIGRATION_BATCH_SIZE, VersioningError, MigrationRecord,
};
pub use gas_recovery::{
    initialize_refund, set_refund_percentage, request_refund,
    verify_refund_eligibility, process_refund_batch, get_refund_request,
    DEFAULT_REFUND_BPS, REFUND_BATCH_SIZE, RefundError, RefundRequest,
};
pub use bounty_board::{
    initialize_bounty_board, set_bounty_expiry, post_bounty, claim_bounty,
    get_bounty, DEFAULT_BOUNTY_EXPIRY, MAX_ACTIVE_BOUNTIES, BountyError, Bounty,
};
pub use recycling_crafter::{
    initialize_recycling, recycle_resource, craft_new_item, get_recipe,
    RECYCLE_CRAFT_BATCH_SIZE, RecyclingError, Recipe, CraftingResult,
};

pub use energy_manager::{
    consume_energy, get_energy_balance, recharge_energy, EnergyBalance, EnergyError, RechargeResult,
};
pub use environment_simulator::{
    apply_environmental_modifier, get_nebula_condition, simulate_conditions, EnvironmentCondition,
    EnvironmentError, ModifierResult,
};
pub use mission_generator::{
    complete_mission, generate_daily_mission, get_player_missions, update_mission_progress,
    Mission, MissionError, MissionReward,
};
pub use escrow_trader::{
    cancel_escrow, complete_escrow, confirm_escrow, get_escrow, initiate_escrow, Escrow,
    EscrowError, EscrowResult, TradeAsset,
};
pub use audit_logger::{AuditEntry, AuditLoggerError, get_audit_count, log_audit_event, query_audit_logs};
pub use sustainability_metrics::{claim_sustainability_reward, get_footprint, record_transaction_footprint, FootprintRecord, SustainabilityError};
pub use anomaly_classifier::{classify_anomaly, classify_batch, get_classification, refine_classification, AnomalyError, ClassificationRecord};
pub use shared_lib::{calculate_yield, validate_address, SharedError};

pub use storage_optim::{
    store_with_bump, get_optimized_entry, batch_store_with_bump, guard_reentrancy,
    release_guard, store_ship_nebula, get_ship_nebula, initialize_bump_config,
    update_bump_config, get_bump_config, set_upgrade_target, get_upgrade_target,
    reset_burst_counter, StorageError, OptimizedEntry, ShipNebulaData, OptimResult,
    BumpConfig, DEFAULT_BUMP_TTL, MAX_BUMP_TTL, MAX_BURST_READS,
};
pub use state_snapshot::{
    take_snapshot, restore_from_snapshot, get_snapshot, get_ship_snapshots,
    auto_snapshot, reset_session_count, StateSnapshot, SnapshotError,
    RestoreResult, MAX_SNAPSHOTS_PER_SESSION, SNAPSHOT_TTL, AUTO_SNAPSHOT_INTERVAL,
};

// Issue #118: Cross-chain bridge exports
pub use bridge::ethereum::{
    initialize_bridge, lock_assets, mint_wrapped, unlock_assets,
    set_bridge_fee, set_bridge_paused, get_bridge_config, get_transfer, get_total_fees,
    BridgeConfig, BridgeError, BridgeTransfer, Chain, TransferState,
    DEFAULT_BRIDGE_FEE_BPS, MIN_BRIDGE_AMOUNT,
};
pub use bridge::validator::{
    initialize_validators, confirm_transfer, is_transfer_confirmed,
    get_confirmation_count, add_validator, remove_validator,
    set_required_confirmations, get_validators, get_required_confirmations,
    is_active_validator, ValidatorError, ValidatorInfo, ConfirmationRecord,
    DEFAULT_REQUIRED_CONFIRMATIONS,
};

// Issue #116: Rate limiting exports
pub use rate_limiter::{
    initialize_rate_limiter, check_rate_limit, record_call,
    set_rate_limit_config, set_function_limit, add_admin_bypass,
    remove_admin_bypass, set_rate_limiting_enabled, get_rate_limit_status,
    get_rate_limit_config, get_function_limit, has_admin_bypass, reset_rate_limit,
    RateLimitConfig, RateLimitError, RateLimitStatus, FunctionRateLimit,
    DEFAULT_WINDOW_SECS, DEFAULT_MAX_CALLS, DEFAULT_BURST_ALLOWANCE,
};

// Issue #121: Enhanced rewards exports
pub use rewards::{
    generate_referral_code, record_referral, mark_referral_active,
    claim_rewards, get_referrer_stats, get_referrer_by_code, get_leaderboard,
    get_referral_analytics, flag_suspicious, is_suspicious, get_tier_reward,
    ReferrerStats, LeaderboardEntry, ReferralAnalytics, RewardError,
    TIER1_REWARD, TIER2_REWARD, TIER3_REWARD,
};

// Issue #112: Navigation planner exports
pub use navigation_planner::{
    plan_route, activate_route, complete_route, cancel_route,
    get_route, get_active_route, get_route_history, set_nav_settings, get_nav_settings,
    calculate_distance, Coordinates, Waypoint, Route, RouteStatus, NavSettings, NavError,
    MAX_WAYPOINTS, DEFAULT_FUEL_PER_SECTOR,
};

#[contract]
pub struct NebulaNomadContract;

#[contractimpl]
impl NebulaNomadContract {
    /// Generate a 16x16 procedural nebula map using ledger-seeded PRNG.
    ///
    /// Combines the supplied `seed` with on-chain ledger sequence and
    /// timestamp. The player must authorize the call.
    pub fn generate_nebula_layout(env: Env, seed: BytesN<32>, player: Address) -> NebulaLayout {
        player.require_auth();
        nebula_explorer::generate_nebula_layout(&env, &seed, &player)
    }

    /// Calculate the rarity tier of a nebula layout using on-chain
    /// verifiable math (no off-chain RNG).
    pub fn calculate_rarity_tier(env: Env, layout: NebulaLayout) -> Rarity {
        nebula_explorer::calculate_rarity_tier(&env, &layout)
    }

    /// Full scan: generates layout, calculates rarity, and emits a
    /// `NebulaScanned` event containing the layout hash.
    pub fn scan_nebula(env: Env, seed: BytesN<32>, player: Address) -> (NebulaLayout, Rarity) {
        player.require_auth();

        let layout = nebula_explorer::generate_nebula_layout(&env, &seed, &player);
        let rarity = nebula_explorer::calculate_rarity_tier(&env, &layout);
        let layout_hash = nebula_explorer::compute_layout_hash(&env, &layout);

        nebula_explorer::emit_nebula_scanned(&env, &player, &layout_hash, &rarity);

        (layout, rarity)
    }

    // === Contract Versioning API ===

    pub fn initialize_version(env: Env) {
        contract_versioning::initialize_version(&env);
    }

    pub fn get_version(env: Env) -> u32 {
        contract_versioning::get_version(&env)
    }

    pub fn check_compatibility(env: Env, version: u32) {
        contract_versioning::check_compatibility(&env, version).unwrap();
    }

    pub fn set_auto_migrate(env: Env, caller: Address, enabled: bool) {
        contract_versioning::set_auto_migrate(&env, &caller, enabled);
    }

    pub fn migrate_data(env: Env, caller: Address, old_version: u32, new_version: u32, batch: Vec<Bytes>) -> MigrationRecord {
        contract_versioning::migrate_data(&env, &caller, old_version, new_version, batch).unwrap()
    }

    // === Gas Recovery API ===

    pub fn initialize_refund(env: Env, admin: Address) {
        gas_recovery::initialize_refund(&env, &admin);
    }

    pub fn set_refund_percentage(env: Env, admin: Address, bps: u32) {
        gas_recovery::set_refund_percentage(&env, &admin, bps).unwrap();
    }

    pub fn request_refund(env: Env, caller: Address, tx_hash: BytesN<32>, gas_used: u64) -> RefundRequest {
        gas_recovery::request_refund(&env, &caller, tx_hash, gas_used).unwrap()
    }

    pub fn process_refund_batch(env: Env, admin: Address, tx_hashes: Vec<BytesN<32>>) -> u64 {
        gas_recovery::process_refund_batch(&env, &admin, tx_hashes).unwrap()
    }

    // === Bounty Board API ===

    pub fn initialize_bounty_board(env: Env, admin: Address) {
        bounty_board::initialize_bounty_board(&env, &admin);
    }

    pub fn post_bounty(env: Env, poster: Address, description: String, reward: i128) -> Bounty {
        let result = bounty_board::post_bounty(&env, &poster, description, reward).unwrap();
        let _ = audit_logger::log_audit_event(&env, Some(&poster), symbol_short!("pb"), BytesN::from_array(&env, &[0u8; 128]));
        result
    }

    pub fn claim_bounty(env: Env, claimer: Address, bounty_id: u64, proof: BytesN<32>) -> Bounty {
        let result = bounty_board::claim_bounty(&env, &claimer, bounty_id, proof).unwrap();
        let mut b = [0u8; 128];
        b[0..8].copy_from_slice(&bounty_id.to_be_bytes());
        let _ = audit_logger::log_audit_event(&env, Some(&claimer), symbol_short!("cb"), BytesN::from_array(&env, &b));
        result
    }

    // === Recycling/Crafting API ===

    pub fn initialize_recycling(env: Env) {
        recycling_crafter::initialize_recycling(&env);
    }

    pub fn recycle_resource(env: Env, caller: Address, resource: Symbol, amount: u32) -> Vec<(Symbol, u32)> {
        let result = recycling_crafter::recycle_resource(&env, &caller, resource, amount).unwrap();
        let _ = audit_logger::log_audit_event(&env, Some(&caller), symbol_short!("rr"), BytesN::from_array(&env, &[0u8; 128]));
        result
    }

    pub fn craft_new_item(env: Env, caller: Address, recipe_id: u64, inputs: Vec<Symbol>, quantities: Vec<u32>) -> CraftingResult {
        let result = recycling_crafter::craft_new_item(&env, &caller, recipe_id, inputs, quantities).unwrap();
        let mut b = [0u8; 128];
        b[0..8].copy_from_slice(&recipe_id.to_be_bytes());
        let _ = audit_logger::log_audit_event(&env, Some(&caller), symbol_short!("cn"), BytesN::from_array(&env, &b));
        result
    }

    pub fn get_recipe(env: Env, recipe_id: u64) -> Recipe {
        recycling_crafter::get_recipe(&env, recipe_id).unwrap()
    }

    /// Mint a new ship NFT for `owner` with initial stats derived from
    /// `ship_type` and optional free-form `metadata`.
    pub fn mint_ship(
        env: Env,
        owner: Address,
        ship_type: Symbol,
        metadata: Bytes,
    ) -> Result<ShipNft, ShipError> {
        let result = ship_nft::mint_ship(&env, &owner, &ship_type, &metadata);
        if result.is_ok() {
            let details = BytesN::from_array(&env, &[0u8; 128]);
            let _ = audit_logger::log_audit_event(&env, Some(&owner), symbol_short!("ms"), details);
        }
        result
    }

    /// Batch-mint up to 3 ship NFTs in one transaction.
    pub fn batch_mint_ships(
        env: Env,
        owner: Address,
        ship_types: Vec<Symbol>,
        metadata: Bytes,
    ) -> Result<Vec<ShipNft>, ShipError> {
        let result = ship_nft::batch_mint_ships(&env, &owner, &ship_types, &metadata);
        if result.is_ok() {
            let details = BytesN::from_array(&env, &[0u8; 128]);
            let _ = audit_logger::log_audit_event(&env, Some(&owner), symbol_short!("bms"), details);
        }
        result
    }

    /// Transfer ship ownership to `new_owner`.
    pub fn transfer_ownership(
        env: Env,
        ship_id: u64,
        new_owner: Address,
    ) -> Result<ShipNft, ShipError> {
        let result = ship_nft::transfer_ownership(&env, ship_id, &new_owner);
        if result.is_ok() {
            let mut b = [0u8; 128];
            b[0..8].copy_from_slice(&ship_id.to_be_bytes());
            let details = BytesN::from_array(&env, &b);
            let _ = audit_logger::log_audit_event(&env, Some(&new_owner), symbol_short!("to"), details);
        }
        result
    }

    /// Read a ship by ID.
    pub fn get_ship(env: Env, ship_id: u64) -> Result<ShipNft, ShipError> {
        ship_nft::get_ship(&env, ship_id)
    }

    /// Read all ship IDs owned by `owner`.
    pub fn get_ships_by_owner(env: Env, owner: Address) -> Vec<u64> {
        ship_nft::get_ships_by_owner(&env, &owner)
    }

    /// Gas-optimized single-invocation harvest that updates balances,
    /// emits harvest telemetry, and creates an auto-list offer hook.
    pub fn harvest_resources(
        env: Env,
        ship_id: u64,
        layout: NebulaLayout,
    ) -> Result<HarvestResult, HarvestError> {
        resource_minter::harvest_resources(&env, ship_id, &layout)
    }

    /// Create an AMM-listing hook for a harvested resource.
    pub fn auto_list_on_dex(
        env: Env,
        resource: AssetId,
        min_price: i128,
    ) -> Result<DexOffer, HarvestError> {
        resource_minter::auto_list_on_dex(&env, &resource, min_price)
    }

    // ─── DEX Integration (Issue #9) ──────────────────────────────────────

    /// Harvest resources and immediately list on DEX.
    pub fn harvest_and_list(
        env: Env,
        player: Address,
        ship_id: u64,
        layout: NebulaLayout,
        resource: Symbol,
        min_price: i128,
    ) -> Result<(HarvestResult, DexOffer), HarvestError> {
        dex_integration::harvest_and_list(&env, &player, ship_id, &layout, &resource, min_price)
    }

    /// Cancel an active DEX listing.
    pub fn cancel_listing(
        env: Env,
        owner: Address,
        offer_id: u64,
    ) -> Result<DexOffer, HarvestError> {
        dex_integration::cancel_listing(&env, &owner, offer_id)
    }

    // ─── Treasure Vault (Issue #18) ──────────────────────────────────────

    /// Deposit resources into a time-locked treasure vault.
    pub fn deposit_treasure(
        env: Env,
        owner: Address,
        ship_id: u64,
        amount: u64,
    ) -> Result<TreasureVault, VaultError> {
        let result = treasure_vault::deposit_treasure(&env, &owner, ship_id, amount);
        if result.is_ok() {
            let mut b = [0u8; 128];
            b[0..8].copy_from_slice(&ship_id.to_be_bytes());
            let _ = audit_logger::log_audit_event(&env, Some(&owner), symbol_short!("dt"), BytesN::from_array(&env, &b));
        }
        result
    }

    /// Claim a treasure vault after the lock period expires.
    pub fn claim_treasure(env: Env, owner: Address, vault_id: u64) -> Result<u64, VaultError> {
        let result = treasure_vault::claim_treasure(&env, &owner, vault_id);
        if result.is_ok() {
            let mut b = [0u8; 128];
            b[0..8].copy_from_slice(&vault_id.to_be_bytes());
            let _ = audit_logger::log_audit_event(&env, Some(&owner), symbol_short!("ct"), BytesN::from_array(&env, &b));
        }
        result
    }

    /// Read a vault by ID.
    pub fn get_vault(env: Env, vault_id: u64) -> Option<TreasureVault> {
        treasure_vault::get_vault(&env, vault_id)
    }

    // ─── Difficulty Scaling (Issue #26) ──────────────────────────────────

    /// Calculate difficulty scaling for a player level.
    pub fn calculate_difficulty(
        env: Env,
        player_level: u32,
    ) -> Result<DifficultyResult, DifficultyError> {
        difficulty_scaler::calculate_difficulty(&env, player_level)
    }

    /// Apply difficulty scaling to a layout's anomaly count.
    pub fn apply_scaling_to_layout(
        env: Env,
        base_anomaly_count: u32,
        player_level: u32,
    ) -> Result<u32, DifficultyError> {
        difficulty_scaler::apply_scaling_to_layout(&env, base_anomaly_count, player_level)
    }

    // ─── Randomness Oracle (Issue #28) ───────────────────────────────────

    /// Request a ledger-mixed random seed.
    pub fn request_random_seed(env: Env) -> BytesN<32> {
        randomness_oracle::request_random_seed(&env)
    }

    /// Validate a seed or fall back to previous block hash.
    pub fn verify_and_fallback(env: Env, seed: BytesN<32>) -> Result<BytesN<32>, OracleError> {
        randomness_oracle::verify_and_fallback(&env, &seed)
    }

    /// Get the current entropy pool.
    pub fn get_entropy_pool(env: Env) -> Vec<BytesN<32>> {
        randomness_oracle::get_entropy_pool(&env)
    }

    // ─── Player Profile ───────────────────────────────────────────────────────

    /// Create a new on-chain player profile. Returns the assigned profile ID.
    pub fn initialize_profile(env: Env, owner: Address) -> Result<u64, ProfileError> {
        player_profile::initialize_profile(&env, owner)
    }

    /// Update scan count and essence earned after a harvest. Owner-only.
    pub fn update_progress(
        env: Env,
        caller: Address,
        profile_id: u64,
        scan_count: u32,
        essence: i128,
    ) -> Result<(), ProfileError> {
        player_profile::update_progress(&env, caller, profile_id, scan_count, essence)
    }

    /// Apply up to 5 stat updates in a single transaction for multi-scan runs.
    pub fn batch_update_progress(
        env: Env,
        caller: Address,
        updates: Vec<ProgressUpdate>,
    ) -> Result<(), ProfileError> {
        player_profile::batch_update_progress(&env, caller, updates)
    }

    /// Retrieve a player profile by ID.
    pub fn get_profile(env: Env, profile_id: u64) -> Result<PlayerProfile, ProfileError> {
        player_profile::get_profile(&env, profile_id)
    }

    // ─── Session Manager ──────────────────────────────────────────────────────

    /// Start a timed nebula exploration session for a ship. Max 3 per player.
    pub fn start_session(env: Env, owner: Address, ship_id: u64) -> Result<u64, SessionError> {
        session_manager::start_session(&env, owner, ship_id)
    }

    /// Close a session. Owner can force-close; anyone can clean up expired ones.
    pub fn expire_session(
        env: Env,
        caller: Address,
        session_id: u64,
    ) -> Result<(), SessionError> {
        session_manager::expire_session(&env, caller, session_id)
    }

    /// Retrieve session data by ID.
    pub fn get_session(env: Env, session_id: u64) -> Result<Session, SessionError> {
        session_manager::get_session(&env, session_id)
    }

    // ─── Blueprint Factory ────────────────────────────────────────────────────

    /// Mint a blueprint NFT from harvested resource components.
    pub fn craft_blueprint(
        env: Env,
        owner: Address,
        components: Vec<Symbol>,
    ) -> Result<u64, BlueprintError> {
        blueprint_factory::craft_blueprint(&env, owner, components)
    }

    /// Craft up to 2 blueprints in a single transaction.
    pub fn batch_craft_blueprints(
        env: Env,
        owner: Address,
        recipes: Vec<Vec<Symbol>>,
    ) -> Result<Vec<u64>, BlueprintError> {
        blueprint_factory::batch_craft_blueprints(&env, owner, recipes)
    }

    /// Consume a blueprint and permanently upgrade a ship.
    pub fn apply_blueprint_to_ship(
        env: Env,
        owner: Address,
        blueprint_id: u64,
        ship_id: u64,
    ) -> Result<(), BlueprintError> {
        blueprint_factory::apply_blueprint_to_ship(&env, owner, blueprint_id, ship_id)
    }

    /// Retrieve a blueprint by ID.
    pub fn get_blueprint(env: Env, blueprint_id: u64) -> Result<Blueprint, BlueprintError> {
        blueprint_factory::get_blueprint(&env, blueprint_id)
    }

    // ─── Referral System ──────────────────────────────────────────────────────

    /// Record an on-chain referral from `referrer` for `new_nomad`.
    pub fn register_referral(
        env: Env,
        referrer: Address,
        new_nomad: Address,
    ) -> Result<u64, ReferralError> {
        referral_system::register_referral(&env, referrer, new_nomad)
    }

    /// Mark that `nomad` has completed their first scan, unlocking the reward.
    pub fn mark_first_scan(env: Env, nomad: Address) -> Result<(), ReferralError> {
        referral_system::mark_first_scan(&env, nomad)
    }

    /// Claim the essence referral reward. One-time, capped at 10 claims/day.
    pub fn claim_referral_reward(
        env: Env,
        referrer: Address,
        new_nomad: Address,
    ) -> Result<i128, ReferralError> {
        referral_system::claim_referral_reward(&env, referrer, new_nomad)
    }

    /// Retrieve a referral record by the new nomad's address.
    pub fn get_referral(env: Env, new_nomad: Address) -> Result<Referral, ReferralError> {
        referral_system::get_referral(&env, new_nomad)
    }

    // ─── Yield Farming (Issue #36) ───────────────────────────────────────────

    /// Stake resources for boosted yields.
    pub fn deposit_to_pool(
        env: Env,
        owner: Address,
        amount: i128,
        lock_period: u32,
    ) -> Result<u64, yield_farming::FarmError> {
        yield_farming::deposit_to_pool(env, owner, amount, lock_period)
    }

    /// Claim accumulated cosmic rewards.
    pub fn harvest_farm_rewards(
        env: Env,
        owner: Address,
        pool_id: u64,
    ) -> Result<i128, yield_farming::FarmError> {
        yield_farming::harvest_farm_rewards(env, owner, pool_id)
    }

    // ─── Community Governance (Issue #38) ────────────────────────────────────

    /// Submit a proposed config change.
    pub fn create_proposal(
        env: Env,
        creator: Address,
        description: String,
        param_change: BytesN<128>,
    ) -> Result<u64, governance::GovError> {
        governance::create_proposal(env, creator, description, param_change)
    }

    /// Record a vote weighted by essence held.
    pub fn cast_vote(
        env: Env,
        voter: Address,
        proposal_id: u64,
        support: bool,
        weight: i128,
    ) -> Result<(), governance::GovError> {
        governance::cast_vote(env, voter, proposal_id, support, weight)
    }

    // ─── Theme Customizer (Issue #37) ────────────────────────────────────────

    /// Set ship color palette and particle style.
    pub fn apply_theme(
        env: Env,
        owner: Address,
        ship_id: u64,
        theme_id: Symbol,
    ) -> Result<(), theme_customizer::ThemeError> {
        theme_customizer::apply_theme(env, owner, ship_id, theme_id)
    }

    /// Returns theme preview metadata.
    pub fn generate_theme_preview(
        env: Env,
        theme_id: Symbol,
    ) -> Result<theme_customizer::ThemePreview, theme_customizer::ThemeError> {
        theme_customizer::generate_theme_preview(env, theme_id)
    }

    // ─── Indexer Callbacks (Issue #35) ───────────────────────────────────────

    /// Subscribes an external service to events.
    pub fn register_indexer_callback(
        env: Env,
        caller: Address,
        callback_id: Symbol,
    ) -> Result<(), indexer_callbacks::IndexerError> {
        indexer_callbacks::register_indexer_callback(env, caller, callback_id)
    }

    /// Broadcasts rich data for external dashboards.
    pub fn trigger_indexer_event(
        env: Env,
        event_type: Symbol,
        payload: BytesN<256>,
    ) -> Result<(), indexer_callbacks::IndexerError> {
        indexer_callbacks::trigger_indexer_event(env, event_type, payload)
    }

    // ─── Energy Management ────────────────────────────────────────────────

    /// Consume energy for ship operations.
    pub fn consume_energy(
        env: Env,
        ship_id: u64,
        amount: u32,
    ) -> Result<u32, energy_manager::EnergyError> {
        energy_manager::consume_energy(&env, ship_id, amount)
    }

    /// Recharge ship energy using resources.
    pub fn recharge_energy(
        env: Env,
        ship_id: u64,
        resource_amount: i128,
    ) -> Result<energy_manager::RechargeResult, energy_manager::EnergyError> {
        energy_manager::recharge_energy(&env, ship_id, resource_amount)
    }

    /// Get ship energy balance.
    pub fn get_energy_balance(
        env: Env,
        ship_id: u64,
    ) -> Result<energy_manager::EnergyBalance, energy_manager::EnergyError> {
        energy_manager::get_energy_balance(&env, ship_id)
    }

    // ─── Environmental Simulation ─────────────────────────────────────────

    /// Simulate environmental conditions for a nebula.
    pub fn simulate_conditions(
        env: Env,
        nebula_id: u64,
    ) -> Result<environment_simulator::EnvironmentCondition, environment_simulator::EnvironmentError> {
        environment_simulator::simulate_conditions(&env, nebula_id)
    }

    /// Apply environmental modifiers to harvest yields.
    pub fn apply_environmental_modifier(
        env: Env,
        ship_id: u64,
        nebula_id: u64,
        base_yield: i32,
    ) -> Result<environment_simulator::ModifierResult, environment_simulator::EnvironmentError> {
        environment_simulator::apply_environmental_modifier(&env, ship_id, nebula_id, base_yield)
    }

    /// Get current nebula environmental condition.
    pub fn get_nebula_condition(
        env: Env,
        nebula_id: u64,
    ) -> Option<environment_simulator::EnvironmentCondition> {
        environment_simulator::get_nebula_condition(&env, nebula_id)
    }

    // ─── Mission System ───────────────────────────────────────────────────

    /// Generate a new daily mission for player.
    pub fn generate_daily_mission(
        env: Env,
        player: Address,
    ) -> Result<mission_generator::Mission, mission_generator::MissionError> {
        mission_generator::generate_daily_mission(&env, player)
    }

    /// Complete a mission and claim rewards.
    pub fn complete_mission(
        env: Env,
        player: Address,
        mission_id: u64,
    ) -> Result<mission_generator::MissionReward, mission_generator::MissionError> {
        mission_generator::complete_mission(&env, player, mission_id)
    }

    /// Update mission progress.
    pub fn update_mission_progress(
        env: Env,
        mission_id: u64,
        progress: u32,
    ) -> Result<mission_generator::Mission, mission_generator::MissionError> {
        mission_generator::update_mission_progress(&env, mission_id, progress)
    }

    /// Get all missions for a player.
    pub fn get_player_missions(env: Env, player: Address) -> Vec<mission_generator::Mission> {
        mission_generator::get_player_missions(&env, player)
    }

    // ─── Escrow Trading ───────────────────────────────────────────────────

    /// Initiate a peer-to-peer escrow trade.
    pub fn initiate_escrow(
        env: Env,
        trader_a: Address,
        trader_b: Address,
        assets_a: Vec<escrow_trader::TradeAsset>,
        assets_b: Vec<escrow_trader::TradeAsset>,
    ) -> Result<escrow_trader::Escrow, escrow_trader::EscrowError> {
        escrow_trader::initiate_escrow(&env, trader_a, trader_b, assets_a, assets_b)
    }

    /// Confirm participation in an escrow trade.
    pub fn confirm_escrow(
        env: Env,
        escrow_id: u64,
        trader: Address,
    ) -> Result<escrow_trader::Escrow, escrow_trader::EscrowError> {
        escrow_trader::confirm_escrow(&env, escrow_id, trader)
    }

    /// Complete an escrow trade atomically.
    pub fn complete_escrow(
        env: Env,
        escrow_id: u64,
    ) -> Result<escrow_trader::EscrowResult, escrow_trader::EscrowError> {
        escrow_trader::complete_escrow(&env, escrow_id)
    }

    /// Cancel an escrow trade.
    pub fn cancel_escrow(
        env: Env,
        escrow_id: u64,
        trader: Address,
    ) -> Result<(), escrow_trader::EscrowError> {
        escrow_trader::cancel_escrow(&env, escrow_id, trader)
    }

    /// Get escrow details by ID.
    pub fn get_escrow(env: Env, escrow_id: u64) -> Option<escrow_trader::Escrow> {
        escrow_trader::get_escrow(&env, escrow_id)
    }

    // ─── Emergency Controls (Issue #29) ──────────────────────────────────

    /// Initialize the multi-sig admin set at deployment. One-time call.
    pub fn initialize_admins(env: Env, admins: Vec<Address>) -> Result<(), EmergencyError> {
        emergency_controls::initialize_admins(&env, admins)
    }

    /// Instantly freeze all mutating contract functions. Admin-only.
    pub fn pause_contract(env: Env, admin: Address) -> Result<(), EmergencyError> {
        emergency_controls::pause_contract(&env, &admin)
    }

    /// Schedule a time-delayed unpause. Admin-only.
    pub fn schedule_unpause(env: Env, admin: Address) -> Result<u64, EmergencyError> {
        emergency_controls::schedule_unpause(&env, &admin)
    }

    /// Execute the unpause after the delay has elapsed. Admin-only.
    pub fn execute_unpause(env: Env, admin: Address) -> Result<(), EmergencyError> {
        emergency_controls::execute_unpause(&env, &admin)
    }

    /// Admin-only emergency recovery of stuck resources.
    pub fn emergency_withdraw(env: Env, admin: Address, resource: Symbol) -> Result<(), EmergencyError> {
        emergency_controls::emergency_withdraw(&env, &admin, resource)
    }

    /// Returns true if the contract is currently paused.
    pub fn is_paused(env: Env) -> bool {
        emergency_controls::is_paused(&env)
    }

    /// Returns the current admin list.
    pub fn get_admins(env: Env) -> Vec<Address> {
        emergency_controls::get_admins(&env)
    }

    // ─── Metadata URI Resolver (Issue #30) ───────────────────────────────

    /// Set the IPFS CID for a token. Immutable after first set.
    pub fn set_metadata_uri(env: Env, caller: Address, token_id: u64, cid: Bytes) -> Result<(), MetadataError> {
        metadata_resolver::set_metadata_uri(&env, &caller, token_id, cid)
    }

    /// Resolve full metadata for a token using the configured gateway.
    pub fn resolve_metadata(env: Env, token_id: u64) -> Result<TokenMetadata, MetadataError> {
        metadata_resolver::resolve_metadata(&env, token_id)
    }

    /// Batch resolve metadata for up to 10 tokens.
    pub fn batch_resolve_metadata(env: Env, token_ids: Vec<u64>) -> Result<Vec<TokenMetadata>, MetadataError> {
        metadata_resolver::batch_resolve_metadata(&env, token_ids)
    }

    /// Update the IPFS gateway prefix. Admin-only.
    pub fn set_gateway(env: Env, admin: Address, gateway: Bytes) {
        metadata_resolver::set_gateway(&env, &admin, gateway)
    }

    /// Return the currently configured IPFS gateway prefix.
    pub fn get_current_gateway(env: Env) -> Bytes {
        metadata_resolver::get_current_gateway(&env)
    }

    // ─── Batch Ship Operations (Issue #31) ───────────────────────────────

    /// Stage up to 8 ship operations into the player's batch queue.
    pub fn queue_batch_operation(env: Env, player: Address, operations: Vec<BatchOp>) -> Result<u32, BatchError> {
        batch_processor::queue_batch_operation(&env, &player, operations)
    }

    /// Execute all queued operations atomically for the provided ship IDs.
    pub fn execute_batch(env: Env, player: Address, ship_ids: Vec<u64>) -> Result<BatchResult, BatchError> {
        batch_processor::execute_batch(&env, &player, ship_ids)
    }

    /// Return the player's currently queued batch.
    pub fn get_player_batch(env: Env, player: Address) -> Option<Vec<BatchOp>> {
        batch_processor::get_player_batch(&env, &player)
    }

    /// Clear the player's pending batch queue.
    pub fn clear_batch(env: Env, player: Address) {
        batch_processor::clear_batch(&env, &player)
    }

// ─── On-chain Audit Logging (Issue #64) ───────────────────────────────

    pub fn log_audit_event(
        env: Env,
        actor: Option<Address>,
        action: Symbol,
        details: BytesN<128>,
    ) -> Result<AuditEntry, AuditLoggerError> {
        audit_logger::log_audit_event(&env, actor.as_ref(), action, details)
    }

    pub fn query_audit_logs(env: Env, filter: Symbol, limit: u32) -> Vec<AuditEntry> {
        audit_logger::query_audit_logs(&env, filter, limit)
    }

    pub fn get_audit_count(env: Env) -> u64 {
        audit_logger::get_audit_count(&env)
    }

    // ─── Sustainability and Carbon Tracking (Issue #68) ──────────────────

    pub fn record_transaction_footprint(
        env: Env,
        player: Address,
        gas_used: u64,
    ) -> FootprintRecord {
        let record = sustainability_metrics::record_transaction_footprint(&env, &player, gas_used)
            .unwrap();
        let mut details_bytes = [0u8; 128];
        details_bytes[0..8].copy_from_slice(&record.gas_used.to_be_bytes());
        let details = BytesN::from_array(&env, &details_bytes);
        let _ = audit_logger::log_audit_event(&env, Some(&player), symbol_short!("ec"), details);
        record
    }

    pub fn claim_sustainability_reward(
        env: Env,
        player: Address,
    ) -> i128 {
        let reward = sustainability_metrics::claim_sustainability_reward(&env, &player)
            .unwrap();
        let mut details_bytes = [0u8; 128];
        details_bytes[0..8].copy_from_slice(&(reward as i64).to_be_bytes());
        let details = BytesN::from_array(&env, &details_bytes);
        let _ = audit_logger::log_audit_event(&env, Some(&player), symbol_short!("er"), details);
        reward
    }

    pub fn get_footprint(env: Env, player: Address) -> FootprintRecord {
        sustainability_metrics::get_footprint(&env, &player)
    }

    // ─── Cosmic Anomaly Classification Engine (Issue #70) ────────────────

    pub fn classify_anomaly(
        env: Env,
        anomaly_id: u64,
        features: Vec<u32>,
    ) -> ClassificationRecord {
        anomaly_classifier::classify_anomaly(&env, anomaly_id, features)
            .unwrap()
    }

    pub fn refine_classification(
        env: Env,
        anomaly_id: u64,
        new_data: Vec<u32>,
    ) -> ClassificationRecord {
        anomaly_classifier::refine_classification(&env, anomaly_id, new_data)
            .unwrap()
    }

    pub fn classify_batch(
        env: Env,
        items: Vec<(u64, Vec<u32>)>,
    ) -> Vec<ClassificationRecord> {
        anomaly_classifier::classify_batch(&env, items)
    }

    pub fn get_classification(env: Env, anomaly_id: u64) -> Option<ClassificationRecord> {
        anomaly_classifier::get_classification(&env, anomaly_id)
    }

    // ─── Shared Reusability Library (Issue #67) ──────────────────────────

    pub fn validate_address(env: Env, auth: Address) -> Result<(), SharedError> {
        shared_lib::validate_address(&env, auth)
    }

    pub fn calculate_yield(env: Env, base: i128, multiplier: u32) -> Result<i128, SharedError> {
        shared_lib::calculate_yield(base, multiplier)
    }

    // ─── Storage Optimization & Re-Entrancy Guards (Issue #10) ────────────

    /// Initialize the bump storage configuration. Admin-only.
    pub fn initialize_bump_config(env: Env, admin: Address) {
        storage_optim::initialize_bump_config(&env, &admin)
    }

    /// Store data with optimized persistent bump TTL.
    pub fn store_with_bump(
        env: Env,
        key: Symbol,
        value: BytesN<64>,
    ) -> Result<OptimResult, StorageError> {
        storage_optim::store_with_bump(&env, key, value)
    }

    /// Retrieve an optimized storage entry.
    pub fn get_optimized_entry(
        env: Env,
        key: Symbol,
    ) -> Result<OptimizedEntry, StorageError> {
        storage_optim::get_optimized_entry(&env, key)
    }

    /// Batch-store multiple entries with a single re-entrancy guard.
    pub fn batch_store_with_bump(
        env: Env,
        keys: Vec<Symbol>,
        values: Vec<BytesN<64>>,
    ) -> Result<Vec<OptimResult>, StorageError> {
        storage_optim::batch_store_with_bump(&env, keys, values)
    }

    /// Store composite ship-nebula data in a single slot.
    pub fn store_ship_nebula(
        env: Env,
        ship_id: u64,
        nebula_id: u64,
        scan_count: u32,
        resource_cache: u64,
    ) -> Result<(), StorageError> {
        storage_optim::store_ship_nebula(&env, ship_id, nebula_id, scan_count, resource_cache)
    }

    /// Retrieve composite ship-nebula data.
    pub fn get_ship_nebula(
        env: Env,
        ship_id: u64,
        nebula_id: u64,
    ) -> Result<ShipNebulaData, StorageError> {
        storage_optim::get_ship_nebula(&env, ship_id, nebula_id)
    }

    /// Update bump TTL configuration. Admin-only.
    pub fn update_bump_config(
        env: Env,
        admin: Address,
        default_ttl: u32,
        max_ttl: u32,
    ) -> Result<(), StorageError> {
        storage_optim::update_bump_config(&env, &admin, default_ttl, max_ttl)
    }

    /// Set the proxy upgrade target address. Admin-only.
    pub fn set_upgrade_target(
        env: Env,
        admin: Address,
        target: Address,
    ) -> Result<(), StorageError> {
        storage_optim::set_upgrade_target(&env, &admin, target)
    }

    /// Get the current upgrade target if set.
    pub fn get_upgrade_target(env: Env) -> Option<Address> {
        storage_optim::get_upgrade_target(&env)
    }

    /// Reset the burst-read counter for a new invocation.
    pub fn reset_burst_counter(env: Env) {
        storage_optim::reset_burst_counter(&env)
    }

    // ─── On-Chain Game State Snapshots (Issue #58) ───────────────────────

    /// Take a snapshot of the current ship and resource state.
    pub fn take_snapshot(
        env: Env,
        caller: Address,
        ship_id: u64,
    ) -> Result<StateSnapshot, SnapshotError> {
        state_snapshot::take_snapshot(&env, &caller, ship_id)
    }

    /// Restore ship state from a previously taken snapshot.
    pub fn restore_from_snapshot(
        env: Env,
        caller: Address,
        snapshot_id: u64,
    ) -> Result<RestoreResult, SnapshotError> {
        state_snapshot::restore_from_snapshot(&env, &caller, snapshot_id)
    }

    /// Get a snapshot by ID.
    pub fn get_snapshot(
        env: Env,
        snapshot_id: u64,
    ) -> Result<StateSnapshot, SnapshotError> {
        state_snapshot::get_snapshot(&env, snapshot_id)
    }

    /// Get all snapshot IDs for a ship.
    pub fn get_ship_snapshots(env: Env, ship_id: u64) -> Vec<u64> {
        state_snapshot::get_ship_snapshots(&env, ship_id)
    }

    /// Trigger an automatic daily snapshot if the interval has elapsed.
    pub fn auto_snapshot(
        env: Env,
        caller: Address,
        ship_id: u64,
    ) -> Result<StateSnapshot, SnapshotError> {
        state_snapshot::auto_snapshot(&env, &caller, ship_id)
    }

    /// Reset snapshot session counter for a ship.
    pub fn reset_session_count(env: Env, ship_id: u64) {
        state_snapshot::reset_session_count(&env, ship_id)

    }

    // ─── Cross-Chain Bridge (Issue #118) ───────────────────────────────────

    /// Initialize the cross-chain bridge with admin and fee configuration.
    pub fn initialize_bridge(env: Env, admin: Address, fee_bps: u32) -> Result<(), BridgeError> {
        bridge::ethereum::initialize_bridge(&env, &admin, fee_bps)
    }

    /// Lock assets on Stellar for bridging to another chain.
    pub fn lock_bridge_assets(
        env: Env,
        sender: Address,
        asset_id: BytesN<32>,
        amount: i128,
        dest_chain: Chain,
        recipient: Bytes,
    ) -> Result<BridgeTransfer, BridgeError> {
        bridge::ethereum::lock_assets(&env, &sender, asset_id, amount, dest_chain, recipient)
    }

    /// Mint wrapped assets on Stellar from another chain.
    pub fn mint_wrapped_assets(
        env: Env,
        source_chain: Chain,
        original_asset: BytesN<32>,
        amount: i128,
        recipient: Address,
        transfer_id: BytesN<32>,
    ) -> Result<(), BridgeError> {
        bridge::ethereum::mint_wrapped(&env, source_chain, original_asset, amount, &recipient, transfer_id)
    }

    /// Unlock assets when bridging back from another chain.
    pub fn unlock_bridge_assets(
        env: Env,
        recipient: Address,
        asset_id: BytesN<32>,
        amount: i128,
        transfer_id: BytesN<32>,
    ) -> Result<(), BridgeError> {
        bridge::ethereum::unlock_assets(&env, &recipient, asset_id, amount, transfer_id)
    }

    /// Set bridge fee (admin only).
    pub fn set_bridge_fee(env: Env, admin: Address, fee_bps: u32) -> Result<(), BridgeError> {
        bridge::ethereum::set_bridge_fee(&env, &admin, fee_bps)
    }

    /// Pause/unpause bridge (admin only).
    pub fn set_bridge_paused(env: Env, admin: Address, paused: bool) -> Result<(), BridgeError> {
        bridge::ethereum::set_bridge_paused(&env, &admin, paused)
    }

    /// Get bridge configuration.
    pub fn get_bridge_config(env: Env) -> Option<BridgeConfig> {
        bridge::ethereum::get_bridge_config(&env)
    }

    /// Get bridge transfer by ID.
    pub fn get_bridge_transfer(env: Env, transfer_id: BytesN<32>) -> Option<BridgeTransfer> {
        bridge::ethereum::get_transfer(&env, transfer_id)
    }

    /// Initialize the validator set for bridge security.
    pub fn initialize_validators(
        env: Env,
        admin: Address,
        validators: Vec<Address>,
        required_confirmations: u32,
    ) -> Result<(), ValidatorError> {
        bridge::validator::initialize_validators(&env, &admin, validators, required_confirmations)
    }

    /// Submit a confirmation for a bridge transfer.
    pub fn confirm_bridge_transfer(
        env: Env,
        validator: Address,
        transfer_id: BytesN<32>,
    ) -> Result<ConfirmationRecord, ValidatorError> {
        bridge::validator::confirm_transfer(&env, &validator, transfer_id)
    }

    /// Check if a transfer has sufficient confirmations.
    pub fn is_bridge_transfer_confirmed(env: Env, transfer_id: BytesN<32>) -> bool {
        bridge::validator::is_transfer_confirmed(&env, transfer_id)
    }

    /// Add a new validator (admin only).
    pub fn add_validator(env: Env, admin: Address, new_validator: Address) -> Result<(), ValidatorError> {
        bridge::validator::add_validator(&env, &admin, &new_validator)
    }

    /// Remove a validator (admin only).
    pub fn remove_validator(env: Env, admin: Address, validator: Address) -> Result<(), ValidatorError> {
        bridge::validator::remove_validator(&env, &admin, &validator)
    }

    // ─── Rate Limiting (Issue #116) ────────────────────────────────────────

    /// Initialize the rate limiter.
    pub fn initialize_rate_limiter(env: Env, admin: Address) -> Result<(), RateLimitError> {
        rate_limiter::initialize_rate_limiter(&env, &admin)
    }

    /// Check rate limit for an address.
    pub fn check_rate_limit(
        env: Env,
        caller: Address,
        function_name: Option<Symbol>,
    ) -> Result<RateLimitStatus, RateLimitError> {
        rate_limiter::check_rate_limit(&env, &caller, function_name)
    }

    /// Set rate limit configuration (admin only).
    pub fn set_rate_limit_config(env: Env, admin: Address, config: RateLimitConfig) -> Result<(), RateLimitError> {
        rate_limiter::set_rate_limit_config(&env, &admin, config)
    }

    /// Set function-specific rate limit (admin only).
    pub fn set_function_rate_limit(
        env: Env,
        admin: Address,
        function_name: Symbol,
        max_calls: u32,
        window_secs: u64,
    ) -> Result<(), RateLimitError> {
        rate_limiter::set_function_limit(&env, &admin, function_name, max_calls, window_secs)
    }

    /// Reset rate limit for an address (admin only).
    pub fn reset_rate_limit(env: Env, admin: Address, target: Address) -> Result<(), RateLimitError> {
        rate_limiter::reset_rate_limit(&env, &admin, &target)
    }

    // ─── Enhanced Referral Rewards (Issue #121) ────────────────────────────

    /// Generate a unique referral code for a referrer.
    pub fn generate_referral_code(env: Env, referrer: Address) -> Result<BytesN<8>, RewardError> {
        rewards::generate_referral_code(&env, &referrer)
    }

    /// Record a new referral and update referrer stats.
    pub fn record_referral_reward(
        env: Env,
        referrer: Address,
        new_user: Address,
    ) -> Result<i128, RewardError> {
        rewards::record_referral(&env, &referrer, &new_user)
    }

    /// Mark a referral as active.
    pub fn mark_referral_active(env: Env, referrer: Address) -> Result<(), RewardError> {
        rewards::mark_referral_active(&env, &referrer)
    }

    /// Claim pending referral rewards.
    pub fn claim_referral_rewards(env: Env, referrer: Address) -> Result<i128, RewardError> {
        rewards::claim_rewards(&env, &referrer)
    }

    /// Get referrer statistics.
    pub fn get_referrer_stats(env: Env, referrer: Address) -> Option<ReferrerStats> {
        rewards::get_referrer_stats(&env, &referrer)
    }

    /// Get the referral leaderboard.
    pub fn get_referral_leaderboard(env: Env) -> Vec<LeaderboardEntry> {
        rewards::get_leaderboard(&env)
    }

    // ─── Navigation Planner (Issue #112) ───────────────────────────────────

    /// Plan a new navigation route for a ship.
    pub fn plan_navigation_route(
        env: Env,
        owner: Address,
        ship_id: u64,
        start_x: i32,
        start_y: i32,
        end_x: i32,
        end_y: i32,
        waypoints: Vec<(i32, i32)>,
    ) -> Result<Route, NavError> {
        let start = navigation_planner::Coordinates { x: start_x, y: start_y };
        let end = navigation_planner::Coordinates { x: end_x, y: end_y };
        
        let coords = Vec::new(&env);
        
        navigation_planner::plan_route(&env, &owner, ship_id, start, end, coords)
    }

    /// Activate a planned route.
    pub fn activate_navigation_route(env: Env, owner: Address, route_id: u64) -> Result<Route, NavError> {
        navigation_planner::activate_route(&env, &owner, route_id)
    }

    /// Complete an active route.
    pub fn complete_navigation_route(env: Env, owner: Address, route_id: u64) -> Result<Route, NavError> {
        navigation_planner::complete_route(&env, &owner, route_id)
    }

    /// Cancel a route.
    pub fn cancel_navigation_route(env: Env, owner: Address, route_id: u64) -> Result<Route, NavError> {
        navigation_planner::cancel_route(&env, &owner, route_id)
    }

    /// Get route by ID.
    pub fn get_navigation_route(env: Env, route_id: u64) -> Option<Route> {
        navigation_planner::get_route(&env, route_id)
    }

    /// Get active route for a ship.
    pub fn get_active_navigation_route(env: Env, ship_id: u64) -> Option<Route> {
        navigation_planner::get_active_route(&env, ship_id)
    }

    /// Set navigation settings for a ship.
    pub fn set_navigation_settings(
        env: Env,
        owner: Address,
        ship_id: u64,
        auto_avoid_hazards: bool,
        fuel_efficiency_mode: bool,
        max_fuel_per_route: i128,
    ) -> Result<(), NavError> {
        let settings = navigation_planner::NavSettings {
            ship_id,
            auto_avoid_hazards,
            fuel_efficiency_mode,
            max_fuel_per_route,
        };
        navigation_planner::set_nav_settings(&env, &owner, settings)
    }
}
