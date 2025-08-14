use actix_web::{web, HttpResponse, Result};
use uuid::Uuid;
use sqlx::PgPool;
use crate::models::deployment_pipeline::{DeploymentPipeline, CreateDeploymentPipeline, UpdateDeploymentPipeline};
use crate::services::deployment_pipeline::DeploymentPipelineService;

pub async fn create_deployment_pipeline(
    pool: web::Data<PgPool>,
    deployment_pipeline_data: web::Json<CreateDeploymentPipeline>,
) -> Result<HttpResponse> {
    let service = DeploymentPipelineService::new(pool.get_ref());
    
    match service.create(deployment_pipeline_data.into_inner()).await {
        Ok(deployment_pipeline) => Ok(HttpResponse::Created().json(deployment_pipeline)),
        Err(e) => Ok(HttpResponse::InternalServerError().json(format!("Error: {}", e))),
    }
}

pub async fn get_deployment_pipeline(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse> {
    let service = DeploymentPipelineService::new(pool.get_ref());
    let deployment_pipeline_id = path.into_inner();
    
    match service.get_by_id(deployment_pipeline_id).await {
        Ok(Some(deployment_pipeline)) => Ok(HttpResponse::Ok().json(deployment_pipeline)),
        Ok(None) => Ok(HttpResponse::NotFound().json("DeploymentPipeline not found")),
        Err(e) => Ok(HttpResponse::InternalServerError().json(format!("Error: {}", e))),
    }
}

pub async fn get_deployment_pipelines(
    pool: web::Data<PgPool>,
    query: web::Query<PaginationParams>,
) -> Result<HttpResponse> {
    let service = DeploymentPipelineService::new(pool.get_ref());
    
    match service.get_all(query.limit, query.offset).await {
        Ok(deployment_pipelines) => Ok(HttpResponse::Ok().json(deployment_pipelines)),
        Err(e) => Ok(HttpResponse::InternalServerError().json(format!("Error: {}", e))),
    }
}

pub async fn update_deployment_pipeline(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
    deployment_pipeline_data: web::Json<UpdateDeploymentPipeline>,
) -> Result<HttpResponse> {
    let service = DeploymentPipelineService::new(pool.get_ref());
    let deployment_pipeline_id = path.into_inner();
    
    match service.update(deployment_pipeline_id, deployment_pipeline_data.into_inner()).await {
        Ok(Some(deployment_pipeline)) => Ok(HttpResponse::Ok().json(deployment_pipeline)),
        Ok(None) => Ok(HttpResponse::NotFound().json("DeploymentPipeline not found")),
        Err(e) => Ok(HttpResponse::InternalServerError().json(format!("Error: {}", e))),
    }
}

pub async fn delete_deployment_pipeline(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse> {
    let service = DeploymentPipelineService::new(pool.get_ref());
    let deployment_pipeline_id = path.into_inner();
    
    match service.delete(deployment_pipeline_id).await {
        Ok(true) => Ok(HttpResponse::NoContent().finish()),
        Ok(false) => Ok(HttpResponse::NotFound().json("DeploymentPipeline not found")),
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
