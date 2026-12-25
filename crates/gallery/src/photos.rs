//! Pictures from the web for the stories, kept on disk so that Chrome and GPUI show the same bytes.
//! `parity/chrome.mjs` reads and fills the same folder.

use anyhow::{Context as _, Result, ensure};
use gpui::http_client::{AsyncBody, HttpClient, Request, Response, Url, http::HeaderValue};
use std::{fs, path::Path, pin::Pin, process::Command};

pub struct Photos;

impl HttpClient for Photos {
    fn user_agent(&self) -> Option<&HeaderValue> {
        None
    }

    fn proxy(&self) -> Option<&Url> {
        None
    }

    fn send(
        &self,
        request: Request<AsyncBody>,
    ) -> Pin<Box<dyn Future<Output = Result<Response<AsyncBody>>> + Send>> {
        let url = request.uri().to_string();
        Box::pin(async move { Ok(Response::new(AsyncBody::from(load(&url)?))) })
    }
}

fn load(url: &str) -> Result<Vec<u8>> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../parity/photos");
    let file = folder.join(file_name(url));
    if !file.exists() {
        fs::create_dir_all(&folder)?;
        // Moved into place when complete, since several players may want it at once.
        let part = file.with_extension(format!("{}.part", std::process::id()));
        let status = Command::new("curl")
            .args([
                "-sfL",
                "--max-time",
                "30",
                "-H",
                "accept: image/jpeg,image/png,image/svg+xml",
                "-o",
            ])
            .arg(&part)
            .arg("--")
            .arg(url)
            .status()
            .context("running curl")?;
        ensure!(status.success(), "could not download {url}");
        fs::rename(&part, &file)?;
    }
    Ok(fs::read(&file)?)
}

/// The same rule as in `parity/chrome.mjs`.
fn file_name(url: &str) -> String {
    url.replace(|c: char| !c.is_ascii_alphanumeric(), "_")
}
