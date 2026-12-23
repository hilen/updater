use std::{env::args, error::Error};

use hilen_updater::{UpdateSource, check, install};

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn Error>> {
    let mut inputs = args().skip(1);
    let server = inputs.next().ok_or("missing test server")?;
    let key = inputs.next().ok_or("missing test public key")?;
    if !server.starts_with("http://127.0.0.1:") {
        return Err("expected a local test server".into());
    }
    let source = UpdateSource::new(
        format!("{server}/updater.json"),
        env!("CARGO_PKG_VERSION"),
        key,
    );
    let release = check(&source).await?.ok_or("expected an update")?;
    install(release).await?;
    Ok(())
}
