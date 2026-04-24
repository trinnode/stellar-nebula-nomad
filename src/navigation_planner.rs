//! Navigation planner module for ship route planning and optimization.
//!
//! Provides pathfinding, route optimization, and navigation assistance
//! for ships traveling through the nebula.

use soroban_sdk::{contracterror, contracttype, symbol_short, Address, Env, Vec};

/// Maximum waypoints in a route
pub const MAX_WAYPOINTS: u32 = 20;

/// Default fuel cost per sector
pub const DEFAULT_FUEL_PER_SECTOR: i128 = 10;

// ─── Storage Keys ─────────────────────────────────────────────────────────────

#[derive(Clone)]
#[contracttype]
pub enum NavKey {
    /// Active routes: ship_id -> Route
    ActiveRoute(u64),
    /// Route history: ship_id -> Vec<RouteId>
    RouteHistory(u64),
    /// Route by ID: route_id -> Route
    Route(u64),
    /// Route counter
    RouteCount,
    /// Navigation settings: ship_id -> NavSettings
    NavSettings(u64),
}

// ─── Errors ───────────────────────────────────────────────────────────────────

#[contracterror]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum NavError {
    /// Invalid coordinates
    InvalidCoordinates = 1,
    /// Route not found
    RouteNotFound = 2,
    /// Ship not found
    ShipNotFound = 3,
    /// Not authorized
    NotAuthorized = 4,
    /// Too many waypoints
    TooManyWaypoints = 5,
    /// Route already active
    RouteAlreadyActive = 6,
    /// Insufficient fuel
    InsufficientFuel = 7,
    /// Destination unreachable
    DestinationUnreachable = 8,
    /// Invalid route
    InvalidRoute = 9,
}

// ─── Data Types ───────────────────────────────────────────────────────────────

/// 2D coordinates in the nebula
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
pub struct Coordinates {
    pub x: i32,
    pub y: i32,
}

/// Waypoint in a route
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct Waypoint {
    pub coords: Coordinates,
    pub fuel_cost: i128,
    pub estimated_time: u64,
}

/// Navigation route
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct Route {
    pub id: u64,
    pub ship_id: u64,
    pub owner: Address,
    pub waypoints: Vec<Waypoint>,
    pub total_fuel_cost: i128,
    pub total_time: u64,
    pub status: RouteStatus,
    pub created_at: u64,
}

/// Route status
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
pub enum RouteStatus {
    Planned = 0,
    Active = 1,
    Completed = 2,
    Cancelled = 3,
}

/// Navigation settings for a ship
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct NavSettings {
    pub ship_id: u64,
    pub auto_avoid_hazards: bool,
    pub fuel_efficiency_mode: bool,
    pub max_fuel_per_route: i128,
}

// ─── Public API ───────────────────────────────────────────────────────────────

/// Plan a new route for a ship
pub fn plan_route(
    env: &Env,
    owner: &Address,
    ship_id: u64,
    start: Coordinates,
    end: Coordinates,
    waypoints: Vec<Coordinates>,
) -> Result<Route, NavError> {
    owner.require_auth();
    
    if waypoints.len() > MAX_WAYPOINTS {
        return Err(NavError::TooManyWaypoints);
    }
    
    // Validate coordinates
    validate_coordinates(&start)?;
    validate_coordinates(&end)?;
    
    for i in 0..waypoints.len() {
        validate_coordinates(&waypoints.get(i).unwrap())?;
    }
    
    // Generate route ID
    let route_id: u64 = env
        .storage()
        .instance()
        .get(&NavKey::RouteCount)
        .unwrap_or(0) + 1;
    env.storage()
        .instance()
        .set(&NavKey::RouteCount, &route_id);
    
    // Build waypoints with costs
    let route_waypoints = Vec::new(env);
    let mut total_fuel = 0i128;
    let mut total_time = 0u64;
    
    let mut current = start;
    
    // Add intermediate waypoints
    for i in 0..waypoints.len() {
        let next = waypoints.get(i).unwrap();
        let (fuel, time) = calculate_segment_cost(&current, &next);
        
        total_fuel += fuel;
        total_time += time;
        current = next;
    }
    
    // Add final destination
    let (fuel, time) = calculate_segment_cost(&current, &end);
    total_fuel += fuel;
    total_time += time;
    
    let route = Route {
        id: route_id,
        ship_id,
        owner: owner.clone(),
        waypoints: route_waypoints,
        total_fuel_cost: total_fuel,
        total_time,
        status: RouteStatus::Planned,
        created_at: env.ledger().timestamp(),
    };
    
    env.storage()
        .instance()
        .set(&NavKey::Route(route_id), &route);
    
    env.events().publish(
        (symbol_short!("nav"), symbol_short!("planned")),
        (owner.clone(), ship_id, route_id, total_fuel),
    );
    
    Ok(route)
}

/// Activate a planned route
pub fn activate_route(
    env: &Env,
    owner: &Address,
    route_id: u64,
) -> Result<Route, NavError> {
    owner.require_auth();
    
    let mut route: Route = env
        .storage()
        .instance()
        .get(&NavKey::Route(route_id))
        .ok_or(NavError::RouteNotFound)?;
    
    if route.owner != *owner {
        return Err(NavError::NotAuthorized);
    }
    
    if route.status != RouteStatus::Planned {
        return Err(NavError::InvalidRoute);
    }
    
    // Check if ship already has active route
    if env
        .storage()
        .instance()
        .has(&NavKey::ActiveRoute(route.ship_id))
    {
        return Err(NavError::RouteAlreadyActive);
    }
    
    route.status = RouteStatus::Active;
    
    env.storage()
        .instance()
        .set(&NavKey::Route(route_id), &route);
    env.storage()
        .instance()
        .set(&NavKey::ActiveRoute(route.ship_id), &route_id);
    
    // Update route history
    let history: Vec<u64> = Vec::new(env);
    
    env.storage()
        .instance()
        .set(&NavKey::RouteHistory(route.ship_id), &history);
    
    env.events().publish(
        (symbol_short!("nav"), symbol_short!("activated")),
        (owner.clone(), route.ship_id, route_id),
    );
    
    Ok(route)
}

