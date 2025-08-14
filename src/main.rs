//! Universal API Testing Framework
//! Comprehensive testing platform that automatically generates test cases, performs load testing, and validates API contracts across different protocols.

use actix_web::{web, App, HttpServer, middleware::Logger};
use dotenv::dotenv;
use std::env;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use universal_api_testing_framework::config::Settings;
use universal_api_testing_framework::database::establish_connection;
use universal_api_testing_framework::handlers;
use universal_api_testing_framework::middleware;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();
    
    // Initialize tracing
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            env::var("RUST_LOG").unwrap_or_else(|_| "info".into()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let settings = Settings::new().expect("Failed to load settings");
    
    // Establish database connection
    let db_pool = establish_connection(&settings.database_url)
        .await
        .expect("Failed to connect to database");

    tracing::info!("🚀 Starting Universal API Testing Framework server on {}:{}", settings.host, settings.port);

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(db_pool.clone()))
            .app_data(web::Data::new(settings.clone()))
            .wrap(Logger::default())
            .wrap(middleware::cors())
            .wrap(middleware::auth::Auth)
            .service(
                web::scope("/api/v1")
                    .service(handlers::health::health_check)
            )
    })
    .bind((settings.host.clone(), settings.port))?
    .run()
    .await
}
