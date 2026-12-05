//! Local/demo data, created when `SEED=true` (at startup) or by `agriculture-api seed`.
//!
//! Every value comes from the environment (`SEED_*`); nothing is hard-coded. Running it
//! again is safe: the admin is created or updated, and the farmer with their farm and
//! inventory is created only once.

use crate::config::AppConfig;
use crate::constants::GlobalRole;
use crate::exceptions::AppException;
use crate::models::{CreateInventoryRequest, RegisterRequest};
use crate::services::seed_service::SeedServiceTrait;
use crate::services::{
    AdminServiceImpl, AdminServiceTrait, AuthServiceImpl, AuthServiceTrait, InventoryServiceImpl,
    InventoryServiceTrait,
};
use crate::utils::{AuthUser, DbPool, EnvReader, LoggerUtil};

/// Inventory created for the demo farm: (name, quantity, location, cost, selling price).
const DEMO_INVENTORY: [(&str, i32, &str, f64, f64); 3] = [
    ("Urea", 20, "Store room", 270.0, 300.0),
    ("Paddy seeds", 50, "Store room", 45.0, 60.0),
    ("Drip pipes", 10, "Shed", 900.0, 1100.0),
];

pub struct SeedServiceImpl {
    pool: DbPool,
    config: AppConfig,
}

impl SeedServiceImpl {
    pub fn new(pool: DbPool, config: AppConfig) -> Self {
        Self { pool, config }
    }

    async fn seed_admin(&self, env: &EnvReader) -> Result<(), AppException> {
        let (Some(username), Some(password)) = (
            env.optional("SEED_ADMIN_USERNAME"),
            env.optional("SEED_ADMIN_PASSWORD"),
        ) else {
            LoggerUtil::info("seed: SEED_ADMIN_USERNAME/SEED_ADMIN_PASSWORD not set, no admin");
            return Ok(());
        };
        let email = env.optional("SEED_ADMIN_EMAIL");
        let admins = AdminServiceImpl::new(self.pool.clone(), self.config.password_algorithm);
        admins
            .bootstrap_admin(&username, email.as_deref(), &password)
            .await?;
        LoggerUtil::info(&format!("seed: admin '{username}' ready"));
        Ok(())
    }

    async fn seed_farmer(&self, env: &EnvReader) -> Result<(), AppException> {
        let (Some(username), Some(password)) = (
            env.optional("SEED_FARMER_USERNAME"),
            env.optional("SEED_FARMER_PASSWORD"),
        ) else {
            LoggerUtil::info("seed: SEED_FARMER_USERNAME/SEED_FARMER_PASSWORD not set, no farmer");
            return Ok(());
        };
        let request = RegisterRequest {
            name: env.string_or("SEED_FARMER_NAME", &username),
            email: env.optional("SEED_FARMER_EMAIL"),
            username: Some(username.clone()),
            password,
        }
        .validate()?;

        let auth = AuthServiceImpl::new(self.pool.clone(), &self.config);
        let outcome = match auth.register(request, None).await {
            Ok(outcome) => outcome,
            Err(AppException::Conflict(_)) => {
                LoggerUtil::info(&format!("seed: farmer '{username}' already exists"));
                return Ok(());
            }
            Err(e) => return Err(e),
        };

        let farmer = AuthUser {
            id: outcome.user.id,
            username: outcome.user.username.clone(),
            role: GlobalRole::Farmer,
        };
        let Some(farm_id) = outcome.user.farms.first().map(|f| f.farm_id) else {
            return Ok(());
        };
        let inventory = InventoryServiceImpl::new(self.pool.clone());
        for (name, quantity, location, cost, selling_price) in DEMO_INVENTORY {
            let item = CreateInventoryRequest {
                name: name.into(),
                quantity,
                location: location.into(),
                cost,
                selling_price,
            }
            .validate()?;
            inventory
                .create(farmer.clone(), farm_id, item, None)
                .await?;
        }
        LoggerUtil::info(&format!(
            "seed: farmer '{username}' with farm {farm_id} and {} inventory items",
            DEMO_INVENTORY.len()
        ));
        Ok(())
    }
}

impl SeedServiceTrait for SeedServiceImpl {
    async fn run(&self) -> Result<(), AppException> {
        // Read SEED_* values now; EnvReader is not shared between threads.
        let env = EnvReader::process();
        self.seed_admin(&env).await?;
        self.seed_farmer(&env).await
    }
}