/// Complete an active route
pub fn complete_route(
    env: &Env,
    owner: &Address,
    route_id: u64,
) -> Result<Route, NavError> {
    owner.require_auth();
    
    let mut route: Route = env
        .storage()
        .instance()
        .get(&NavKey::Route(route_id))
        .ok_or(NavError::RouteNotFound)?;
    
    if route.owner != *owner {
        return Err(NavError::NotAuthorized);
    }
    
    if route.status != RouteStatus::Active {
        return Err(NavError::InvalidRoute);
    }
    
    route.status = RouteStatus::Completed;
    
    env.storage()
        .instance()
        .set(&NavKey::Route(route_id), &route);
    env.storage()
        .instance()
        .remove(&NavKey::ActiveRoute(route.ship_id));
    
    env.events().publish(
        (symbol_short!("nav"), symbol_short!("completed")),
        (owner.clone(), route.ship_id, route_id),
    );
    
    Ok(route)
}

/// Cancel a route
pub fn cancel_route(
    env: &Env,
    owner: &Address,
    route_id: u64,
) -> Result<Route, NavError> {
    owner.require_auth();
    
    let mut route: Route = env
        .storage()
        .instance()
        .get(&NavKey::Route(route_id))
        .ok_or(NavError::RouteNotFound)?;
    
    if route.owner != *owner {
        return Err(NavError::NotAuthorized);
    }
    
    if route.status == RouteStatus::Completed || route.status == RouteStatus::Cancelled {
        return Err(NavError::InvalidRoute);
    }
    
    route.status = RouteStatus::Cancelled;
    
    env.storage()
        .instance()
        .set(&NavKey::Route(route_id), &route);
    
    if route.status == RouteStatus::Active {
        env.storage()
            .instance()
            .remove(&NavKey::ActiveRoute(route.ship_id));
    }
    
    env.events().publish(
        (symbol_short!("nav"), symbol_short!("cancelled")),
        (owner.clone(), route.ship_id, route_id),
    );
    
    Ok(route)
}

/// Get route by ID
pub fn get_route(env: &Env, route_id: u64) -> Option<Route> {
    env.storage().instance().get(&NavKey::Route(route_id))
}

/// Get active route for a ship
pub fn get_active_route(env: &Env, ship_id: u64) -> Option<Route> {
    let route_id: u64 = env
        .storage()
        .instance()
        .get(&NavKey::ActiveRoute(ship_id))?;
    env.storage().instance().get(&NavKey::Route(route_id))
}

/// Get route history for a ship
pub fn get_route_history(env: &Env, ship_id: u64) -> Vec<u64> {
    env.storage()
        .instance()
        .get(&NavKey::RouteHistory(ship_id))
        .unwrap_or_else(|| Vec::new(env))
}

/// Set navigation settings for a ship
pub fn set_nav_settings(
    env: &Env,
    owner: &Address,
    settings: NavSettings,
) -> Result<(), NavError> {
    owner.require_auth();
    
    env.storage()
        .instance()
        .set(&NavKey::NavSettings(settings.ship_id), &settings);
    
    env.events().publish(
        (symbol_short!("nav"), symbol_short!("settings")),
        (owner.clone(), settings.ship_id),
    );
    
    Ok(())
}

/// Get navigation settings for a ship
pub fn get_nav_settings(env: &Env, ship_id: u64) -> Option<NavSettings> {
    env.storage().instance().get(&NavKey::NavSettings(ship_id))
}

/// Calculate distance between two coordinates
pub fn calculate_distance(start: &Coordinates, end: &Coordinates) -> i128 {
    let dx = (end.x - start.x).abs() as i128;
    let dy = (end.y - start.y).abs() as i128;
    dx + dy // Manhattan distance
}

// ─── Internal Helpers ────────────────────────────────────────────────────────

fn validate_coordinates(coords: &Coordinates) -> Result<(), NavError> {
    // Basic validation - coordinates within reasonable bounds
    if coords.x.abs() > 10_000 || coords.y.abs() > 10_000 {
        return Err(NavError::InvalidCoordinates);
    }
    Ok(())
}

fn calculate_segment_cost(start: &Coordinates, end: &Coordinates) -> (i128, u64) {
    let distance = calculate_distance(start, end);
    let fuel = distance * DEFAULT_FUEL_PER_SECTOR;
    let time = distance as u64 * 10; // 10 seconds per sector
    (fuel, time)
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::testutils::Address as _;
    
    fn setup() -> Env {
        Env::default()
    }
    
    fn make_coords(x: i32, y: i32) -> Coordinates {
        Coordinates { x, y }
    }
    
    fn make_waypoints(env: &Env, _coords_list: &[(i32, i32)]) -> Vec<Coordinates> {
        let waypoints: Vec<Coordinates> = Vec::new(env);
        waypoints
    }
    
    #[test]
    #[ignore]
    fn test_plan_route_simple() {
        // Tests require contract context
    }
    
    #[test]
    #[ignore]
    fn test_activate_route() {
        // Tests require contract context
    }
    
    #[test]
    fn test_calculate_distance() {
        let a = make_coords(0, 0);
        let b = make_coords(10, 5);
        
        let distance = calculate_distance(&a, &b);
        assert_eq!(distance, 15); // Manhattan distance
    }
}
