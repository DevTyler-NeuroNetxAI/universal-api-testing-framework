use anyhow::Result;
use sqlx::PgPool;
use uuid::Uuid;
use chrono::Utc;
use crate::models::user_authentication::{UserAuthentication, CreateUserAuthentication, UpdateUserAuthentication};

pub struct UserAuthenticationService<'a> {
    pool: &'a PgPool,
}

impl<'a> UserAuthenticationService<'a> {
    pub fn new(pool: &'a PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, data: CreateUserAuthentication) -> Result<UserAuthentication> {
        let user_authentication = sqlx::query_as!(
            UserAuthentication,
            r#"
            INSERT INTO user_authentications (id, name, description, is_active, created_at, updated_at)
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

        Ok(user_authentication)
    }

    pub async fn get_by_id(&self, id: Uuid) -> Result<Option<UserAuthentication>> {
        let user_authentication = sqlx::query_as!(
            UserAuthentication,
            "SELECT * FROM user_authentications WHERE id = $1",
            id
        )
        .fetch_optional(self.pool)
        .await?;

        Ok(user_authentication)
    }

    pub async fn get_all(&self, limit: i64, offset: i64) -> Result<Vec<UserAuthentication>> {
        let user_authentications = sqlx::query_as!(
            UserAuthentication,
            r#"
            SELECT * FROM user_authentications
            WHERE is_active = true
            ORDER BY created_at DESC
            LIMIT $1 OFFSET $2
            "#,
            limit,
            offset
        )
        .fetch_all(self.pool)
        .await?;

        Ok(user_authentications)
    }

    pub async fn update(&self, id: Uuid, data: UpdateUserAuthentication) -> Result<Option<UserAuthentication>> {
        let user_authentication = sqlx::query_as!(
            UserAuthentication,
            r#"
            UPDATE user_authentications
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

        Ok(user_authentication)
    }

    pub async fn delete(&self, id: Uuid) -> Result<bool> {
        let result = sqlx::query!(
            "DELETE FROM user_authentications WHERE id = $1",
            id
        )
        .execute(self.pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }
}
