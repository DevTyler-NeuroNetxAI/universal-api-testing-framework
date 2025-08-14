use anyhow::Result;
use sqlx::PgPool;
use uuid::Uuid;
use chrono::Utc;
use crate::models::api_documentation::{ApiDocumentation, CreateApiDocumentation, UpdateApiDocumentation};

pub struct ApiDocumentationService<'a> {
    pool: &'a PgPool,
}

impl<'a> ApiDocumentationService<'a> {
    pub fn new(pool: &'a PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, data: CreateApiDocumentation) -> Result<ApiDocumentation> {
        let api_documentation = sqlx::query_as!(
            ApiDocumentation,
            r#"
            INSERT INTO api_documentations (id, name, description, is_active, created_at, updated_at)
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

        Ok(api_documentation)
    }

    pub async fn get_by_id(&self, id: Uuid) -> Result<Option<ApiDocumentation>> {
        let api_documentation = sqlx::query_as!(
            ApiDocumentation,
            "SELECT * FROM api_documentations WHERE id = $1",
            id
        )
        .fetch_optional(self.pool)
        .await?;

        Ok(api_documentation)
    }

    pub async fn get_all(&self, limit: i64, offset: i64) -> Result<Vec<ApiDocumentation>> {
        let api_documentations = sqlx::query_as!(
            ApiDocumentation,
            r#"
            SELECT * FROM api_documentations
            WHERE is_active = true
            ORDER BY created_at DESC
            LIMIT $1 OFFSET $2
            "#,
            limit,
            offset
        )
        .fetch_all(self.pool)
        .await?;

        Ok(api_documentations)
    }

    pub async fn update(&self, id: Uuid, data: UpdateApiDocumentation) -> Result<Option<ApiDocumentation>> {
        let api_documentation = sqlx::query_as!(
            ApiDocumentation,
            r#"
            UPDATE api_documentations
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

        Ok(api_documentation)
    }

    pub async fn delete(&self, id: Uuid) -> Result<bool> {
        let result = sqlx::query!(
            "DELETE FROM api_documentations WHERE id = $1",
            id
        )
        .execute(self.pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }
}
