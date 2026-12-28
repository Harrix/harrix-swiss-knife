//! Download missing FX rates from Yahoo Finance (currency → USD).

use std::collections::{HashMap, HashSet};
use std::time::Duration;

use anyhow::{Context, Result};
use serde_json::Value;

use super::db::FinanceDb;

/// True when a non-USD currency has no rate for yesterday.
pub fn rates_need_update(db: &FinanceDb) -> Result<bool> {
    let day = yesterday();
    for currency in db.currencies()? {
        if currency.code == "USD" {
            continue;
        }
        let have = db.rate_dates(currency.id)?;
        if !have.iter().any(|date| date == &day) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Fill missing rates from the first transaction through yesterday.
pub fn update_missing_rates(db: &FinanceDb) -> Result<String> {
    db.clean_invalid_rates()?;
    let start = db
        .earliest_transaction_date()?
        .unwrap_or_else(|| "2020-01-01".into());
    let end = yesterday();
    if start > end {
        return Ok("No closed FX day to update".into());
    }
    let mut added = 0usize;
    let mut unresolved = Vec::new();
    for currency in db.currencies()? {
        if currency.code == "USD" {
            continue;
        }
        let have: HashSet<String> = db.rate_dates(currency.id)?.into_iter().collect();
        let missing: Vec<String> = dates_inclusive(&start, &end)
            .into_iter()
            .filter(|day| !have.contains(day))
            .collect();
        if missing.is_empty() {
            continue;
        }
        let saved = db.currency_ticker(currency.id)?;
        let downloaded = download_rates(&currency.code, saved.as_deref(), &missing)?;
        if let Some(ticker) = downloaded.ticker.as_deref() {
            if saved.is_none() {
                let _ = db.set_currency_ticker(currency.id, ticker);
            }
        }
        for day in &missing {
            if let Some(rate) = downloaded.rates.get(day) {
                db.update_rate(&currency.code, day, *rate)?;
                added += 1;
            } else if is_weekend(day) {
                if let Some(rate) = db.last_rate_before(currency.id, day)? {
                    db.update_rate(&currency.code, day, rate)?;
                    added += 1;
                } else {
                    unresolved.push(format!("{} {day}", currency.code));
                }
            } else {
                unresolved.push(format!("{} {day}", currency.code));
            }
        }
    }
    if unresolved.is_empty() {
        Ok(format!("Exchange rates updated: {added} rows"))
    } else {
        Ok(format!(
            "Exchange rates updated: {added} rows; no quotes for {} dates",
            unresolved.len()
        ))
    }
}

struct Download {
    rates: HashMap<String, f64>,
    ticker: Option<String>,
}

fn download_rates(code: &str, saved: Option<&str>, dates: &[String]) -> Result<Download> {
    let mut tickers = Vec::new();
    if let Some(ticker) = saved {
        tickers.push((ticker.to_string(), false));
    } else {
        tickers.extend(ticker_candidates(code));
    }
    let start = dates.first().cloned().unwrap_or_default();
    let end = dates.last().cloned().unwrap_or_default();
    for (ticker, invert) in tickers {
        if let Ok(map) = yahoo_closes(&ticker, &start, &end) {
            if map.is_empty() {
                continue;
            }
            let mut rates = HashMap::new();
            for day in dates {
                if let Some(close) = map.get(day) {
                    let rate = if invert { 1.0 / close } else { *close };
                    if rate.is_finite() && rate > 0.0 {
                        rates.insert(day.clone(), rate);
                    }
                }
            }
            if !rates.is_empty() {
                return Ok(Download {
                    rates,
                    // A saved ticker is read as is, so an inverted one is not saved.
                    ticker: (!invert).then_some(ticker),
                });
            }
        }
    }
    Ok(Download {
        rates: HashMap::new(),
        ticker: None,
    })
}

fn ticker_candidates(code: &str) -> Vec<(String, bool)> {
    vec![
        (format!("{code}USD=X"), false),
        (format!("{code}=X"), true),
        (format!("USD{code}=X"), true),
    ]
}

fn yahoo_closes(ticker: &str, start: &str, end: &str) -> Result<HashMap<String, f64>> {
    let period1 = unix_day(start)?;
    let period2 = unix_day(end)? + 86_400;
    let url = format!(
        "https://query1.finance.yahoo.com/v8/finance/chart/{ticker}?period1={period1}&period2={period2}&interval=1d"
    );
    let mut response = ureq::get(&url)
        .header("User-Agent", "Mozilla/5.0")
        .config()
        .timeout_global(Some(Duration::from_secs(30)))
        .build()
        .call()
        .with_context(|| format!("Yahoo {ticker}"))?;
    let text = response.body_mut().read_to_string()?;
    let value: Value = serde_json::from_str(&text)?;
    let timestamps = value
        .pointer("/chart/result/0/timestamp")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let closes = value
        .pointer("/chart/result/0/indicators/quote/0/close")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut out = HashMap::new();
    for (stamp, close) in timestamps.iter().zip(closes.iter()) {
        let Some(ts) = stamp.as_i64() else { continue };
        let Some(rate) = close.as_f64() else { continue };
        if rate > 0.0 {
            out.insert(day_from_unix(ts), rate);
        }
    }
    Ok(out)
}

fn yesterday() -> String {
    let today = crate::soft_calendar::CivilDate::today();
    today.add_days(-1).format()
}

fn dates_inclusive(start: &str, end: &str) -> Vec<String> {
    let Some(mut day) = crate::soft_calendar::CivilDate::parse(start) else {
        return Vec::new();
    };
    let Some(last) = crate::soft_calendar::CivilDate::parse(end) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    while day.format() <= last.format() {
        out.push(day.format());
        day = day.add_days(1);
        if out.len() > 20_000 {
            break;
        }
    }
    out
}

fn is_weekend(day: &str) -> bool {
    crate::soft_calendar::CivilDate::parse(day)
        .map(|date| {
            let weekday = weekday_mon0(date);
            weekday >= 5
        })
        .unwrap_or(false)
}

fn weekday_mon0(date: crate::soft_calendar::CivilDate) -> u32 {
    let days = days_from_civil(date.year, date.month, date.day);
    ((days + 3).rem_euclid(7)) as u32
}

fn unix_day(day: &str) -> Result<i64> {
    let date = crate::soft_calendar::CivilDate::parse(day).context("date")?;
    Ok(days_from_civil(date.year, date.month, date.day) * 86_400)
}

fn day_from_unix(ts: i64) -> String {
    let days = ts.div_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02}")
}

fn days_from_civil(year: i32, month: u32, day: u32) -> i64 {
    let y = if month <= 2 { year - 1 } else { year } as i64;
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = if month > 2 { month - 3 } else { month + 9 } as i64;
    let doy = (153 * mp + 2) / 5 + day as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    (year as i32, m as u32, d as u32)
}
