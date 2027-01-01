use std::str::FromStr;

use axum::{
    extract::Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use sea_orm::*;
use sea_orm::{
    ActiveModelTrait, DatabaseConnection, EntityTrait,
    sqlx::{Connection, PgConnection, postgres::PgConnectOptions},
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio::time::{sleep, timeout};
use utoipa::{IntoParams, ToSchema};

use crate::{
    ErrResponse,
    utils::{CONNECTION_TIMEOUT, RECONNECTION_BACKOFF},
};

/// Maps a database error to an HTTP response: unique violation -> empty 409, anything else -> 500.
fn db_err_response(err: DbErr) -> Response {
    if matches!(err.sql_err(), Some(SqlErr::UniqueConstraintViolation(_))) {
        return StatusCode::CONFLICT.into_response();
    }
    log::error!("Database error: {}", err);
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(json!(ErrResponse::new(err.to_string()))),
    )
        .into_response()
}

#[derive(Deserialize, Debug, Clone, Copy, Default, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum PageSize {
    #[default]
    #[serde(rename = "20")]
    Twenty = 20,

    #[serde(rename = "25")]
    Fourty = 25,
    #[serde(rename = "50")]
    Fifty = 50,
    #[serde(rename = "100")]
    Hundred = 100,
}

#[derive(Serialize, ToSchema)]
pub struct PageMetadata {
    #[schema(example = 6)]
    pub current_page: u64,

    #[schema(example = 40)]
    pub page_size: u64,

    #[schema(example = 8)]
    pub total_pages: u64,

    #[schema(example = 320)]
    pub total_items: u64,
}

impl PageSize {
    pub fn as_u64(&self) -> u64 {
        *self as u64
    }
}

#[derive(Deserialize, Debug, IntoParams, ToSchema)]
#[into_params(parameter_in = Query)]
pub struct PaginationQuery {
    #[schema(minimum = 1, example = 3)]
    pub page: Option<u64>,
    pub page_size: Option<PageSize>,
}

#[derive(Serialize, ToSchema)]
pub struct PaginatedResponse<T> {
    pub metadata: PageMetadata,
    pub items: Vec<T>,
}

/// Returns the `host:port/database` part of a connection string, so credentials never reach the logs.
fn redact_db_url(db_url: &str) -> &str {
    let target = db_url.rsplit_once('@').map_or(db_url, |(_, target)| target);
    target.split_once('?').map_or(target, |(target, _)| target)
}

/// Parses the connection string. Panics if it is invalid, because retrying cannot fix the configuration.
///
/// The messages never include the URL or the parser's error, since both can expose the password.
fn parse_db_url(db_url: &str) -> PgConnectOptions {
    assert!(
        db_url.starts_with("postgres://") || db_url.starts_with("postgresql://"),
        "DATABASE_URL must start with postgres:// or postgresql://"
    );
    PgConnectOptions::from_str(db_url)
        .unwrap_or_else(|_| panic!("DATABASE_URL is not a valid Postgres URL"))
}

/// Runs one connection attempt: a single connection first, then the pool.
///
/// The pool retries a refused connection internally, with exponential backoff, and hides the error.
/// A single connection fails immediately with the real error, so only our own retry policy applies.
async fn try_connect_db(
    db_url: &str,
    opts: &PgConnectOptions,
) -> Result<DatabaseConnection, DbErr> {
    let probe = async { PgConnection::connect_with(opts).await?.close().await };
    probe
        .await
        .map_err(|err| DbErr::Conn(RuntimeErr::SqlxError(err.into())))?;
    Database::connect(db_url).await
}

/// Connects to Postgres, retrying forever until the database accepts the connection.
///
/// Panics if `db_url` is not a valid Postgres URL.
pub async fn connect_db(db_url: &str) -> DatabaseConnection {
    let opts = parse_db_url(db_url);
    let target = redact_db_url(db_url);
    log::info!("Trying to connect to Postgres: {}", target);

    loop {
        let reason = match timeout(CONNECTION_TIMEOUT, try_connect_db(db_url, &opts)).await {
            Ok(Ok(db)) => {
                log::info!("Successfully connected to Postgres: {}", target);
                return db;
            }
            Ok(Err(err)) => err.to_string(),
            Err(_) => format!(
                "no connection within {} seconds",
                CONNECTION_TIMEOUT.as_secs()
            ),
        };

        log::warn!(
            "Failed to connect to Postgres: {}; due to {}. Retrying in {} seconds",
            target,
            reason,
            RECONNECTION_BACKOFF.as_secs()
        );
        sleep(RECONNECTION_BACKOFF).await;
    }
}

pub async fn get_paginated_models<E>(
    params: &PaginationQuery,
    db_conn: &DatabaseConnection,
    order_by_asc: E::Column,
) -> Result<PaginatedResponse<E::Model>, (StatusCode, Json<serde_json::Value>)>
where
    E: EntityTrait,
    E::Model: Sync,
{
    let current_page = params.page.unwrap_or(1) as u64;
    if current_page == 0 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({"err": "page index cannot be 0"})),
        ));
    }

    let page_size = params.page_size.unwrap_or(PageSize::Twenty).as_u64();

    let total_items: u64 = E::find().count(db_conn).await.map_err(|err| {
        log::error!("Database error counting: {}", err);
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"err": err.to_string()})),
        )
    })?;

    let total_pages = (total_items as f64 / page_size as f64).ceil() as u64;
    let offset = (current_page - 1) * page_size;

    let items = E::find()
        .order_by_asc(order_by_asc)
        .offset(offset)
        .limit(page_size)
        .all(db_conn)
        .await
        .map_err(|err| {
            log::error!("Error fetching items: {}", err);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"err": err.to_string()})),
            )
        })?;

    Ok(PaginatedResponse {
        metadata: PageMetadata {
            current_page,
            page_size,
            total_pages,
            total_items,
        },
        items: items,
    })
}

