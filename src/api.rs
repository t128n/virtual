#![forbid(unsafe_code)]

use std::convert::Infallible;

use axum::{
    Json, Router,
    extract::{Path, Request, State},
    http::{StatusCode, header},
    middleware::{self, Next},
    response::{
        IntoResponse, Response,
        sse::{Event, KeepAlive, Sse},
    },
    routing::{get, put},
};
use serde_json::json;
use tokio_stream::{StreamExt, wrappers::BroadcastStream};

use crate::model::{SurfacePatch, SurfaceSpec};
use crate::store::SurfaceStore;

#[derive(Clone)]
struct ApiState {
    store: SurfaceStore,
    token: Option<String>,
}

pub fn router(store: SurfaceStore, token: Option<String>) -> Router {
    let state = ApiState { store, token };
    Router::new()
        .route("/v1/health", get(health))
        .route("/v1/surfaces", get(list_surfaces))
        .route(
            "/v1/surfaces/{id}",
            put(upsert_surface)
                .patch(patch_surface)
                .get(get_surface)
                .delete(delete_surface),
        )
        .route("/v1/events", get(events_sse))
        .layer(middleware::from_fn_with_state(state.clone(), auth_layer))
        .with_state(state)
}

async fn auth_layer(
    State(state): State<ApiState>,
    req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let Some(expected) = &state.token else {
        return Ok(next.run(req).await);
    };
    let authorized = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .is_some_and(|tok| tok == expected);
    if authorized {
        Ok(next.run(req).await)
    } else {
        Err(StatusCode::UNAUTHORIZED)
    }
}

async fn health() -> impl IntoResponse {
    Json(json!({ "ok": true }))
}

async fn list_surfaces(State(state): State<ApiState>) -> impl IntoResponse {
    Json(state.store.list())
}

async fn upsert_surface(
    State(state): State<ApiState>,
    Path(id): Path<String>,
    Json(spec): Json<SurfaceSpec>,
) -> impl IntoResponse {
    Json(state.store.upsert(id, spec))
}

async fn patch_surface(
    State(state): State<ApiState>,
    Path(id): Path<String>,
    Json(patch): Json<SurfacePatch>,
) -> Result<impl IntoResponse, StatusCode> {
    state
        .store
        .patch(&id, patch)
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

async fn get_surface(
    State(state): State<ApiState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, StatusCode> {
    state
        .store
        .get(&id)
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

async fn delete_surface(
    State(state): State<ApiState>,
    Path(id): Path<String>,
) -> StatusCode {
    if state.store.remove(&id) {
        StatusCode::NO_CONTENT
    } else {
        StatusCode::NOT_FOUND
    }
}

async fn events_sse(
    State(state): State<ApiState>,
) -> Sse<impl tokio_stream::Stream<Item = Result<Event, Infallible>>> {
    let rx = state.store.subscribe();
    let stream = BroadcastStream::new(rx).filter_map(|msg| match msg {
        Ok(ev) => serde_json::to_string(&ev)
            .ok()
            .map(|data| Ok(Event::default().data(data))),
        Err(_) => None,
    });
    Sse::new(stream).keep_alive(KeepAlive::default())
}
