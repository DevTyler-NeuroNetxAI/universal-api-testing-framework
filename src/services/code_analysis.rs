use anyhow::Result;
use sqlx::PgPool;
use uuid::Uuid;
use chrono::Utc;
use crate::models::code_analysis::{CodeAnalysis, CreateCodeAnalysis, UpdateCodeAnalysis};

pub struct CodeAnalysisService<'a> {
    pool: &'a PgPool,
}

impl<'a> CodeAnalysisService<'a> {
    pub fn new(pool: &'a PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, data: CreateCodeAnalysis) -> Result<CodeAnalysis> {
        let code_analysis = sqlx::query_as!(
            CodeAnalysis,
            r#"
            INSERT INTO code_analysiss (id, name, description, is_active, created_at, updated_at)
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

        Ok(code_analysis)
    }

    pub async fn get_by_id(&self, id: Uuid) -> Result<Option<CodeAnalysis>> {
        let code_analysis = sqlx::query_as!(
            CodeAnalysis,
            "SELECT * FROM code_analysiss WHERE id = $1",
            id
        )
        .fetch_optional(self.pool)
        .await?;

        Ok(code_analysis)
    }

    pub async fn get_all(&self, limit: i64, offset: i64) -> Result<Vec<CodeAnalysis>> {
        let code_analysiss = sqlx::query_as!(
            CodeAnalysis,
            r#"
            SELECT * FROM code_analysiss
            WHERE is_active = true
            ORDER BY created_at DESC
            LIMIT $1 OFFSET $2
            "#,
            limit,
            offset
        )
        .fetch_all(self.pool)
        .await?;

        Ok(code_analysiss)
    }

    pub async fn update(&self, id: Uuid, data: UpdateCodeAnalysis) -> Result<Option<CodeAnalysis>> {
        let code_analysis = sqlx::query_as!(
            CodeAnalysis,
            r#"
            UPDATE code_analysiss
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

        Ok(code_analysis)
    }

    pub async fn delete(&self, id: Uuid) -> Result<bool> {
        let result = sqlx::query!(
            "DELETE FROM code_analysiss WHERE id = $1",
            id
        )
        .execute(self.pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }
}
