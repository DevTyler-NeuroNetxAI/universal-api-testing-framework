use anyhow::Result;
use sqlx::PgPool;
use uuid::Uuid;
use chrono::Utc;
use crate::models::data_validation::{DataValidation, CreateDataValidation, UpdateDataValidation};

pub struct DataValidationService<'a> {
    pool: &'a PgPool,
}

impl<'a> DataValidationService<'a> {
    pub fn new(pool: &'a PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, data: CreateDataValidation) -> Result<DataValidation> {
        let data_validation = sqlx::query_as!(
            DataValidation,
            r#"
            INSERT INTO data_validations (id, name, description, is_active, created_at, updated_at)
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

        Ok(data_validation)
    }

    pub async fn get_by_id(&self, id: Uuid) -> Result<Option<DataValidation>> {
        let data_validation = sqlx::query_as!(
            DataValidation,
            "SELECT * FROM data_validations WHERE id = $1",
            id
        )
        .fetch_optional(self.pool)
        .await?;

        Ok(data_validation)
    }

    pub async fn get_all(&self, limit: i64, offset: i64) -> Result<Vec<DataValidation>> {
        let data_validations = sqlx::query_as!(
            DataValidation,
            r#"
            SELECT * FROM data_validations
            WHERE is_active = true
            ORDER BY created_at DESC
            LIMIT $1 OFFSET $2
            "#,
            limit,
            offset
        )
        .fetch_all(self.pool)
        .await?;

        Ok(data_validations)
    }

    pub async fn update(&self, id: Uuid, data: UpdateDataValidation) -> Result<Option<DataValidation>> {
        let data_validation = sqlx::query_as!(
            DataValidation,
            r#"
            UPDATE data_validations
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

        Ok(data_validation)
    }

    pub async fn delete(&self, id: Uuid) -> Result<bool> {
        let result = sqlx::query!(
            "DELETE FROM data_validations WHERE id = $1",
            id
        )
        .execute(self.pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }
}
