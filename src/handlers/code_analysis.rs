use actix_web::{web, HttpResponse, Result};
use uuid::Uuid;
use sqlx::PgPool;
use crate::models::code_analysis::{CodeAnalysis, CreateCodeAnalysis, UpdateCodeAnalysis};
use crate::services::code_analysis::CodeAnalysisService;

pub async fn create_code_analysis(
    pool: web::Data<PgPool>,
    code_analysis_data: web::Json<CreateCodeAnalysis>,
) -> Result<HttpResponse> {
    let service = CodeAnalysisService::new(pool.get_ref());
    
    match service.create(code_analysis_data.into_inner()).await {
        Ok(code_analysis) => Ok(HttpResponse::Created().json(code_analysis)),
        Err(e) => Ok(HttpResponse::InternalServerError().json(format!("Error: {}", e))),
    }
}

pub async fn get_code_analysis(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse> {
    let service = CodeAnalysisService::new(pool.get_ref());
    let code_analysis_id = path.into_inner();
    
    match service.get_by_id(code_analysis_id).await {
        Ok(Some(code_analysis)) => Ok(HttpResponse::Ok().json(code_analysis)),
        Ok(None) => Ok(HttpResponse::NotFound().json("CodeAnalysis not found")),
        Err(e) => Ok(HttpResponse::InternalServerError().json(format!("Error: {}", e))),
    }
}

pub async fn get_code_analysiss(
    pool: web::Data<PgPool>,
    query: web::Query<PaginationParams>,
) -> Result<HttpResponse> {
    let service = CodeAnalysisService::new(pool.get_ref());
    
    match service.get_all(query.limit, query.offset).await {
        Ok(code_analysiss) => Ok(HttpResponse::Ok().json(code_analysiss)),
        Err(e) => Ok(HttpResponse::InternalServerError().json(format!("Error: {}", e))),
    }
}

pub async fn update_code_analysis(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
    code_analysis_data: web::Json<UpdateCodeAnalysis>,
) -> Result<HttpResponse> {
    let service = CodeAnalysisService::new(pool.get_ref());
    let code_analysis_id = path.into_inner();
    
    match service.update(code_analysis_id, code_analysis_data.into_inner()).await {
        Ok(Some(code_analysis)) => Ok(HttpResponse::Ok().json(code_analysis)),
        Ok(None) => Ok(HttpResponse::NotFound().json("CodeAnalysis not found")),
        Err(e) => Ok(HttpResponse::InternalServerError().json(format!("Error: {}", e))),
    }
}

pub async fn delete_code_analysis(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse> {
    let service = CodeAnalysisService::new(pool.get_ref());
    let code_analysis_id = path.into_inner();
    
    match service.delete(code_analysis_id).await {
        Ok(true) => Ok(HttpResponse::NoContent().finish()),
        Ok(false) => Ok(HttpResponse::NotFound().json("CodeAnalysis not found")),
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
