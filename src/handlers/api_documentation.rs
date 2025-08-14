use actix_web::{web, HttpResponse, Result};
use uuid::Uuid;
use sqlx::PgPool;
use crate::models::api_documentation::{ApiDocumentation, CreateApiDocumentation, UpdateApiDocumentation};
use crate::services::api_documentation::ApiDocumentationService;

pub async fn create_api_documentation(
    pool: web::Data<PgPool>,
    api_documentation_data: web::Json<CreateApiDocumentation>,
) -> Result<HttpResponse> {
    let service = ApiDocumentationService::new(pool.get_ref());
    
    match service.create(api_documentation_data.into_inner()).await {
        Ok(api_documentation) => Ok(HttpResponse::Created().json(api_documentation)),
        Err(e) => Ok(HttpResponse::InternalServerError().json(format!("Error: {}", e))),
    }
}

pub async fn get_api_documentation(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse> {
    let service = ApiDocumentationService::new(pool.get_ref());
    let api_documentation_id = path.into_inner();
    
    match service.get_by_id(api_documentation_id).await {
        Ok(Some(api_documentation)) => Ok(HttpResponse::Ok().json(api_documentation)),
        Ok(None) => Ok(HttpResponse::NotFound().json("ApiDocumentation not found")),
        Err(e) => Ok(HttpResponse::InternalServerError().json(format!("Error: {}", e))),
    }
}

pub async fn get_api_documentations(
    pool: web::Data<PgPool>,
    query: web::Query<PaginationParams>,
) -> Result<HttpResponse> {
    let service = ApiDocumentationService::new(pool.get_ref());
    
    match service.get_all(query.limit, query.offset).await {
        Ok(api_documentations) => Ok(HttpResponse::Ok().json(api_documentations)),
        Err(e) => Ok(HttpResponse::InternalServerError().json(format!("Error: {}", e))),
    }
}

pub async fn update_api_documentation(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
    api_documentation_data: web::Json<UpdateApiDocumentation>,
) -> Result<HttpResponse> {
    let service = ApiDocumentationService::new(pool.get_ref());
    let api_documentation_id = path.into_inner();
    
    match service.update(api_documentation_id, api_documentation_data.into_inner()).await {
        Ok(Some(api_documentation)) => Ok(HttpResponse::Ok().json(api_documentation)),
        Ok(None) => Ok(HttpResponse::NotFound().json("ApiDocumentation not found")),
        Err(e) => Ok(HttpResponse::InternalServerError().json(format!("Error: {}", e))),
    }
}

pub async fn delete_api_documentation(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse> {
    let service = ApiDocumentationService::new(pool.get_ref());
    let api_documentation_id = path.into_inner();
    
    match service.delete(api_documentation_id).await {
        Ok(true) => Ok(HttpResponse::NoContent().finish()),
        Ok(false) => Ok(HttpResponse::NotFound().json("ApiDocumentation not found")),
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
