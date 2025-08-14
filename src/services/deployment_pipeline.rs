use anyhow::Result;
use sqlx::PgPool;
use uuid::Uuid;
use chrono::Utc;
use crate::models::deployment_pipeline::{DeploymentPipeline, CreateDeploymentPipeline, UpdateDeploymentPipeline};

pub struct DeploymentPipelineService<'a> {
    pool: &'a PgPool,
}

impl<'a> DeploymentPipelineService<'a> {
    pub fn new(pool: &'a PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, data: CreateDeploymentPipeline) -> Result<DeploymentPipeline> {
        let deployment_pipeline = sqlx::query_as!(
            DeploymentPipeline,
            r#"
            INSERT INTO deployment_pipelines (id, name, description, is_active, created_at, updated_at)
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

        Ok(deployment_pipeline)
    }

    pub async fn get_by_id(&self, id: Uuid) -> Result<Option<DeploymentPipeline>> {
        let deployment_pipeline = sqlx::query_as!(
            DeploymentPipeline,
            "SELECT * FROM deployment_pipelines WHERE id = $1",
            id
        )
        .fetch_optional(self.pool)
        .await?;

        Ok(deployment_pipeline)
    }

    pub async fn get_all(&self, limit: i64, offset: i64) -> Result<Vec<DeploymentPipeline>> {
        let deployment_pipelines = sqlx::query_as!(
            DeploymentPipeline,
            r#"
            SELECT * FROM deployment_pipelines
            WHERE is_active = true
            ORDER BY created_at DESC
            LIMIT $1 OFFSET $2
            "#,
            limit,
            offset
        )
        .fetch_all(self.pool)
        .await?;

        Ok(deployment_pipelines)
    }

    pub async fn update(&self, id: Uuid, data: UpdateDeploymentPipeline) -> Result<Option<DeploymentPipeline>> {
        let deployment_pipeline = sqlx::query_as!(
            DeploymentPipeline,
            r#"
            UPDATE deployment_pipelines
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

        Ok(deployment_pipeline)
    }

    pub async fn delete(&self, id: Uuid) -> Result<bool> {
        let result = sqlx::query!(
            "DELETE FROM deployment_pipelines WHERE id = $1",
            id
        )
        .execute(self.pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }
}
