use crate::storage::RatesCache;
use crate::win_platform::local_time_now;
use eframe::egui;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::mpsc::Sender;
use std::time::Duration;

const PRIMARY_URL: &str = "https://open.er-api.com/v6/latest/USD";
const FALLBACK_URL: &str =
    "https://cdn.jsdelivr.net/npm/@fawazahmed0/currency-api@latest/v1/currencies/usd.json";

#[derive(Debug)]
pub enum FetchOutcome {
    Success(RatesCache),
    Failed,
}

#[derive(Deserialize)]
struct PrimaryApiResponse {
    result: Option<String>,
    rates: HashMap<String, f64>,
}

#[derive(Deserialize)]
struct FallbackApiResponse {
    usd: HashMap<String, f64>,
}

/// Spawns a background thread to fetch live USD-based rates with dual-source fallback (5s timeout).
/// Notifies the UI immediately via `ctx.request_repaint()`.
pub fn spawn_fetch_rates(tx: Sender<FetchOutcome>, ctx: egui::Context) {
    std::thread::spawn(move || {
        let outcome = match fetch_with_fallback() {
            Some((rates, source)) => {
                let now = local_time_now();
                FetchOutcome::Success(RatesCache {
                    rates,
                    updated_date: now.date_key(),
                    updated_time: now.time_hhmm(),
                    updated_month_day_time: now.month_day_hhmm(),
                    source: source.to_owned(),
                })
            }
            None => FetchOutcome::Failed,
        };

        let _ = tx.send(outcome);
        ctx.request_repaint();
    });
}

fn fetch_with_fallback() -> Option<(HashMap<String, f64>, &'static str)> {
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(5))
        .user_agent("Huilvji/0.1")
        .build();

    if let Some(rates) = fetch_primary(&agent) {
        return Some((rates, "open.er-api"));
    }

    if let Some(rates) = fetch_fallback(&agent) {
        return Some((rates, "fawazahmed0"));
    }

    None
}

fn fetch_primary(agent: &ureq::Agent) -> Option<HashMap<String, f64>> {
    let resp = agent.get(PRIMARY_URL).call().ok()?;
    let parsed: PrimaryApiResponse = resp.into_json().ok()?;
    if parsed.result.as_deref() != Some("success") {
        return None;
    }
    normalize_rates(parsed.rates)
}

fn fetch_fallback(agent: &ureq::Agent) -> Option<HashMap<String, f64>> {
    let resp = agent.get(FALLBACK_URL).call().ok()?;
    let parsed: FallbackApiResponse = resp.into_json().ok()?;
    normalize_rates(parsed.usd)
}

fn normalize_rates(raw: HashMap<String, f64>) -> Option<HashMap<String, f64>> {
    let mut normalized = HashMap::with_capacity(raw.len());
    for (code, rate) in raw {
        if rate.is_finite() && rate > 0.0 {
            normalized.insert(code.to_ascii_uppercase(), rate);
        }
    }
    normalized.insert("USD".to_owned(), 1.0);
    if normalized.len() < 10 {
        return None;
    }
    Some(normalized)
}
