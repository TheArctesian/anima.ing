//! Read-only preflight for the local Hub supervisor (H128).
use super::history::{State, inspect, require};
use super::{Config, StartError};
use sqlx::{Connection, PgConnection};
use std::io::{self, Read};

fn bounded_file(path: &std::path::Path) -> Result<zeroize::Zeroizing<String>, StartError> {
    let hold = |_| StartError::HistoryHold;
    let meta = path.symlink_metadata().map_err(hold)?;
    require(meta.is_file() && meta.len() <= 4096)?;
    let mut text = zeroize::Zeroizing::new(String::new());
    std::fs::File::open(path)
        .map_err(hold)?
        .take(4097)
        .read_to_string(&mut text)
        .map_err(hold)?;
    require(text.len() <= 4096)?;
    Ok(text)
}

fn local_options(
    config: &Config,
    lines: &[&str],
) -> Result<sqlx::postgres::PgConnectOptions, StartError> {
    use zeroize::Zeroizing;
    let hold = |_| StartError::HistoryHold;
    let mut url = Zeroizing::new(String::new());
    io::stdin()
        .take(4097)
        .read_to_string(&mut url)
        .map_err(hold)?;
    require(
        !url.is_empty()
            && url.len() <= 4096
            && url.trim() == url.as_str()
            && url == bounded_file(&config.database_url_file)?,
    )?;
    let options = url.parse::<sqlx::postgres::PgConnectOptions>()?;
    #[cfg(unix)]
    require(
        options
            .get_socket()
            .is_some_and(|socket| socket == std::path::Path::new(lines[4])),
    )?;
    require(
        options.get_database() == Some("anima")
            && options.get_username() == "anima_owner"
            && options.get_port().to_string() == lines[3],
    )?;
    #[cfg(windows)]
    require(
        options.get_host() == "127.0.0.1"
            && options.get_socket().is_none()
            && matches!(
                options.get_ssl_mode(),
                sqlx::postgres::PgSslMode::VerifyFull
            ),
    )?;
    Ok(options)
}

// Only the desktop supervisor calls this read-only probe. Compare its checked
// address before connecting, then match the live postmaster to the local cluster.
pub(super) async fn check(config: &Config, cluster: &str) -> Result<(), StartError> {
    use std::{fs, path::Path};
    let path = Path::new(cluster);
    let pid = path.join("postmaster.pid");
    let hold = |_| StartError::HistoryHold;
    require(path.is_absolute() && !path.is_symlink() && !pid.is_symlink())?;
    let before = bounded_file(&pid)?;
    let lines: Vec<_> = before.lines().collect();
    require(
        lines.len() >= 8
            && lines[7].trim() == "ready"
            && fs::canonicalize(lines[1]).map_err(hold)? == path.canonicalize().map_err(hold)?,
    )?;
    let options = local_options(config, &lines)?;
    let mut db = PgConnection::connect_with(&options).await?;
    let mut tx = db.begin().await?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
        .execute(&mut *tx)
        .await?;
    require(
        sqlx::query_scalar(
            "SELECT current_database() = 'anima' AND current_user = 'anima_owner'
         AND floor(extract(epoch FROM pg_postmaster_start_time()))::bigint::text = $1
         AND current_setting('port') = $2",
        )
        .bind(lines[2])
        .bind(lines[3])
        .fetch_one(&mut *tx)
        .await?,
    )?;
    #[cfg(unix)]
    require(
        sqlx::query_scalar("SELECT inet_server_addr() IS NULL")
            .fetch_one(&mut *tx)
            .await?,
    )?;
    require(matches!(inspect(&mut tx).await?, State::Ready(_)))?;
    tx.commit().await?;
    require(before == bounded_file(&pid)?)?;
    println!("history-1134-ready");
    Ok(())
}
