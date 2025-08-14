use anyhow::Result;
use sqlx::PgPool;
use uuid::Uuid;
use chrono::Utc;
use crate::models::testing_framework::{TestingFramework, CreateTestingFramework, UpdateTestingFramework};

pub struct TestingFrameworkService<'a> {
    pool: &'a PgPool,
}

impl<'a> TestingFrameworkService<'a> {
    pub fn new(pool: &'a PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, data: CreateTestingFramework) -> Result<TestingFramework> {
        let testing_framework = sqlx::query_as!(
            TestingFramework,
            r#"
            INSERT INTO testing_frameworks (id, name, description, is_active, created_at, updated_at)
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

        Ok(testing_framework)
    }

    pub async fn get_by_id(&self, id: Uuid) -> Result<Option<TestingFramework>> {
        let testing_framework = sqlx::query_as!(
            TestingFramework,
            "SELECT * FROM testing_frameworks WHERE id = $1",
            id
        )
        .fetch_optional(self.pool)
        .await?;

        Ok(testing_framework)
    }

    pub async fn get_all(&self, limit: i64, offset: i64) -> Result<Vec<TestingFramework>> {
        let testing_frameworks = sqlx::query_as!(
            TestingFramework,
            r#"
            SELECT * FROM testing_frameworks
            WHERE is_active = true
            ORDER BY created_at DESC
            LIMIT $1 OFFSET $2
            "#,
            limit,
            offset
        )
        .fetch_all(self.pool)
        .await?;

        Ok(testing_frameworks)
    }

    pub async fn update(&self, id: Uuid, data: UpdateTestingFramework) -> Result<Option<TestingFramework>> {
        let testing_framework = sqlx::query_as!(
            TestingFramework,
            r#"
            UPDATE testing_frameworks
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

        Ok(testing_framework)
    }

    pub async fn delete(&self, id: Uuid) -> Result<bool> {
        let result = sqlx::query!(
            "DELETE FROM testing_frameworks WHERE id = $1",
            id
        )
        .execute(self.pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }
}
