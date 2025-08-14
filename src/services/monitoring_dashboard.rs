use anyhow::Result;
use sqlx::PgPool;
use uuid::Uuid;
use chrono::Utc;
use crate::models::monitoring_dashboard::{MonitoringDashboard, CreateMonitoringDashboard, UpdateMonitoringDashboard};

pub struct MonitoringDashboardService<'a> {
    pool: &'a PgPool,
}

impl<'a> MonitoringDashboardService<'a> {
    pub fn new(pool: &'a PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, data: CreateMonitoringDashboard) -> Result<MonitoringDashboard> {
        let monitoring_dashboard = sqlx::query_as!(
            MonitoringDashboard,
            r#"
            INSERT INTO monitoring_dashboards (id, name, description, is_active, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6)
            RETURNING *
            "#,
            Uuid::new_v4(),
            data.name,
            data.description,
            true,
            Utc::now(),
            Utc::now()
        )
        .fetch_one(self.pool)
        .await?;

        Ok(monitoring_dashboard)
    }

    pub async fn get_by_id(&self, id: Uuid) -> Result<Option<MonitoringDashboard>> {
        let monitoring_dashboard = sqlx::query_as!(
            MonitoringDashboard,
            "SELECT * FROM monitoring_dashboards WHERE id = $1",
            id
        )
        .fetch_optional(self.pool)
        .await?;

        Ok(monitoring_dashboard)
    }

    pub async fn get_all(&self, limit: i64, offset: i64) -> Result<Vec<MonitoringDashboard>> {
        let monitoring_dashboards = sqlx::query_as!(
            MonitoringDashboard,
            r#"
            SELECT * FROM monitoring_dashboards
            WHERE is_active = true
            ORDER BY created_at DESC
            LIMIT $1 OFFSET $2
            "#,
            limit,
            offset
        )
        .fetch_all(self.pool)
        .await?;

        Ok(monitoring_dashboards)
    }

    pub async fn update(&self, id: Uuid, data: UpdateMonitoringDashboard) -> Result<Option<MonitoringDashboard>> {
        let monitoring_dashboard = sqlx::query_as!(
            MonitoringDashboard,
            r#"
            UPDATE monitoring_dashboards
            SET name = COALESCE($2, name),
                description = COALESCE($3, description),
                is_active = COALESCE($4, is_active),
                updated_at = $5
            WHERE id = $1
            RETURNING *
            "#,
            id,
            data.name,
            data.description,
            data.is_active,
            Utc::now()
        )
        .fetch_optional(self.pool)
        .await?;

        Ok(monitoring_dashboard)
    }

    pub async fn delete(&self, id: Uuid) -> Result<bool> {
        let result = sqlx::query!(
            "DELETE FROM monitoring_dashboards WHERE id = $1",
            id
        )
        .execute(self.pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }
}
