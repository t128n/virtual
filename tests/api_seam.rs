#![forbid(unsafe_code)]

use axum::body::Body;
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;
use virtual_core::{api, store::SurfaceStore};

async fn body_json(resp: axum::response::Response) -> Value {
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap()
}

#[tokio::test]
async fn put_list_get_and_delete_surface_round_trips() {
    let store = SurfaceStore::new();
    let app = api::router(store, None);

    let payload = json!({
        "kind": "notch",
        "title": "Standup in 5m",
        "badge": "5m"
    });

    let put_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri("/v1/surfaces/meeting")
                .header("content-type", "application/json")
                .body(Body::from(payload.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(put_resp.status(), StatusCode::OK);
    let created = body_json(put_resp).await;
    assert_eq!(created["id"], "meeting");
    assert_eq!(created["revision"], 1);
    assert_eq!(created["spec"]["kind"], "notch");
    assert_eq!(created["spec"]["title"], "Standup in 5m");

    let list_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/v1/surfaces")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(list_resp.status(), StatusCode::OK);
    let listed = body_json(list_resp).await;
    assert_eq!(listed.as_array().unwrap().len(), 1);

    let del_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri("/v1/surfaces/meeting")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(del_resp.status(), StatusCode::NO_CONTENT);

    let get_missing = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/v1/surfaces/meeting")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(get_missing.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn patch_updates_visibility_and_bumps_revision() {
    let store = SurfaceStore::new();
    let app = api::router(store, None);

    let payload = json!({
        "kind": "progress-bar",
        "value": 0.4,
        "edge": "top"
    });
    app.clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri("/v1/surfaces/deploy")
                .header("content-type", "application/json")
                .body(Body::from(payload.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();

    let patch_resp = app
        .oneshot(
            Request::builder()
                .method("PATCH")
                .uri("/v1/surfaces/deploy")
                .header("content-type", "application/json")
                .body(Body::from(json!({ "visible": false }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(patch_resp.status(), StatusCode::OK);
    let patched = body_json(patch_resp).await;
    assert_eq!(patched["revision"], 2);
    assert_eq!(patched["spec"]["visible"], false);
    assert_eq!(patched["spec"]["kind"], "progress-bar");
}

#[tokio::test]
async fn ttl_surface_expires_and_emits_dismissed_event() {
    let store = SurfaceStore::new();
    let mut rx = store.subscribe();
    let app = api::router(store.clone(), None);

    let payload = json!({
        "kind": "flyout-menu",
        "ttl_ms": 25,
        "items": [
            { "type": "item", "id": "open", "label": "Open" }
        ]
    });
    app.clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri("/v1/surfaces/menu")
                .header("content-type", "application/json")
                .body(Body::from(payload.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();

    tokio::time::sleep(std::time::Duration::from_millis(45)).await;
    let list_resp = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/v1/surfaces")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let listed = body_json(list_resp).await;
    assert_eq!(listed.as_array().unwrap().len(), 0);

    let ev1 = rx.recv().await.unwrap();
    let ev2 = rx.recv().await.unwrap();
    assert_eq!(
        ev2,
        virtual_core::model::VirtualEvent::SurfaceDismissed {
            id: "menu".to_string(),
            reason: "ttl".to_string(),
        }
    );
    let _ = ev1;
}

#[tokio::test]
async fn bearer_token_protects_endpoints_when_configured() {
    let store = SurfaceStore::new();
    let app = api::router(store, Some("secret-123".to_string()));

    let unauth = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/v1/surfaces")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(unauth.status(), StatusCode::UNAUTHORIZED);

    let authed = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/v1/surfaces")
                .header("authorization", "Bearer secret-123")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(authed.status(), StatusCode::OK);
}

