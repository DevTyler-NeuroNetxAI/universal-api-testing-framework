use anyhow::Result;
use sqlx::PgPool;
use uuid::Uuid;
use chrono::Utc;
use crate::models::error_handling::{ErrorHandling, CreateErrorHandling, UpdateErrorHandling};

pub struct ErrorHandlingService<'a> {
    pool: &'a PgPool,
}

impl<'a> ErrorHandlingService<'a> {
    pub fn new(pool: &'a PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, data: CreateErrorHandling) -> Result<ErrorHandling> {
        let error_handling = sqlx::query_as!(
            ErrorHandling,
            r#"
            INSERT INTO error_handlings (id, name, description, is_active, created_at, updated_at)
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

        Ok(error_handling)
    }

    pub async fn get_by_id(&self, id: Uuid) -> Result<Option<ErrorHandling>> {
        let error_handling = sqlx::query_as!(
            ErrorHandling,
            "SELECT * FROM error_handlings WHERE id = $1",
            id
        )
        .fetch_optional(self.pool)
        .await?;

        Ok(error_handling)
    }

    pub async fn get_all(&self, limit: i64, offset: i64) -> Result<Vec<ErrorHandling>> {
        let error_handlings = sqlx::query_as!(
            ErrorHandling,
            r#"
            SELECT * FROM error_handlings
            WHERE is_active = true
            ORDER BY created_at DESC
            LIMIT $1 OFFSET $2
            "#,
            limit,
            offset
        )
        .fetch_all(self.pool)
        .await?;

        Ok(error_handlings)
    }

    pub async fn update(&self, id: Uuid, data: UpdateErrorHandling) -> Result<Option<ErrorHandling>> {
        let error_handling = sqlx::query_as!(
            ErrorHandling,
            r#"
            UPDATE error_handlings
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

        Ok(error_handling)
    }

    pub async fn delete(&self, id: Uuid) -> Result<bool> {
        let result = sqlx::query!(
            "DELETE FROM error_handlings WHERE id = $1",
            id
        )
        .execute(self.pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }
}
