use actix_web::{web, HttpResponse, Result};
use uuid::Uuid;
use sqlx::PgPool;
use crate::models::testing_framework::{TestingFramework, CreateTestingFramework, UpdateTestingFramework};
use crate::services::testing_framework::TestingFrameworkService;

pub async fn create_testing_framework(
    pool: web::Data<PgPool>,
    testing_framework_data: web::Json<CreateTestingFramework>,
) -> Result<HttpResponse> {
    let service = TestingFrameworkService::new(pool.get_ref());
    
    match service.create(testing_framework_data.into_inner()).await {
        Ok(testing_framework) => Ok(HttpResponse::Created().json(testing_framework)),
        Err(e) => Ok(HttpResponse::InternalServerError().json(format!("Error: {}", e))),
    }
}

pub async fn get_testing_framework(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse> {
    let service = TestingFrameworkService::new(pool.get_ref());
    let testing_framework_id = path.into_inner();
    
    match service.get_by_id(testing_framework_id).await {
        Ok(Some(testing_framework)) => Ok(HttpResponse::Ok().json(testing_framework)),
        Ok(None) => Ok(HttpResponse::NotFound().json("TestingFramework not found")),
        Err(e) => Ok(HttpResponse::InternalServerError().json(format!("Error: {}", e))),
    }
}

pub async fn get_testing_frameworks(
    pool: web::Data<PgPool>,
    query: web::Query<PaginationParams>,
) -> Result<HttpResponse> {
    let service = TestingFrameworkService::new(pool.get_ref());
    
    match service.get_all(query.limit, query.offset).await {
        Ok(testing_frameworks) => Ok(HttpResponse::Ok().json(testing_frameworks)),
        Err(e) => Ok(HttpResponse::InternalServerError().json(format!("Error: {}", e))),
    }
}

pub async fn update_testing_framework(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
    testing_framework_data: web::Json<UpdateTestingFramework>,
) -> Result<HttpResponse> {
    let service = TestingFrameworkService::new(pool.get_ref());
    let testing_framework_id = path.into_inner();
    
    match service.update(testing_framework_id, testing_framework_data.into_inner()).await {
        Ok(Some(testing_framework)) => Ok(HttpResponse::Ok().json(testing_framework)),
        Ok(None) => Ok(HttpResponse::NotFound().json("TestingFramework not found")),
        Err(e) => Ok(HttpResponse::InternalServerError().json(format!("Error: {}", e))),
    }
}

pub async fn delete_testing_framework(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse> {
    let service = TestingFrameworkService::new(pool.get_ref());
    let testing_framework_id = path.into_inner();
    
    match service.delete(testing_framework_id).await {
        Ok(true) => Ok(HttpResponse::NoContent().finish()),
        Ok(false) => Ok(HttpResponse::NotFound().json("TestingFramework not found")),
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
