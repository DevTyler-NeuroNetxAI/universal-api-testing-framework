use actix_web::{web, HttpResponse, Result};
use uuid::Uuid;
use sqlx::PgPool;
use crate::models::rate_limiting::{RateLimiting, CreateRateLimiting, UpdateRateLimiting};
use crate::services::rate_limiting::RateLimitingService;

pub async fn create_rate_limiting(
    pool: web::Data<PgPool>,
    rate_limiting_data: web::Json<CreateRateLimiting>,
) -> Result<HttpResponse> {
    let service = RateLimitingService::new(pool.get_ref());
    
    match service.create(rate_limiting_data.into_inner()).await {
        Ok(rate_limiting) => Ok(HttpResponse::Created().json(rate_limiting)),
        Err(e) => Ok(HttpResponse::InternalServerError().json(format!("Error: {}", e))),
    }
}

pub async fn get_rate_limiting(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse> {
    let service = RateLimitingService::new(pool.get_ref());
    let rate_limiting_id = path.into_inner();
    
    match service.get_by_id(rate_limiting_id).await {
        Ok(Some(rate_limiting)) => Ok(HttpResponse::Ok().json(rate_limiting)),
        Ok(None) => Ok(HttpResponse::NotFound().json("RateLimiting not found")),
        Err(e) => Ok(HttpResponse::InternalServerError().json(format!("Error: {}", e))),
    }
}

pub async fn get_rate_limitings(
    pool: web::Data<PgPool>,
    query: web::Query<PaginationParams>,
) -> Result<HttpResponse> {
    let service = RateLimitingService::new(pool.get_ref());
    
    match service.get_all(query.limit, query.offset).await {
        Ok(rate_limitings) => Ok(HttpResponse::Ok().json(rate_limitings)),
        Err(e) => Ok(HttpResponse::InternalServerError().json(format!("Error: {}", e))),
    }
}

pub async fn update_rate_limiting(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
    rate_limiting_data: web::Json<UpdateRateLimiting>,
) -> Result<HttpResponse> {
    let service = RateLimitingService::new(pool.get_ref());
    let rate_limiting_id = path.into_inner();
    
    match service.update(rate_limiting_id, rate_limiting_data.into_inner()).await {
        Ok(Some(rate_limiting)) => Ok(HttpResponse::Ok().json(rate_limiting)),
        Ok(None) => Ok(HttpResponse::NotFound().json("RateLimiting not found")),
        Err(e) => Ok(HttpResponse::InternalServerError().json(format!("Error: {}", e))),
    }
}

pub async fn delete_rate_limiting(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse> {
    let service = RateLimitingService::new(pool.get_ref());
    let rate_limiting_id = path.into_inner();
    
    match service.delete(rate_limiting_id).await {
        Ok(true) => Ok(HttpResponse::NoContent().finish()),
        Ok(false) => Ok(HttpResponse::NotFound().json("RateLimiting not found")),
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
