use clap::{Parser, Subcommand};
use std::str::FromStr;

#[derive(Parser)]
#[command(name = "conduit-admin")]
struct Cli {
    #[command(subcommand)]
    cmd: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Manage connector peers
    Peer {
        #[arg(long)]
        connector_id: String,
        #[arg(long)]
        public_key: Option<String>,
        #[arg(long)]
        allowed_ips: Option<String>,
        #[arg(long)]
        endpoint: Option<String>,
        #[arg(long)]
        action: String, // add | list | remove
    },
    /// Manage updates
    Update {
        #[arg(long)]
        tenant_id: Option<String>,
        #[arg(long)]
        version: Option<String>,
        #[arg(long)]
        artifact_url: Option<String>,
        #[arg(long)]
        hmac: Option<String>,
        #[arg(long)]
        sig_url: Option<String>,
        #[arg(long)]
        action: String, // add | list | deactivate
    },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    let config = conduit_api_server::config::Config::from_env()?;
    let pool = conduit_api_server::db::init_db(&config.database_url).await?;

    match cli.cmd {
        Commands::Peer { connector_id, public_key, allowed_ips, endpoint, action } => {
            match action.as_str() {
                "add" => {
                    let conn = conduit_api_server::db::get_connector_by_connector_id(&pool, &connector_id).await?;
                    if let Some(c) = conn {
                        let id = c.id;
                        sqlx::query!("INSERT INTO connector_peers (connector_id, public_key, allowed_ips, endpoint) VALUES ($1, $2, $3, $4)", id, public_key.unwrap_or_default(), allowed_ips, endpoint)
                            .execute(&pool)
                            .await?;
                        println!("peer added");
                    } else {
                        println!("connector not found");
                    }
                }
                "list" => {
                    let peers = conduit_api_server::db::get_peers_for_connector(&pool, &connector_id).await?;
                    println!("{}", serde_json::to_string_pretty(&peers)?);
                }
                "remove" => {
                    if let Some(pubkey) = public_key {
                        sqlx::query!("DELETE FROM connector_peers WHERE public_key = $1", pubkey)
                            .execute(&pool)
                            .await?;
                        println!("peer removed");
                    } else {
                        println!("public_key required to remove");
                    }
                }
                _ => println!("unknown action"),
            }
        }
        Commands::Update { tenant_id, version, artifact_url, hmac, sig_url, action } => {
            match action.as_str() {
                "add" => {
                    let tenant = tenant_id.ok_or_else(|| anyhow::anyhow!("tenant_id required"))?;
                    let tid = uuid::Uuid::from_str(&tenant)?;
                    sqlx::query!("INSERT INTO updates (tenant_id, version, artifact_url, hmac, sig_url, is_active) VALUES ($1, $2, $3, $4, $5, true)", tid, version.unwrap_or_default(), artifact_url.unwrap_or_default(), hmac.unwrap_or_default(), sig_url)
                        .execute(&pool)
                        .await?;
                    println!("update added");
                }
                "list" => {
                    let rows = sqlx::query!("SELECT id, tenant_id, version, artifact_url, hmac, sig_url, is_active, created_at FROM updates ORDER BY created_at DESC")
                        .fetch_all(&pool)
                        .await?;
                    println!("{}", serde_json::to_string_pretty(&rows)?);
                }
                "deactivate" => {
                    if let Some(ver) = version {
                        sqlx::query!("UPDATE updates SET is_active = false WHERE version = $1", ver)
                            .execute(&pool)
                            .await?;
                        println!("update deactivated");
                    } else {
                        println!("version required to deactivate");
                    }
                }
                _ => println!("unknown action"),
            }
        }
    }

    Ok(())
}