pub async fn get_page_entries<E, DTO>(
    params: PaginationQuery,
    db_conn: &DatabaseConnection,
    order_by_asc: E::Column,
) -> (StatusCode, Json<serde_json::Value>)
where
    E: EntityTrait,
    E::Model: Sync,
    DTO: Serialize + From<E::Model>,
{
    let current_page = params.page.unwrap_or(1) as u64;
    if current_page == 0 {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"err": "page index cannot be 0"})),
        );
    }

    let page_size = params.page_size.unwrap_or(PageSize::Twenty).as_u64();

    let total_items = match E::find().count(db_conn).await {
        Ok(num) => num,
        Err(err) => {
            log::error!("Database error counting: {}", err);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"err": err.to_string()})),
            );
        }
    };

    let total_pages = (total_items as f64 / page_size as f64).ceil() as u64;
    let offset = (current_page - 1) * page_size;

    let result = E::find()
        .order_by_asc(order_by_asc)
        .offset(offset)
        .limit(page_size)
        .all(db_conn)
        .await;

    match result {
        Ok(items) => {
            let dto_items: Vec<DTO> = items.into_iter().map(DTO::from).collect();

            let response = PaginatedResponse {
                metadata: PageMetadata {
                    current_page,
                    page_size,
                    total_pages,
                    total_items,
                },
                items: dto_items,
            };

            (StatusCode::OK, Json(json!(response)))
        }
        Err(err) => {
            log::error!("Error fetching items: {}", err);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"err": err.to_string()})),
            )
        }
    }
}

pub async fn get_entry<E, DTO, ID>(
    id: ID,
    db_conn: &DatabaseConnection,
) -> (StatusCode, Json<serde_json::Value>)
where
    E: EntityTrait,
    DTO: serde::Serialize + From<E::Model>,
    ID: Into<<E::PrimaryKey as PrimaryKeyTrait>::ValueType>,
{
    let result = E::find_by_id(id).one(db_conn).await;

    match result {
        Ok(Some(model)) => {
            let dto = DTO::from(model);
            (StatusCode::OK, Json(json!(dto)))
        }
        Ok(None) => (StatusCode::NOT_FOUND, Json(json!(""))),
        Err(err) => {
            log::warn!("{}", err);
            let response = ErrResponse {
                err: err.to_string(),
            };
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!(response)))
        }
    }
}

pub async fn insert_entry<A, DTO>(db_conn: &DatabaseConnection, active_model: A) -> Response
where
    A: ActiveModelTrait + ActiveModelBehavior + Send,
    DTO: serde::Serialize + From<<A::Entity as EntityTrait>::Model>,
    <A::Entity as EntityTrait>::Model: IntoActiveModel<A> + Send + Sync,
{
    match active_model.insert(db_conn).await {
        Ok(res) => {
            let dto = DTO::from(res);
            (
                StatusCode::CREATED,
                Json(serde_json::to_value(dto).unwrap_or_default()),
            )
                .into_response()
        }
        Err(err) => db_err_response(err),
    }
}

pub async fn update_entry<E, A, DTO, ID, F>(
    id: ID,
    db_conn: &DatabaseConnection,
    apply_changes: F,
) -> Response
where
    E: EntityTrait,
    A: ActiveModelTrait<Entity = E> + ActiveModelBehavior + Send,
    E::Model: IntoActiveModel<A> + Send + Sync,
    DTO: serde::Serialize + From<E::Model>,
    ID: Into<<E::PrimaryKey as PrimaryKeyTrait>::ValueType>,
    F: FnOnce(E::Model) -> A,
{
    let model = match E::find_by_id(id).one(db_conn).await {
        Ok(Some(m)) => m,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!(ErrResponse::new("Not found"))),
            )
                .into_response();
        }
        Err(e) => return db_err_response(e),
    };

    let active_model = apply_changes(model);

    match active_model.update(db_conn).await {
        Ok(updated_model) => {
            let dto = DTO::from(updated_model);
            (
                StatusCode::OK,
                Json(serde_json::to_value(dto).unwrap_or_default()),
            )
                .into_response()
        }
        Err(e) => db_err_response(e),
    }
}

pub async fn delete_entry<E, ID>(
    id: ID,
    db_conn: &DatabaseConnection,
) -> (StatusCode, Json<serde_json::Value>)
where
    E: EntityTrait,
    E::Model: serde::Serialize,
    ID: Into<<E::PrimaryKey as PrimaryKeyTrait>::ValueType>,
{
    let result = E::delete_by_id(id.into()).exec(db_conn).await;

    match result {
        Ok(res) => {
            if res.rows_affected == 0 {
                return (
                    StatusCode::NOT_FOUND,
                    Json(json!({"msg": "Record not found"})),
                );
            }
            (StatusCode::OK, Json(json!({"msg": "deleted"})))
        }
        Err(err) => {
            log::warn!("Delete error: {}", err);

            let response = ErrResponse {
                err: err.to_string(),
            };
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!(response)))
        }
    }
}
