use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use sqlx::PgPool;

use crate::{
    error::AppError,
    models::{CreatePost, Post, UpdatePost},
};

/// POST /posts
pub async fn create_post(
    State(pool): State<PgPool>,
    Json(input): Json<CreatePost>,
) -> Result<(StatusCode, Json<Post>), AppError> {
    let (title, content) = input.validate()?;

    let post = sqlx::query_as::<_, Post>(
        "INSERT INTO posts (title, content) VALUES ($1, $2) RETURNING *",
    )
    .bind(title)
    .bind(content)
    .fetch_one(&pool)
    .await?;

    Ok((StatusCode::CREATED, Json(post)))
}

/// GET /posts
pub async fn list_posts(State(pool): State<PgPool>) -> Result<Json<Vec<Post>>, AppError> {
    let posts = sqlx::query_as::<_, Post>("SELECT * FROM posts ORDER BY id DESC")
        .fetch_all(&pool)
        .await?;

    Ok(Json(posts))
}

/// GET /posts/{id}
pub async fn get_post(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<Json<Post>, AppError> {
    let post = sqlx::query_as::<_, Post>("SELECT * FROM posts WHERE id = $1")
        .bind(id)
        .fetch_optional(&pool)
        .await?
        .ok_or(AppError::NotFound)?;

    Ok(Json(post))
}

/// PUT /posts/{id}
pub async fn update_post(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    Json(input): Json<UpdatePost>,
) -> Result<Json<Post>, AppError> {
    let (title, content) = input.validate()?;

    let post = sqlx::query_as::<_, Post>(
        "UPDATE posts
         SET title      = COALESCE($1, title),
             content    = COALESCE($2, content),
             updated_at = NOW()
         WHERE id = $3
         RETURNING *",
    )
    .bind(title)
    .bind(content)
    .bind(id)
    .fetch_optional(&pool)
    .await?
    .ok_or(AppError::NotFound)?;

    Ok(Json(post))
}

/// DELETE /posts/{id}
pub async fn delete_post(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<StatusCode, AppError> {
    let result = sqlx::query("DELETE FROM posts WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }

    Ok(StatusCode::NO_CONTENT)
}
