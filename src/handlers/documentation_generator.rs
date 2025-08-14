use actix_web::{web, HttpResponse, Result};
use uuid::Uuid;
use sqlx::PgPool;
use crate::models::documentation_generator::{DocumentationGenerator, CreateDocumentationGenerator, UpdateDocumentationGenerator};
use crate::services::documentation_generator::DocumentationGeneratorService;

pub async fn create_documentation_generator(
    pool: web::Data<PgPool>,
    documentation_generator_data: web::Json<CreateDocumentationGenerator>,
) -> Result<HttpResponse> {
    let service = DocumentationGeneratorService::new(pool.get_ref());
    
    match service.create(documentation_generator_data.into_inner()).await {
        Ok(documentation_generator) => Ok(HttpResponse::Created().json(documentation_generator)),
        Err(e) => Ok(HttpResponse::InternalServerError().json(format!("Error: {}", e))),
    }
}

pub async fn get_documentation_generator(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse> {
    let service = DocumentationGeneratorService::new(pool.get_ref());
    let documentation_generator_id = path.into_inner();
    
    match service.get_by_id(documentation_generator_id).await {
        Ok(Some(documentation_generator)) => Ok(HttpResponse::Ok().json(documentation_generator)),
        Ok(None) => Ok(HttpResponse::NotFound().json("DocumentationGenerator not found")),
        Err(e) => Ok(HttpResponse::InternalServerError().json(format!("Error: {}", e))),
    }
}

pub async fn get_documentation_generators(
    pool: web::Data<PgPool>,
    query: web::Query<PaginationParams>,
) -> Result<HttpResponse> {
    let service = DocumentationGeneratorService::new(pool.get_ref());
    
    match service.get_all(query.limit, query.offset).await {
        Ok(documentation_generators) => Ok(HttpResponse::Ok().json(documentation_generators)),
        Err(e) => Ok(HttpResponse::InternalServerError().json(format!("Error: {}", e))),
    }
}

pub async fn update_documentation_generator(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
    documentation_generator_data: web::Json<UpdateDocumentationGenerator>,
) -> Result<HttpResponse> {
    let service = DocumentationGeneratorService::new(pool.get_ref());
    let documentation_generator_id = path.into_inner();
    
    match service.update(documentation_generator_id, documentation_generator_data.into_inner()).await {
        Ok(Some(documentation_generator)) => Ok(HttpResponse::Ok().json(documentation_generator)),
        Ok(None) => Ok(HttpResponse::NotFound().json("DocumentationGenerator not found")),
        Err(e) => Ok(HttpResponse::InternalServerError().json(format!("Error: {}", e))),
    }
}

pub async fn delete_documentation_generator(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse> {
    let service = DocumentationGeneratorService::new(pool.get_ref());
    let documentation_generator_id = path.into_inner();
    
    match service.delete(documentation_generator_id).await {
        Ok(true) => Ok(HttpResponse::NoContent().finish()),
        Ok(false) => Ok(HttpResponse::NotFound().json("DocumentationGenerator not found")),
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
