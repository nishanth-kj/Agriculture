//! Local/demo data, created when `SEED=true` (at startup) or by `agriculture-api seed`.
//!
//! The accounts and inventory are defined in `config/seed_config.rs`. Running it again is
//! safe: the admin is created or updated, and the farmer with their farm and inventory is
//! created only once.

use crate::config::{
    AppConfig, SEED_ADMIN_EMAIL, SEED_ADMIN_PASSWORD, SEED_ADMIN_USERNAME, SEED_FARMER_EMAIL,
    SEED_FARMER_NAME, SEED_FARMER_PASSWORD, SEED_FARMER_USERNAME, SEED_INVENTORY,
};
use crate::constants::GlobalRole;
use crate::exceptions::AppException;
use crate::models::{CreateInventoryRequest, RegisterRequest};
use crate::services::seed_service::SeedServiceTrait;
use crate::services::{
    AdminServiceImpl, AdminServiceTrait, AuthServiceImpl, AuthServiceTrait, InventoryServiceImpl,
    InventoryServiceTrait,
};
use crate::utils::{AuthUser, DbPool, LoggerUtil};

pub struct SeedServiceImpl {
    pool: DbPool,
    config: AppConfig,
}

impl SeedServiceImpl {
    pub fn new(pool: DbPool, config: AppConfig) -> Self {
        Self { pool, config }
    }

    async fn seed_admin(&self) -> Result<(), AppException> {
        AdminServiceImpl::new(self.pool.clone(), self.config.password_algorithm)
            .bootstrap_admin(
                SEED_ADMIN_USERNAME,
                Some(SEED_ADMIN_EMAIL),
                SEED_ADMIN_PASSWORD,
            )
            .await?;
        LoggerUtil::info(&format!("seed: admin '{SEED_ADMIN_USERNAME}' ready"));
        Ok(())
    }

    async fn seed_farmer(&self) -> Result<(), AppException> {
        let request = RegisterRequest {
            name: SEED_FARMER_NAME.into(),
            email: Some(SEED_FARMER_EMAIL.into()),
            username: Some(SEED_FARMER_USERNAME.into()),
            password: SEED_FARMER_PASSWORD.into(),
        }
        .validate()?;

        let auth = AuthServiceImpl::new(self.pool.clone(), &self.config);
        let outcome = match auth.register(request, None).await {
            Ok(outcome) => outcome,
            Err(AppException::Conflict(_)) => {
                LoggerUtil::info(&format!(
                    "seed: farmer '{SEED_FARMER_USERNAME}' already exists"
                ));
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
        for (name, quantity, location, cost, selling_price) in SEED_INVENTORY {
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
            "seed: farmer '{SEED_FARMER_USERNAME}' with farm {farm_id} and {} inventory items",
            SEED_INVENTORY.len()
        ));
        Ok(())
    }
}

impl SeedServiceTrait for SeedServiceImpl {
    async fn run(&self) -> Result<(), AppException> {
        self.seed_admin().await?;
        self.seed_farmer().await
    }
}
