use std::process::Command;
use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use serde::Deserialize;

//Build yt-dlp command lines
//Execute yt-dlp
//Return structured data

/// One video / episode entry returned by yt-dlp
#[derive(Debug, Deserialize)]
pub struct YtDlpEntry {
    pub id: String,
    pub title: Option<String>,
    pub upload_date: Option<String>, // YYYYMMDD
    pub timestamp: Option<i64>,      // unix seconds
    pub webpage_url: Option<String>,
}

/// Verify yt-dlp is installed and callable
pub fn check() -> Result<()> {
    let output = Command::new("yt-dlp")
        .arg("--version")
        .output()
        .context("Failed to execute yt-dlp (is it installed and on PATH?)")?;

    if !output.status.success() {
        anyhow::bail!("yt-dlp exited with non-zero status");
    }

    Ok(())
}

/// List entries from a URL without downloading
pub fn list_entries(url: &str) -> Result<Vec<YtDlpEntry>> {
    let output = Command::new("yt-dlp")
        .args([
            "--dump-json",
            "--skip-download",
            //"--no-warnings",
            url,
        ])
        .output()
        .context("Failed to execute yt-dlp")?;

    if !output.status.success() {
        anyhow::bail!("yt-dlp failed while listing entries");
    }

    let stdout = String::from_utf8(output.stdout)
        .context("yt-dlp output was not valid UTF-8")?;

    let mut entries = Vec::new();

    for line in stdout.lines() {
        let entry: YtDlpEntry = serde_json::from_str(line)
            .context("Failed to parse yt-dlp JSON output")?;
        entries.push(entry);
    }

    Ok(entries)
}

/// Convert yt-dlp date fields to a DateTime<Utc>
pub fn entry_timestamp(entry: &YtDlpEntry) -> Option<DateTime<Utc>> {
    if let Some(ts) = entry.timestamp {
        return DateTime::<Utc>::from_timestamp(ts, 0);
    }

    if let Some(ref date) = entry.upload_date
        && date.len() == 8{
            let formatted = format!(
                "{}-{}-{}T00:00:00Z",
                &date[0..4],
                &date[4..6],
                &date[6..8],
            );
            return formatted.parse().ok();
    }

    None
}