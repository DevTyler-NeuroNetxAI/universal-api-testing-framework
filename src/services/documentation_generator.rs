use anyhow::Result;
use sqlx::PgPool;
use uuid::Uuid;
use chrono::Utc;
use crate::models::documentation_generator::{DocumentationGenerator, CreateDocumentationGenerator, UpdateDocumentationGenerator};

pub struct DocumentationGeneratorService<'a> {
    pool: &'a PgPool,
}

impl<'a> DocumentationGeneratorService<'a> {
    pub fn new(pool: &'a PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, data: CreateDocumentationGenerator) -> Result<DocumentationGenerator> {
        let documentation_generator = sqlx::query_as!(
            DocumentationGenerator,
            r#"
            INSERT INTO documentation_generators (id, name, description, is_active, created_at, updated_at)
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

        Ok(documentation_generator)
    }

    pub async fn get_by_id(&self, id: Uuid) -> Result<Option<DocumentationGenerator>> {
        let documentation_generator = sqlx::query_as!(
            DocumentationGenerator,
            "SELECT * FROM documentation_generators WHERE id = $1",
            id
        )
        .fetch_optional(self.pool)
        .await?;

        Ok(documentation_generator)
    }

    pub async fn get_all(&self, limit: i64, offset: i64) -> Result<Vec<DocumentationGenerator>> {
        let documentation_generators = sqlx::query_as!(
            DocumentationGenerator,
            r#"
            SELECT * FROM documentation_generators
            WHERE is_active = true
            ORDER BY created_at DESC
            LIMIT $1 OFFSET $2
            "#,
            limit,
            offset
        )
        .fetch_all(self.pool)
        .await?;

        Ok(documentation_generators)
    }

    pub async fn update(&self, id: Uuid, data: UpdateDocumentationGenerator) -> Result<Option<DocumentationGenerator>> {
        let documentation_generator = sqlx::query_as!(
            DocumentationGenerator,
            r#"
            UPDATE documentation_generators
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

        Ok(documentation_generator)
    }

    pub async fn delete(&self, id: Uuid) -> Result<bool> {
        let result = sqlx::query!(
            "DELETE FROM documentation_generators WHERE id = $1",
            id
        )
        .execute(self.pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }
}
