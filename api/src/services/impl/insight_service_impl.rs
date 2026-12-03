//! Read side of AI results stored per farm: soil tests and crop predictions.
//! (They are written by job handlers in `services::job_executor_service`.)

use crate::services::insight_service::InsightServiceTrait;
use diesel::prelude::*;

use crate::constants::FarmAction;
use crate::constants::Status;
use crate::exceptions::AppException;
use crate::models::database::{crop_prediction, soil_data};
use crate::models::database::{CropPrediction, SoilData};
use crate::models::{CropPredictionDto, SoilTestDto};
use crate::services::authorize;
use crate::utils::db::{self, DbPool};
use crate::utils::AuthUser;
use crate::utils::{Page, ValidPage};

pub struct InsightServiceImpl {
    pool: DbPool,
}

impl InsightServiceImpl {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }
}

impl InsightServiceTrait for InsightServiceImpl {
    async fn soil_tests(
        &self,
        actor: AuthUser,
        farm_id: i32,
        page: ValidPage,
    ) -> Result<Page<SoilTestDto>, AppException> {
        db::run(&self.pool, move |conn| {
            authorize(conn, &actor, farm_id, FarmAction::View)?;
            let base = || {
                soil_data::table
                    .filter(soil_data::farm_id.eq(farm_id))
                    .filter(soil_data::status.eq(Status::Active.code()))
            };
            let total: i64 = base().count().get_result(conn)?;
            let items = base()
                .order((soil_data::created_at.desc(), soil_data::soil_data_id.desc()))
                .limit(page.limit)
                .offset(page.offset)
                .select(SoilData::as_select())
                .load(conn)?
                .into_iter()
                .map(SoilTestDto::from)
                .collect();
            Ok(Page {
                items,
                total,
                limit: page.limit,
                offset: page.offset,
            })
        })
        .await
    }

    async fn soil_test(
        &self,
        actor: AuthUser,
        farm_id: i32,
        id: i32,
    ) -> Result<SoilTestDto, AppException> {
        db::run(&self.pool, move |conn| {
            authorize(conn, &actor, farm_id, FarmAction::View)?;
            soil_data::table
                .filter(soil_data::soil_data_id.eq(id))
                .filter(soil_data::farm_id.eq(farm_id))
                .select(SoilData::as_select())
                .first(conn)
                .optional()?
                .map(SoilTestDto::from)
                .ok_or(AppException::NotFound("soil test"))
        })
        .await
    }

    async fn crop_predictions(
        &self,
        actor: AuthUser,
        farm_id: i32,
        page: ValidPage,
    ) -> Result<Page<CropPredictionDto>, AppException> {
        db::run(&self.pool, move |conn| {
            authorize(conn, &actor, farm_id, FarmAction::View)?;
            let base = || crop_prediction::table.filter(crop_prediction::farm_id.eq(farm_id));
            let total: i64 = base().count().get_result(conn)?;
            let items = base()
                .order((
                    crop_prediction::created_at.desc(),
                    crop_prediction::crop_prediction_id.desc(),
                ))
                .limit(page.limit)
                .offset(page.offset)
                .select(CropPrediction::as_select())
                .load(conn)?
                .into_iter()
                .map(CropPredictionDto::from)
                .collect();
            Ok(Page {
                items,
                total,
                limit: page.limit,
                offset: page.offset,
            })
        })
        .await
    }
}
