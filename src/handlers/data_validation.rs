use actix_web::{web, HttpResponse, Result};
use uuid::Uuid;
use sqlx::PgPool;
use crate::models::data_validation::{DataValidation, CreateDataValidation, UpdateDataValidation};
use crate::services::data_validation::DataValidationService;

pub async fn create_data_validation(
    pool: web::Data<PgPool>,
    data_validation_data: web::Json<CreateDataValidation>,
) -> Result<HttpResponse> {
    let service = DataValidationService::new(pool.get_ref());
    
    match service.create(data_validation_data.into_inner()).await {
        Ok(data_validation) => Ok(HttpResponse::Created().json(data_validation)),
        Err(e) => Ok(HttpResponse::InternalServerError().json(format!("Error: {}", e))),
    }
}

pub async fn get_data_validation(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse> {
    let service = DataValidationService::new(pool.get_ref());
    let data_validation_id = path.into_inner();
    
    match service.get_by_id(data_validation_id).await {
        Ok(Some(data_validation)) => Ok(HttpResponse::Ok().json(data_validation)),
        Ok(None) => Ok(HttpResponse::NotFound().json("DataValidation not found")),
        Err(e) => Ok(HttpResponse::InternalServerError().json(format!("Error: {}", e))),
    }
}

pub async fn get_data_validations(
    pool: web::Data<PgPool>,
    query: web::Query<PaginationParams>,
) -> Result<HttpResponse> {
    let service = DataValidationService::new(pool.get_ref());
    
    match service.get_all(query.limit, query.offset).await {
        Ok(data_validations) => Ok(HttpResponse::Ok().json(data_validations)),
        Err(e) => Ok(HttpResponse::InternalServerError().json(format!("Error: {}", e))),
    }
}

pub async fn update_data_validation(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
    data_validation_data: web::Json<UpdateDataValidation>,
) -> Result<HttpResponse> {
    let service = DataValidationService::new(pool.get_ref());
    let data_validation_id = path.into_inner();
    
    match service.update(data_validation_id, data_validation_data.into_inner()).await {
        Ok(Some(data_validation)) => Ok(HttpResponse::Ok().json(data_validation)),
        Ok(None) => Ok(HttpResponse::NotFound().json("DataValidation not found")),
        Err(e) => Ok(HttpResponse::InternalServerError().json(format!("Error: {}", e))),
    }
}

pub async fn delete_data_validation(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse> {
    let service = DataValidationService::new(pool.get_ref());
    let data_validation_id = path.into_inner();
    
    match service.delete(data_validation_id).await {
        Ok(true) => Ok(HttpResponse::NoContent().finish()),
        Ok(false) => Ok(HttpResponse::NotFound().json("DataValidation not found")),
        Err(e) => Ok(HttpResponse::InternalServerError().json(format!("Error: {}", e))),
    }
}

#[derive(serde::Deserialize)]
pub struct PaginationParams {
    #[serde(default = "default_limit")]
    pub limit: i64,
    #[serde(default)]
    pub offset: i64,
}

fn default_limit() -> i64 {
    50
}
