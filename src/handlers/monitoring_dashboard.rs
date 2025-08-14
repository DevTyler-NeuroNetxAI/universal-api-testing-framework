use actix_web::{web, HttpResponse, Result};
use uuid::Uuid;
use sqlx::PgPool;
use crate::models::monitoring_dashboard::{MonitoringDashboard, CreateMonitoringDashboard, UpdateMonitoringDashboard};
use crate::services::monitoring_dashboard::MonitoringDashboardService;

pub async fn create_monitoring_dashboard(
    pool: web::Data<PgPool>,
    monitoring_dashboard_data: web::Json<CreateMonitoringDashboard>,
) -> Result<HttpResponse> {
    let service = MonitoringDashboardService::new(pool.get_ref());
    
    match service.create(monitoring_dashboard_data.into_inner()).await {
        Ok(monitoring_dashboard) => Ok(HttpResponse::Created().json(monitoring_dashboard)),
        Err(e) => Ok(HttpResponse::InternalServerError().json(format!("Error: {}", e))),
    }
}

pub async fn get_monitoring_dashboard(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse> {
    let service = MonitoringDashboardService::new(pool.get_ref());
    let monitoring_dashboard_id = path.into_inner();
    
    match service.get_by_id(monitoring_dashboard_id).await {
        Ok(Some(monitoring_dashboard)) => Ok(HttpResponse::Ok().json(monitoring_dashboard)),
        Ok(None) => Ok(HttpResponse::NotFound().json("MonitoringDashboard not found")),
        Err(e) => Ok(HttpResponse::InternalServerError().json(format!("Error: {}", e))),
    }
}

pub async fn get_monitoring_dashboards(
    pool: web::Data<PgPool>,
    query: web::Query<PaginationParams>,
) -> Result<HttpResponse> {
    let service = MonitoringDashboardService::new(pool.get_ref());
    
    match service.get_all(query.limit, query.offset).await {
        Ok(monitoring_dashboards) => Ok(HttpResponse::Ok().json(monitoring_dashboards)),
        Err(e) => Ok(HttpResponse::InternalServerError().json(format!("Error: {}", e))),
    }
}

pub async fn update_monitoring_dashboard(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
    monitoring_dashboard_data: web::Json<UpdateMonitoringDashboard>,
) -> Result<HttpResponse> {
    let service = MonitoringDashboardService::new(pool.get_ref());
    let monitoring_dashboard_id = path.into_inner();
    
    match service.update(monitoring_dashboard_id, monitoring_dashboard_data.into_inner()).await {
        Ok(Some(monitoring_dashboard)) => Ok(HttpResponse::Ok().json(monitoring_dashboard)),
        Ok(None) => Ok(HttpResponse::NotFound().json("MonitoringDashboard not found")),
        Err(e) => Ok(HttpResponse::InternalServerError().json(format!("Error: {}", e))),
    }
}

pub async fn delete_monitoring_dashboard(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse> {
    let service = MonitoringDashboardService::new(pool.get_ref());
    let monitoring_dashboard_id = path.into_inner();
    
    match service.delete(monitoring_dashboard_id).await {
        Ok(true) => Ok(HttpResponse::NoContent().finish()),
        Ok(false) => Ok(HttpResponse::NotFound().json("MonitoringDashboard not found")),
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
