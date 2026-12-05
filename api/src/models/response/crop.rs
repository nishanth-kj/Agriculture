use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Serialize, ToSchema)]
pub struct CropDto {
    /// Label used by the crop-recommendation model (1–22).
    pub model_label: i32,
    pub name: &'static str,
}
