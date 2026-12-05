//! Demo data created when `SEED=true` (or by `agriculture-api seed`). Local development only:
//! these credentials are public, so never enable SEED on a shared or production database.

pub const SEED_ADMIN_USERNAME: &str = "admin";
pub const SEED_ADMIN_EMAIL: &str = "admin@example.com";
pub const SEED_ADMIN_PASSWORD: &str = "Admin@12345";

pub const SEED_FARMER_NAME: &str = "Demo Farmer";
pub const SEED_FARMER_USERNAME: &str = "farmer";
pub const SEED_FARMER_EMAIL: &str = "farmer@example.com";
pub const SEED_FARMER_PASSWORD: &str = "Farmer@12345";

/// Inventory for the demo farm: (name, quantity, location, cost, selling price).
pub const SEED_INVENTORY: [(&str, i32, &str, f64, f64); 3] = [
    ("Urea", 20, "Store room", 270.0, 300.0),
    ("Paddy seeds", 50, "Store room", 45.0, 60.0),
    ("Drip pipes", 10, "Shed", 900.0, 1100.0),
];
