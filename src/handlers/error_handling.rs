use actix_web::{web, HttpResponse, Result};
use uuid::Uuid;
use sqlx::PgPool;
use crate::models::error_handling::{ErrorHandling, CreateErrorHandling, UpdateErrorHandling};
use crate::services::error_handling::ErrorHandlingService;

pub async fn create_error_handling(
    pool: web::Data<PgPool>,
    error_handling_data: web::Json<CreateErrorHandling>,
) -> Result<HttpResponse> {
    let service = ErrorHandlingService::new(pool.get_ref());
    
    match service.create(error_handling_data.into_inner()).await {
        Ok(error_handling) => Ok(HttpResponse::Created().json(error_handling)),
        Err(e) => Ok(HttpResponse::InternalServerError().json(format!("Error: {}", e))),
    }
}

pub async fn get_error_handling(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse> {
    let service = ErrorHandlingService::new(pool.get_ref());
    let error_handling_id = path.into_inner();
    
    match service.get_by_id(error_handling_id).await {
        Ok(Some(error_handling)) => Ok(HttpResponse::Ok().json(error_handling)),
        Ok(None) => Ok(HttpResponse::NotFound().json("ErrorHandling not found")),
        Err(e) => Ok(HttpResponse::InternalServerError().json(format!("Error: {}", e))),
    }
}

pub async fn get_error_handlings(
    pool: web::Data<PgPool>,
    query: web::Query<PaginationParams>,
) -> Result<HttpResponse> {
    let service = ErrorHandlingService::new(pool.get_ref());
    
    match service.get_all(query.limit, query.offset).await {
        Ok(error_handlings) => Ok(HttpResponse::Ok().json(error_handlings)),
        Err(e) => Ok(HttpResponse::InternalServerError().json(format!("Error: {}", e))),
    }
}

pub async fn update_error_handling(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
    error_handling_data: web::Json<UpdateErrorHandling>,
) -> Result<HttpResponse> {
    let service = ErrorHandlingService::new(pool.get_ref());
    let error_handling_id = path.into_inner();
    
    match service.update(error_handling_id, error_handling_data.into_inner()).await {
        Ok(Some(error_handling)) => Ok(HttpResponse::Ok().json(error_handling)),
        Ok(None) => Ok(HttpResponse::NotFound().json("ErrorHandling not found")),
        Err(e) => Ok(HttpResponse::InternalServerError().json(format!("Error: {}", e))),
    }
}

pub async fn delete_error_handling(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse> {
    let service = ErrorHandlingService::new(pool.get_ref());
    let error_handling_id = path.into_inner();
    
    match service.delete(error_handling_id).await {
        Ok(true) => Ok(HttpResponse::NoContent().finish()),
        Ok(false) => Ok(HttpResponse::NotFound().json("ErrorHandling not found")),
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
