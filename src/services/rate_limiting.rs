use anyhow::Result;
use sqlx::PgPool;
use uuid::Uuid;
use chrono::Utc;
use crate::models::rate_limiting::{RateLimiting, CreateRateLimiting, UpdateRateLimiting};

pub struct RateLimitingService<'a> {
    pool: &'a PgPool,
}

impl<'a> RateLimitingService<'a> {
    pub fn new(pool: &'a PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, data: CreateRateLimiting) -> Result<RateLimiting> {
        let rate_limiting = sqlx::query_as!(
            RateLimiting,
            r#"
            INSERT INTO rate_limitings (id, name, description, is_active, created_at, updated_at)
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

        Ok(rate_limiting)
    }

    pub async fn get_by_id(&self, id: Uuid) -> Result<Option<RateLimiting>> {
        let rate_limiting = sqlx::query_as!(
            RateLimiting,
            "SELECT * FROM rate_limitings WHERE id = $1",
            id
        )
        .fetch_optional(self.pool)
        .await?;

        Ok(rate_limiting)
    }

    pub async fn get_all(&self, limit: i64, offset: i64) -> Result<Vec<RateLimiting>> {
        let rate_limitings = sqlx::query_as!(
            RateLimiting,
            r#"
            SELECT * FROM rate_limitings
            WHERE is_active = true
            ORDER BY created_at DESC
            LIMIT $1 OFFSET $2
            "#,
            limit,
            offset
        )
        .fetch_all(self.pool)
        .await?;

        Ok(rate_limitings)
    }

    pub async fn update(&self, id: Uuid, data: UpdateRateLimiting) -> Result<Option<RateLimiting>> {
        let rate_limiting = sqlx::query_as!(
            RateLimiting,
            r#"
            UPDATE rate_limitings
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

        Ok(rate_limiting)
    }

    pub async fn delete(&self, id: Uuid) -> Result<bool> {
        let result = sqlx::query!(
            "DELETE FROM rate_limitings WHERE id = $1",
            id
        )
        .execute(self.pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }
}
