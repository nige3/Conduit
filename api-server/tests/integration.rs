use axum::body::Body;
use axum::http::Request;
use axum::Router;
use reqwest::Client;
use std::net::SocketAddr;
use tokio::task::JoinHandle;

use uuid::Uuid;
use crate::config::Config;

async fn spawn_app() -> (SocketAddr, JoinHandle<()>, sqlx::PgPool) {
    // Read DATABASE_URL from env
    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set for integration tests");
    let config = Config::from_env().expect("config");
    let pool = crate::db::init_db(&database_url).await.expect("init db");

    let app = crate::main_app(pool.clone(), config).await.expect("app");

    let addr = SocketAddr::from(([127,0,0,1], 0));
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    let local_addr = listener.local_addr().unwrap();

    let server = axum::Server::from_tcp(listener).unwrap().serve(app.into_make_service());
    let handle = tokio::spawn(async move {
        server.await.unwrap();
    });
    (local_addr, handle, pool)
}

#[tokio::test]
async fn test_peers_and_updates_endpoints() {
    // Requires a running Postgres and DATABASE_URL env var
    let (addr, _handle, pool) = spawn_app().await;
    let base = format!("http://{}", addr);

    // Insert tenant
    let tenant_id: Uuid = sqlx::query_scalar("INSERT INTO tenants (name, domain) VALUES ($1, $2) RETURNING id")
        .bind("test")
        .bind("local")
        .fetch_one(&pool)
        .await
        .unwrap();

    // Insert connector
    let connector_id_str = "test-connector-1";
    let connector_uuid: Uuid = sqlx::query_scalar("INSERT INTO connectors (tenant_id, name, connector_id, network_name) VALUES ($1, $2, $3, $4) RETURNING id")
        .bind(tenant_id)
        .bind("c1")
        .bind(connector_id_str)
        .bind("net1")
        .fetch_one(&pool)
        .await
        .unwrap();

    let client = Client::new();

    // Call peers endpoint before adding via admin API
    let peers_url = format!("{}/api/v1/connectors/{}/peers", base, connector_id_str);
    let resp = client.get(&peers_url).send().await.unwrap();
    assert!(resp.status().is_success());
    let peers: Vec<serde_json::Value> = resp.json().await.unwrap();
    assert!(peers.is_empty());

    // Use admin API to add a peer
    let admin_peer_url = format!("{}/api/v1/admin/peers", base);
    let add_resp = client.post(&admin_peer_url)
        .json(&serde_json::json!({
            "connector_id": connector_id_str,
            "public_key": "pubkey1",
            "allowed_ips": "10.0.0.2/32",
            "endpoint": "1.2.3.4:51820"
        }))
        .send()
        .await
        .unwrap();
    assert!(add_resp.status().is_success());

    let resp = client.get(&peers_url).send().await.unwrap();
    let peers: Vec<serde_json::Value> = resp.json().await.unwrap();
    assert_eq!(peers.len(), 1);

    // Delete the peer via admin API
    let delete_resp = client.delete(&admin_peer_url)
        .json(&serde_json::json!({ "public_key": "pubkey1" }))
        .send()
        .await
        .unwrap();
    assert!(delete_resp.status().is_success());

    let resp = client.get(&peers_url).send().await.unwrap();
    let peers: Vec<serde_json::Value> = resp.json().await.unwrap();
    assert!(peers.is_empty());

    // Insert update via admin API
    let admin_updates_url = format!("{}/api/v1/admin/updates", base);
    let add_update_resp = client.post(&admin_updates_url)
        .json(&serde_json::json!({
            "tenant_id": tenant_id,
            "version": "v1",
            "artifact_url": "https://example.com/artifact.bin",
            "hmac": "",
            "sig_url": null
        }))
        .send()
        .await
        .unwrap();
    assert!(add_update_resp.status().is_success());

    let list_resp = client.get(&admin_updates_url).send().await.unwrap();
    assert!(list_resp.status().is_success());
    let updates: Vec<serde_json::Value> = list_resp.json().await.unwrap();
    assert!(updates.iter().any(|u| u.get("version").and_then(|v| v.as_str()) == Some("v1")));

    let deactivate_resp = client.post(format!("{}/api/v1/admin/updates/deactivate", base))
        .json(&serde_json::json!({ "version": "v1" }))
        .send()
        .await
        .unwrap();
    assert!(deactivate_resp.status().is_success());

    let list_resp = client.get(&admin_updates_url).send().await.unwrap();
    let updates: Vec<serde_json::Value> = list_resp.json().await.unwrap();
    assert!(updates.iter().any(|u| u.get("version").and_then(|v| v.as_str()) == Some("v1")));
}
