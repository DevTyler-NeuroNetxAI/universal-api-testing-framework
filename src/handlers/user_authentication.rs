use actix_web::{web, HttpResponse, Result};
use uuid::Uuid;
use sqlx::PgPool;
use crate::models::user_authentication::{UserAuthentication, CreateUserAuthentication, UpdateUserAuthentication};
use crate::services::user_authentication::UserAuthenticationService;

pub async fn create_user_authentication(
    pool: web::Data<PgPool>,
    user_authentication_data: web::Json<CreateUserAuthentication>,
) -> Result<HttpResponse> {
    let service = UserAuthenticationService::new(pool.get_ref());
    
    match service.create(user_authentication_data.into_inner()).await {
        Ok(user_authentication) => Ok(HttpResponse::Created().json(user_authentication)),
        Err(e) => Ok(HttpResponse::InternalServerError().json(format!("Error: {}", e))),
    }
}

pub async fn get_user_authentication(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse> {
    let service = UserAuthenticationService::new(pool.get_ref());
    let user_authentication_id = path.into_inner();
    
    match service.get_by_id(user_authentication_id).await {
        Ok(Some(user_authentication)) => Ok(HttpResponse::Ok().json(user_authentication)),
        Ok(None) => Ok(HttpResponse::NotFound().json("UserAuthentication not found")),
        Err(e) => Ok(HttpResponse::InternalServerError().json(format!("Error: {}", e))),
    }
}

pub async fn get_user_authentications(
    pool: web::Data<PgPool>,
    query: web::Query<PaginationParams>,
) -> Result<HttpResponse> {
    let service = UserAuthenticationService::new(pool.get_ref());
    
    match service.get_all(query.limit, query.offset).await {
        Ok(user_authentications) => Ok(HttpResponse::Ok().json(user_authentications)),
        Err(e) => Ok(HttpResponse::InternalServerError().json(format!("Error: {}", e))),
    }
}

pub async fn update_user_authentication(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
    user_authentication_data: web::Json<UpdateUserAuthentication>,
) -> Result<HttpResponse> {
    let service = UserAuthenticationService::new(pool.get_ref());
    let user_authentication_id = path.into_inner();
    
    match service.update(user_authentication_id, user_authentication_data.into_inner()).await {
        Ok(Some(user_authentication)) => Ok(HttpResponse::Ok().json(user_authentication)),
        Ok(None) => Ok(HttpResponse::NotFound().json("UserAuthentication not found")),
        Err(e) => Ok(HttpResponse::InternalServerError().json(format!("Error: {}", e))),
    }
}

pub async fn delete_user_authentication(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse> {
    let service = UserAuthenticationService::new(pool.get_ref());
    let user_authentication_id = path.into_inner();
    
    match service.delete(user_authentication_id).await {
        Ok(true) => Ok(HttpResponse::NoContent().finish()),
        Ok(false) => Ok(HttpResponse::NotFound().json("UserAuthentication not found")),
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
