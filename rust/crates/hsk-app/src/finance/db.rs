//! SQLite access for the Finance tracker — same `finance.db` as the Python app.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use rusqlite::{params, Connection, OptionalExtension};

use super::format::{major_to_minor, minor_to_major};
use super::series::{Ledger, LedgerExchange, LedgerTx, RateBook};
use crate::soft_calendar::CivilDate;

/// Currency catalog row.
#[derive(Clone, Debug)]
pub struct Currency {
    pub id: i64,
    pub code: String,
    #[allow(dead_code)]
    pub name: String,
    pub symbol: String,
    pub subdivision: i64,
}

/// Category catalog row.
#[derive(Clone, Debug)]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub category_type: i64,
    pub icon: String,
    pub name_local: String,
    pub icon_lucide: String,
}

/// Account row.
#[derive(Clone, Debug)]
pub struct AccountRow {
    pub id: i64,
    pub name: String,
    pub balance_minor: i64,
    pub currency_code: String,
    pub currency_id: i64,
    pub subdivision: i64,
    #[allow(dead_code)]
    pub symbol: String,
    pub is_liquid: bool,
    pub is_cash: bool,
}

impl AccountRow {
    pub fn balance_major(&self) -> f64 {
        minor_to_major(self.balance_minor, self.subdivision)
    }
}

/// Transaction log row.
#[derive(Clone, Debug)]
pub struct TransactionRow {
    pub id: i64,
    pub amount_minor: i64,
    pub description: String,
    pub description_en: String,
    pub category_name: String,
    pub category_type: i64,
    pub category_icon: String,
    pub icon_lucide: String,
    pub currency_id: i64,
    pub currency_code: String,
    #[allow(dead_code)]
    pub symbol: String,
    pub subdivision: i64,
    pub date: String,
    pub tag: String,
}

impl TransactionRow {
    pub fn amount_major(&self) -> f64 {
        minor_to_major(self.amount_minor, self.subdivision)
    }

    pub fn day(&self) -> &str {
        self.date.get(..10).unwrap_or(self.date.as_str())
    }

    pub fn is_income(&self) -> bool {
        self.category_type == 1
    }
}

/// Currency exchange row.
#[derive(Clone, Debug)]
pub struct ExchangeRow {
    pub id: i64,
    pub from_code: String,
    pub to_code: String,
    pub amount_from_minor: i64,
    pub amount_to_minor: i64,
    pub from_subdivision: i64,
    pub to_subdivision: i64,
    pub rate: f64,
    pub fee_minor: i64,
    pub date: String,
    pub description: String,
}

/// Exchange rate table row (USD quoted).
#[derive(Clone, Debug)]
pub struct RateRow {
    pub id: i64,
    pub from_code: String,
    pub to_code: String,
    pub rate: f64,
    pub date: String,
}

/// Filters for the transactions table.
#[derive(Clone, Debug, Default)]
pub struct TxFilter {
    pub description: Option<String>,
    pub category_type: Option<i64>,
    pub category_name: Option<String>,
    pub currency_code: Option<String>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
}

/// Opened Finance database.
pub struct FinanceDb {
    conn: Connection,
    pub path: PathBuf,
}

/// Resolve `sqlite_finance` from `config/config.json`.
pub fn resolve_finance_db_path(project_root: &Path) -> PathBuf {
    if let Some(config) = crate::config::load_app_config(project_root) {
        if let Some(path) = config.get("sqlite_finance").and_then(|v| v.as_str()) {
            let configured = PathBuf::from(path);
            if configured.is_file() {
                return configured;
            }
        }
    }
    project_root.join("databases").join("finance.db")
}

const TX_SELECT: &str = "
    SELECT t._id, t.amount, t.description, IFNULL(t.description_en, ''),
           cat.name, cat.type, IFNULL(cat.icon, ''), IFNULL(cat.name_local, ''),
           IFNULL(cat.icon_lucide, ''),
           c._id, c.code, c.symbol, c.subdivision, t.date,
           COALESCE((
             SELECT GROUP_CONCAT(tg.name, ', ')
             FROM transaction_tags tt
             JOIN tags tg ON tg._id = tt._id_tags
             WHERE tt._id_transactions = t._id
           ), IFNULL(t.tag, ''))
    FROM transactions t
    JOIN categories cat ON t._id_categories = cat._id
    JOIN currencies c ON t._id_currencies = c._id
";

fn map_tx(row: &rusqlite::Row<'_>) -> rusqlite::Result<TransactionRow> {
    Ok(TransactionRow {
        id: row.get(0)?,
        amount_minor: row.get(1)?,
        description: row.get::<_, Option<String>>(2)?.unwrap_or_default(),
        description_en: row.get::<_, Option<String>>(3)?.unwrap_or_default(),
        category_name: row.get::<_, Option<String>>(4)?.unwrap_or_default(),
        category_type: row.get(5)?,
        category_icon: row.get::<_, Option<String>>(6)?.unwrap_or_default(),
        icon_lucide: row.get::<_, Option<String>>(8)?.unwrap_or_default(),
        currency_id: row.get(9)?,
        currency_code: row.get::<_, Option<String>>(10)?.unwrap_or_default(),
        symbol: row.get::<_, Option<String>>(11)?.unwrap_or_default(),
        subdivision: row.get::<_, Option<i64>>(12)?.unwrap_or(100),
        date: row.get::<_, Option<String>>(13)?.unwrap_or_default(),
        tag: row.get::<_, Option<String>>(14)?.unwrap_or_default(),
    })
}

impl FinanceDb {
    /// Open `path`, creating the schema from `recover.sql` when the file is missing.
    pub fn open(path: PathBuf, project_root: &Path) -> Result<Self> {
        if !path.is_file() {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let recover = project_root.join("src/harrix_swiss_knife/apps/finance/recover.sql");
            let conn = Connection::open(&path)
                .with_context(|| format!("create finance db {}", path.display()))?;
            if recover.is_file() {
                let sql = std::fs::read_to_string(&recover)?;
                conn.execute_batch(&sql)?;
            }
            return Ok(Self { conn, path });
        }
        let conn = Connection::open(&path)
            .with_context(|| format!("open finance db {}", path.display()))?;
        Ok(Self { conn, path })
    }

    pub fn currencies(&self) -> Result<Vec<Currency>> {
        let mut stmt = self
            .conn
            .prepare("SELECT _id, code, name, symbol, subdivision FROM currencies ORDER BY _id")?;
        let rows = stmt.query_map([], |row| {
            Ok(Currency {
                id: row.get(0)?,
                code: row.get(1)?,
                name: row.get(2)?,
                symbol: row.get(3)?,
                subdivision: row.get::<_, Option<i64>>(4)?.unwrap_or(100),
            })
        })?;
        Ok(rows.filter_map(Result::ok).collect())
    }

    pub fn categories(&self) -> Result<Vec<Category>> {
        let mut stmt = self.conn.prepare(
            "SELECT _id, name, type, IFNULL(icon, ''), IFNULL(name_local, ''), IFNULL(icon_lucide, '')
             FROM categories ORDER BY type, name",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(Category {
                id: row.get(0)?,
                name: row.get(1)?,
                category_type: row.get(2)?,
                icon: row.get(3)?,
                name_local: row.get(4)?,
                icon_lucide: row.get(5)?,
            })
        })?;
        Ok(rows.filter_map(Result::ok).collect())
    }

    pub fn categories_by_type(&self, category_type: i64) -> Result<Vec<Category>> {
        let mut stmt = self.conn.prepare(
            "SELECT _id, name, type, IFNULL(icon, ''), IFNULL(name_local, ''), IFNULL(icon_lucide, '')
             FROM categories WHERE type = ?1 ORDER BY name",
        )?;
        let rows = stmt.query_map(params![category_type], |row| {
            Ok(Category {
                id: row.get(0)?,
                name: row.get(1)?,
                category_type: row.get(2)?,
                icon: row.get(3)?,
                name_local: row.get(4)?,
                icon_lucide: row.get(5)?,
            })
        })?;
        Ok(rows.filter_map(Result::ok).collect())
    }

    pub fn category_id_by_name(&self, name: &str) -> Result<Option<i64>> {
        Ok(self
            .conn
            .query_row(
                "SELECT _id FROM categories WHERE name = ?1",
                params![name],
                |row| row.get(0),
            )
            .optional()?)
    }

    pub fn default_currency(&self) -> Result<(String, i64, String)> {
        let stored: Option<String> = self
            .conn
            .query_row(
                "SELECT value FROM settings WHERE key = 'default_currency'",
                [],
                |row| row.get(0),
            )
            .optional()?;
        let mut currency_id = 1_i64;
        if let Some(value) = stored {
            if let Ok(id) = value.parse::<i64>() {
                currency_id = id;
            } else if let Some(found) = self.currency_by_code(&value)? {
                return Ok((found.code, found.id, found.symbol));
            }
        }
        if let Some(found) = self.currency_by_id(currency_id)? {
            return Ok((found.code, found.id, found.symbol));
        }
        Ok(("RUB".into(), 1, "₽".into()))
    }

    pub fn set_default_currency(&self, currency_code: &str) -> Result<bool> {
        let Some(currency) = self.currency_by_code(currency_code)? else {
            return Ok(false);
        };
        let updated = self.conn.execute(
            "UPDATE settings SET value = ?1 WHERE key = 'default_currency'",
            params![currency.id.to_string()],
        )?;
        if updated == 0 {
            self.conn.execute(
                "INSERT INTO settings (key, value) VALUES ('default_currency', ?1)",
                params![currency.id.to_string()],
            )?;
        }
        Ok(true)
    }

    pub fn currency_by_id(&self, id: i64) -> Result<Option<Currency>> {
        Ok(self
            .conn
            .query_row(
                "SELECT _id, code, name, symbol, subdivision FROM currencies WHERE _id = ?1",
                params![id],
                |row| {
                    Ok(Currency {
                        id: row.get(0)?,
                        code: row.get(1)?,
                        name: row.get(2)?,
                        symbol: row.get(3)?,
                        subdivision: row.get::<_, Option<i64>>(4)?.unwrap_or(100),
                    })
                },
            )
            .optional()?)
    }

    pub fn currency_by_code(&self, code: &str) -> Result<Option<Currency>> {
        Ok(self
            .conn
            .query_row(
                "SELECT _id, code, name, symbol, subdivision FROM currencies WHERE code = ?1",
                params![code],
                |row| {
                    Ok(Currency {
                        id: row.get(0)?,
                        code: row.get(1)?,
                        name: row.get(2)?,
                        symbol: row.get(3)?,
                        subdivision: row.get::<_, Option<i64>>(4)?.unwrap_or(100),
                    })
                },
            )
            .optional()?)
    }

    pub fn accounts(&self) -> Result<Vec<AccountRow>> {
        let mut stmt = self.conn.prepare(
            "SELECT a._id, a.name, a.balance, c.code, c._id, c.subdivision, c.symbol,
                    a.is_liquid, a.is_cash
             FROM accounts a
             JOIN currencies c ON a._id_currencies = c._id
             ORDER BY a.name",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(AccountRow {
                id: row.get(0)?,
                name: row.get(1)?,
                balance_minor: row.get(2)?,
                currency_code: row.get(3)?,
                currency_id: row.get(4)?,
                subdivision: row.get::<_, Option<i64>>(5)?.unwrap_or(100),
                symbol: row.get::<_, Option<String>>(6)?.unwrap_or_default(),
                is_liquid: row.get::<_, i64>(7)? != 0,
                is_cash: row.get::<_, i64>(8)? != 0,
            })
        })?;
        let mut items: Vec<AccountRow> = rows.filter_map(Result::ok).collect();
        items.sort_by(|a, b| {
            let ga = (!a.is_liquid, a.is_cash);
            let gb = (!b.is_liquid, b.is_cash);
            ga.cmp(&gb)
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
        Ok(items)
    }

    pub fn transactions(
        &self,
        filter: &TxFilter,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<TransactionRow>> {
        let mut sql = String::from(TX_SELECT);
        let mut clauses: Vec<String> = Vec::new();
        if filter.category_type.is_some() {
            clauses.push("cat.type = :category_type".into());
        }
        if filter.category_name.as_ref().is_some_and(|s| !s.is_empty()) {
            clauses.push("cat.name = :category_name".into());
        }
        if filter.currency_code.as_ref().is_some_and(|s| !s.is_empty()) {
            clauses.push("c.code = :currency_code".into());
        }
        if filter.date_from.is_some() && filter.date_to.is_some() {
            clauses.push("t.date BETWEEN :date_from AND :date_to".into());
        }
        if !clauses.is_empty() {
            sql.push_str(" WHERE ");
            sql.push_str(&clauses.join(" AND "));
        }
        sql.push_str(" ORDER BY t.date DESC, t._id DESC");
        let description = filter
            .description
            .as_ref()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        if description.is_none() {
            sql.push_str(" LIMIT :limit OFFSET :offset");
        }
        let mut stmt = self.conn.prepare(&sql)?;
        let mut named: Vec<(&str, &dyn rusqlite::ToSql)> = Vec::new();
        let category_type = filter.category_type.unwrap_or(0);
        let category_name = filter.category_name.clone().unwrap_or_default();
        let currency_code = filter.currency_code.clone().unwrap_or_default();
        let date_from = filter.date_from.clone().unwrap_or_default();
        let date_to = filter.date_to.clone().unwrap_or_default();
        if filter.category_type.is_some() {
            named.push((":category_type", &category_type));
        }
        if filter.category_name.as_ref().is_some_and(|s| !s.is_empty()) {
            named.push((":category_name", &category_name));
        }
        if filter.currency_code.as_ref().is_some_and(|s| !s.is_empty()) {
            named.push((":currency_code", &currency_code));
        }
        if filter.date_from.is_some() && filter.date_to.is_some() {
            named.push((":date_from", &date_from));
            named.push((":date_to", &date_to));
        }
        if description.is_none() {
            named.push((":limit", &limit));
            named.push((":offset", &offset));
        }
        let mut rows = stmt.query(named.as_slice())?;
        let mut out = Vec::new();
        while let Some(row) = rows.next()? {
            out.push(map_tx(row)?);
        }
        if let Some(needle) = description {
            let folded = needle.to_lowercase();
            out.retain(|row| {
                row.description.to_lowercase().contains(&folded)
                    || row.description_en.to_lowercase().contains(&folded)
            });
            let start = offset.max(0) as usize;
            out = out
                .into_iter()
                .skip(start)
                .take(limit.max(0) as usize)
                .collect();
        }
        Ok(out)
    }

    #[allow(dead_code)]
    pub fn transaction_count(&self, filter: &TxFilter) -> Result<i64> {
        Ok(self.transactions(filter, i64::MAX, 0)?.len() as i64)
    }

    pub fn add_transaction(
        &self,
        amount_major: f64,
        description: &str,
        category_id: i64,
        currency_id: i64,
        date: &str,
        tag: &str,
    ) -> Result<()> {
        let subdivision = self
            .currency_by_id(currency_id)?
            .map(|c| c.subdivision)
            .unwrap_or(100);
        let amount = major_to_minor(amount_major, subdivision);
        self.conn.execute(
            "INSERT INTO transactions (amount, description, _id_categories, _id_currencies, date, tag, description_en)
             VALUES (?1, ?2, ?3, ?4, ?5, '', ?6)",
            params![
                amount,
                description.trim(),
                category_id,
                currency_id,
                date,
                self.known_english(description)?
            ],
        )?;
        let id = self.conn.last_insert_rowid();
        self.set_transaction_tags(id, tag)?;
        Ok(())
    }

    /// English text already stored for this description, if any.
    pub fn known_english(&self, description: &str) -> Result<Option<String>> {
        Ok(self
            .conn
            .query_row(
                "SELECT english FROM (
                   SELECT name_en AS english, 0 AS place, _id FROM standard_items
                   WHERE TRIM(name) = ?1 AND TRIM(IFNULL(name_en, '')) != ''
                   UNION ALL
                   SELECT description_en, 1, _id FROM transactions
                   WHERE TRIM(description) = ?1 AND TRIM(IFNULL(description_en, '')) != ''
                 ) ORDER BY place, _id DESC LIMIT 1",
                params![description.trim()],
                |row| row.get(0),
            )
            .optional()?)
    }

    /// Everything the charts and the balance check need, read in one go.
    pub fn ledger(&self, default_id: i64) -> Result<Ledger> {
        let subdivisions: HashMap<i64, i64> = self
            .currencies()?
            .into_iter()
            .map(|currency| (currency.id, currency.subdivision))
            .collect();
        let mut rates: HashMap<i64, Vec<(String, f64)>> = HashMap::new();
        let mut stmt = self.conn.prepare(
            "SELECT _id_currency, date, rate FROM exchange_rates
             WHERE rate IS NOT NULL AND date IS NOT NULL ORDER BY date, _id",
        )?;
        let mut rows = stmt.query([])?;
        while let Some(row) = rows.next()? {
            rates
                .entry(row.get(0)?)
                .or_default()
                .push((row.get(1)?, row.get(2)?));
        }
        let book = RateBook {
            usd_id: self.currency_by_code("USD")?.map(|currency| currency.id),
            rates,
        };
        let mut stmt = self.conn.prepare(
            "SELECT t._id, substr(t.date, 1, 10), t.amount, t._id_currencies, c.name, c.type
             FROM transactions t
             JOIN categories c ON c._id = t._id_categories
             WHERE t.date IS NOT NULL",
        )?;
        let txs = stmt
            .query_map([], |row| {
                Ok(LedgerTx {
                    id: row.get(0)?,
                    date: row.get(1)?,
                    minor: row.get(2)?,
                    currency_id: row.get(3)?,
                    category: row.get(4)?,
                    income: row.get::<_, i64>(5)? == 1,
                    amount: 0.0,
                })
            })?
            .map(|tx| {
                tx.map(|mut tx| {
                    let subdivision = subdivisions.get(&tx.currency_id).copied().unwrap_or(100);
                    let major = minor_to_major(tx.minor, subdivision);
                    tx.amount = book.convert(major, tx.currency_id, default_id, Some(&tx.date));
                    tx
                })
            })
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let mut stmt = self.conn.prepare(
            "SELECT IFNULL(date, ''), _id_currency_from, _id_currency_to, amount_from,
                    amount_to, IFNULL(fee, 0)
             FROM currency_exchanges",
        )?;
        let exchanges = stmt
            .query_map([], |row| {
                Ok(LedgerExchange {
                    date: row.get(0)?,
                    from_id: row.get(1)?,
                    to_id: row.get(2)?,
                    from_minor: row.get(3)?,
                    to_minor: row.get(4)?,
                    fee_minor: row.get(5)?,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(Ledger {
            txs,
            exchanges,
            book,
            default_id,
            subdivisions,
        })
    }

    fn set_transaction_tags(&self, transaction_id: i64, tag_text: &str) -> Result<()> {
        self.conn.execute(
            "DELETE FROM transaction_tags WHERE _id_transactions = ?1",
            params![transaction_id],
        )?;
        let names: Vec<String> = tag_text
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        for name in &names {
            self.conn.execute(
                "INSERT OR IGNORE INTO tags (name) VALUES (?1)",
                params![name],
            )?;
            let tag_id: i64 = self.conn.query_row(
                "SELECT _id FROM tags WHERE name = ?1",
                params![name],
                |row| row.get(0),
            )?;
            self.conn.execute(
                "INSERT OR IGNORE INTO transaction_tags (_id_transactions, _id_tags) VALUES (?1, ?2)",
                params![transaction_id, tag_id],
            )?;
        }
        let joined = names.join(", ");
        self.conn.execute(
            "UPDATE transactions SET tag = ?1 WHERE _id = ?2",
            params![joined, transaction_id],
        )?;
        Ok(())
    }

    fn has_rates(&self) -> bool {
        self.conn
            .query_row("SELECT 1 FROM exchange_rates LIMIT 1", [], |_| Ok(()))
            .optional()
            .ok()
            .flatten()
            .is_some()
    }

    fn conversion_sql(&self, currency_id: i64, use_tx_date: bool) -> Result<(String, String)> {
        if !self.has_rates() {
            return Ok((String::new(), "t.amount".into()));
        }
        let usd_id = self.currency_by_code("USD")?.map(|c| c.id).unwrap_or(-1);
        let day = if use_tx_date {
            "t.date".to_string()
        } else {
            format!("'{}'", CivilDate::today().format())
        };
        let source_date = format!("AND ser2.date <= {day}");
        let target_date = format!("AND ter2.date <= {day}");
        let direct_date = format!("AND er2.date <= {day}");
        if currency_id == usd_id {
            let join = format!(
                "LEFT JOIN exchange_rates er ON er._id_currency = t._id_currencies
                   AND er.date = (
                     SELECT MAX(date) FROM exchange_rates er2
                     WHERE er2._id_currency = t._id_currencies {direct_date}
                   )"
            );
            let case_sql = format!(
                "CASE WHEN t._id_currencies = {currency_id} THEN t.amount
                      ELSE COALESCE(er.rate * t.amount, t.amount) END"
            );
            return Ok((join, case_sql));
        }
        let join = format!(
            "LEFT JOIN exchange_rates source_er ON source_er._id_currency = t._id_currencies
               AND source_er.date = (
                 SELECT MAX(date) FROM exchange_rates ser2
                 WHERE ser2._id_currency = t._id_currencies {source_date}
               )
             LEFT JOIN exchange_rates target_er ON target_er._id_currency = {currency_id}
               AND target_er.date = (
                 SELECT MAX(date) FROM exchange_rates ter2
                 WHERE ter2._id_currency = {currency_id} {target_date}
               )"
        );
        let case_sql = format!(
            "CASE
               WHEN t._id_currencies = {currency_id} THEN t.amount
               WHEN t._id_currencies = {usd_id} THEN COALESCE(t.amount / NULLIF(target_er.rate, 0), t.amount)
               ELSE COALESCE(source_er.rate * t.amount / NULLIF(target_er.rate, 0), t.amount)
             END"
        );
        Ok((join, case_sql))
    }

    pub fn income_vs_expenses(
        &self,
        currency_id: i64,
        date_from: Option<&str>,
        date_to: Option<&str>,
    ) -> Result<(f64, f64)> {
        self.income_vs_expenses_at(currency_id, date_from, date_to, true)
    }

    /// Income and expense by the rate of each transaction date, or by the latest rates.
    pub fn income_vs_expenses_at(
        &self,
        currency_id: i64,
        date_from: Option<&str>,
        date_to: Option<&str>,
        by_date: bool,
    ) -> Result<(f64, f64)> {
        let (join, conv) = self.conversion_sql(currency_id, by_date)?;
        let mut where_extra = String::new();
        if date_from.is_some() && date_to.is_some() {
            where_extra = " AND t.date BETWEEN ?1 AND ?2".into();
        }
        let income_sql = format!(
            "SELECT COALESCE(SUM({conv}), 0) FROM transactions t
             JOIN categories cat ON t._id_categories = cat._id
             {join}
             WHERE cat.type = 1{where_extra}"
        );
        let expense_sql = format!(
            "SELECT COALESCE(SUM({conv}), 0) FROM transactions t
             JOIN categories cat ON t._id_categories = cat._id
             {join}
             WHERE cat.type = 0{where_extra}"
        );
        let income_minor: f64 = if let (Some(from), Some(to)) = (date_from, date_to) {
            self.conn
                .query_row(&income_sql, params![from, to], |row| row.get(0))?
        } else {
            self.conn.query_row(&income_sql, [], |row| row.get(0))?
        };
        let expense_minor: f64 = if let (Some(from), Some(to)) = (date_from, date_to) {
            self.conn
                .query_row(&expense_sql, params![from, to], |row| row.get(0))?
        } else {
            self.conn.query_row(&expense_sql, [], |row| row.get(0))?
        };
        Ok((income_minor / 100.0, expense_minor / 100.0))
    }

    /// Category totals of one type (`0` expense, `1` income), largest first.
    pub fn category_totals_by_type(
        &self,
        currency_id: i64,
        date_from: &str,
        date_to: &str,
        category_type: i64,
    ) -> Result<Vec<(String, f64)>> {
        let (join, conv) = self.conversion_sql(currency_id, true)?;
        let sql = format!(
            "SELECT cat.name, COALESCE(SUM({conv}), 0)
             FROM transactions t
             JOIN categories cat ON t._id_categories = cat._id
             {join}
             WHERE cat.type = ?3 AND t.date BETWEEN ?1 AND ?2
             GROUP BY cat.name"
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(params![date_from, date_to, category_type], |row| {
            Ok((
                row.get::<_, Option<String>>(0)?.unwrap_or_default(),
                row.get::<_, f64>(1)? / 100.0,
            ))
        })?;
        let mut out: Vec<(String, f64)> = rows.filter_map(Result::ok).collect();
        out.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        Ok(out)
    }

    /// Expense rows in a date range: `(category, date, description, amount)`.
    pub fn expense_transactions(
        &self,
        currency_id: i64,
        date_from: &str,
        date_to: &str,
    ) -> Result<Vec<(String, String, String, f64)>> {
        let (join, conv) = self.conversion_sql(currency_id, true)?;
        let sql = format!(
            "SELECT cat.name, t.date, IFNULL(t.description, ''), {conv}
             FROM transactions t
             JOIN categories cat ON t._id_categories = cat._id
             {join}
             WHERE cat.type = 0 AND t.date BETWEEN ?1 AND ?2
             ORDER BY t.date DESC, t._id DESC"
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(params![date_from, date_to], |row| {
            Ok((
                row.get::<_, Option<String>>(0)?.unwrap_or_default(),
                row.get::<_, Option<String>>(1)?.unwrap_or_default(),
                row.get::<_, Option<String>>(2)?.unwrap_or_default(),
                row.get::<_, f64>(3)? / 100.0,
            ))
        })?;
        Ok(rows.filter_map(Result::ok).collect())
    }

    /// Per currency: transaction count and the sum in that currency, without conversion.
    pub fn transaction_totals_by_currency(&self) -> Result<Vec<(String, i64, f64)>> {
        let mut stmt = self.conn.prepare(
            "SELECT c.code, COUNT(t._id), COALESCE(SUM(t.amount), 0)
             FROM currencies c
             LEFT JOIN transactions t ON t._id_currencies = c._id
             GROUP BY c._id
             ORDER BY c.code",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, Option<String>>(0)?.unwrap_or_default(),
                row.get::<_, i64>(1)?,
                row.get::<_, f64>(2)? / 100.0,
            ))
        })?;
        Ok(rows.filter_map(Result::ok).collect())
    }

    /// Yearly expense totals by category name, in default-currency major units.
    pub fn yearly_expense_by_category(
        &self,
        currency_id: i64,
    ) -> Result<Vec<(String, String, f64)>> {
        let (join, conv) = self.conversion_sql(currency_id, true)?;
        let sql = format!(
            "SELECT strftime('%Y', t.date), cat.name, COALESCE(SUM({conv}), 0)
             FROM transactions t
             JOIN categories cat ON t._id_categories = cat._id
             {join}
             WHERE cat.type = 0
             GROUP BY strftime('%Y', t.date), cat.name
             ORDER BY 1, 2"
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, Option<String>>(0)?.unwrap_or_default(),
                row.get::<_, Option<String>>(1)?.unwrap_or_default(),
                row.get::<_, f64>(2)? / 100.0,
            ))
        })?;
        Ok(rows.filter_map(Result::ok).collect())
    }

    /// Monthly expense totals by category name, in default-currency major units.
    pub fn monthly_expense_by_category(
        &self,
        currency_id: i64,
    ) -> Result<Vec<(String, String, f64)>> {
        let (join, conv) = self.conversion_sql(currency_id, true)?;
        let sql = format!(
            "SELECT strftime('%Y-%m', t.date), cat.name, COALESCE(SUM({conv}), 0)
             FROM transactions t
             JOIN categories cat ON t._id_categories = cat._id
             {join}
             WHERE cat.type = 0
             GROUP BY strftime('%Y-%m', t.date), cat.name
             ORDER BY 1, 2"
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, Option<String>>(0)?.unwrap_or_default(),
                row.get::<_, Option<String>>(1)?.unwrap_or_default(),
                row.get::<_, f64>(2)? / 100.0,
            ))
        })?;
        Ok(rows.filter_map(Result::ok).collect())
    }

    pub fn monthly_income_expense(&self, currency_id: i64) -> Result<Vec<(String, f64, f64)>> {
        let (join, conv) = self.conversion_sql(currency_id, true)?;
        let sql = format!(
            "SELECT strftime('%Y-%m', t.date),
                    COALESCE(SUM(CASE WHEN cat.type = 1 THEN {conv} ELSE 0 END), 0),
                    COALESCE(SUM(CASE WHEN cat.type = 0 THEN {conv} ELSE 0 END), 0)
             FROM transactions t
             JOIN categories cat ON t._id_categories = cat._id
             {join}
             GROUP BY strftime('%Y-%m', t.date)
             ORDER BY 1"
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, Option<String>>(0)?.unwrap_or_default(),
                row.get::<_, f64>(1)? / 100.0,
                row.get::<_, f64>(2)? / 100.0,
            ))
        })?;
        Ok(rows.filter_map(Result::ok).collect())
    }

    pub fn total_accounts_balance(&self, currency_id: i64) -> Result<f64> {
        let accounts = self.accounts()?;
        let mut total = 0.0;
        for account in accounts {
            total += self.convert_amount(
                account.balance_major(),
                account.currency_id,
                currency_id,
                None,
            )?;
        }
        Ok(total)
    }

    pub fn currency_account_totals(&self) -> Result<HashMap<String, f64>> {
        let mut map = HashMap::new();
        for account in self.accounts()? {
            *map.entry(account.currency_code.clone()).or_insert(0.0) += account.balance_major();
        }
        Ok(map)
    }

    pub fn convert_amount(
        &self,
        amount: f64,
        from_id: i64,
        to_id: i64,
        date: Option<&str>,
    ) -> Result<f64> {
        if from_id == to_id {
            return Ok(amount);
        }
        let usd = self.currency_by_code("USD")?.map(|c| c.id);
        let rate = |currency_id: i64| -> Result<Option<f64>> {
            if usd == Some(currency_id) {
                return Ok(Some(1.0));
            }
            let value = if let Some(day) = date {
                self.conn
                    .query_row(
                        "SELECT rate FROM exchange_rates
                         WHERE _id_currency = ?1 AND date <= ?2
                         ORDER BY date DESC LIMIT 1",
                        params![currency_id, day],
                        |row| row.get(0),
                    )
                    .optional()?
            } else {
                self.conn
                    .query_row(
                        "SELECT rate FROM exchange_rates
                         WHERE _id_currency = ?1 AND date <= ?2
                         ORDER BY date DESC LIMIT 1",
                        params![currency_id, CivilDate::today().format()],
                        |row| row.get(0),
                    )
                    .optional()?
            };
            Ok(value)
        };
        let from_rate = rate(from_id)?.unwrap_or(1.0);
        let to_rate = rate(to_id)?.unwrap_or(1.0);
        if to_rate == 0.0 {
            return Ok(amount);
        }
        Ok(amount * from_rate / to_rate)
    }

    pub fn exchanges(&self) -> Result<Vec<ExchangeRow>> {
        let mut stmt = self.conn.prepare(
            "SELECT ce._id, cf.code, ct.code, ce.amount_from, ce.amount_to,
                    cf.subdivision, ct.subdivision, ce.exchange_rate, IFNULL(ce.fee, 0),
                    ce.date, IFNULL(ce.description, '')
             FROM currency_exchanges ce
             JOIN currencies cf ON ce._id_currency_from = cf._id
             JOIN currencies ct ON ce._id_currency_to = ct._id
             ORDER BY ce.date DESC, ce._id DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(ExchangeRow {
                id: row.get(0)?,
                from_code: row.get(1)?,
                to_code: row.get(2)?,
                amount_from_minor: row.get(3)?,
                amount_to_minor: row.get(4)?,
                from_subdivision: row.get::<_, Option<i64>>(5)?.unwrap_or(100),
                to_subdivision: row.get::<_, Option<i64>>(6)?.unwrap_or(100),
                rate: row.get::<_, Option<f64>>(7)?.unwrap_or(0.0),
                fee_minor: row.get(8)?,
                date: row.get::<_, Option<String>>(9)?.unwrap_or_default(),
                description: row.get(10)?,
            })
        })?;
        Ok(rows.filter_map(Result::ok).collect())
    }

    pub fn add_exchange(
        &self,
        from_id: i64,
        to_id: i64,
        amount_from: f64,
        amount_to: f64,
        rate: f64,
        fee: f64,
        date: &str,
        description: &str,
    ) -> Result<()> {
        let from = self.currency_by_id(from_id)?.context("from currency")?;
        let to = self.currency_by_id(to_id)?.context("to currency")?;
        self.conn.execute(
            "INSERT INTO currency_exchanges
             (_id_currency_from, _id_currency_to, amount_from, amount_to, exchange_rate, fee, date, description)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                from_id,
                to_id,
                major_to_minor(amount_from, from.subdivision),
                major_to_minor(amount_to, to.subdivision),
                rate,
                major_to_minor(fee, from.subdivision),
                date,
                description
            ],
        )?;
        Ok(())
    }

    pub fn rates(
        &self,
        currency_code: Option<&str>,
        date_from: Option<&str>,
        date_to: Option<&str>,
        limit: i64,
    ) -> Result<Vec<RateRow>> {
        let mut sql = String::from(
            "SELECT er._id, 'USD', c.code, er.rate, er.date
             FROM exchange_rates er
             JOIN currencies c ON er._id_currency = c._id
             WHERE 1=1",
        );
        if currency_code.is_some() {
            sql.push_str(" AND c.code = ?1");
        }
        if date_from.is_some() && date_to.is_some() {
            if currency_code.is_some() {
                sql.push_str(" AND er.date BETWEEN ?2 AND ?3");
            } else {
                sql.push_str(" AND er.date BETWEEN ?1 AND ?2");
            }
        }
        sql.push_str(" ORDER BY er.date DESC, er._id DESC LIMIT ");
        sql.push_str(&limit.max(1).to_string());
        let mut stmt = self.conn.prepare(&sql)?;
        let map_row = |row: &rusqlite::Row<'_>| -> rusqlite::Result<RateRow> {
            Ok(RateRow {
                id: row.get(0)?,
                from_code: row.get(1)?,
                to_code: row.get(2)?,
                rate: row.get::<_, Option<f64>>(3)?.unwrap_or(0.0),
                date: row.get::<_, Option<String>>(4)?.unwrap_or_default(),
            })
        };
        let rows = match (currency_code, date_from, date_to) {
            (Some(code), Some(from), Some(to)) => {
                stmt.query_map(params![code, from, to], map_row)?
            }
            (Some(code), _, _) => stmt.query_map(params![code], map_row)?,
            (None, Some(from), Some(to)) => stmt.query_map(params![from, to], map_row)?,
            _ => stmt.query_map([], map_row)?,
        };
        Ok(rows.filter_map(Result::ok).collect())
    }

    pub fn rate_series(
        &self,
        currency_code: &str,
        date_from: Option<&str>,
        date_to: Option<&str>,
    ) -> Result<Vec<(String, f64)>> {
        let mut sql = String::from(
            "SELECT er.date, er.rate
             FROM exchange_rates er
             JOIN currencies c ON er._id_currency = c._id
             WHERE c.code = ?1",
        );
        if date_from.is_some() && date_to.is_some() {
            sql.push_str(" AND er.date BETWEEN ?2 AND ?3");
        }
        sql.push_str(" ORDER BY er.date ASC");
        let mut stmt = self.conn.prepare(&sql)?;
        let map_row = |row: &rusqlite::Row<'_>| -> rusqlite::Result<(String, f64)> {
            Ok((
                row.get::<_, Option<String>>(0)?.unwrap_or_default(),
                row.get::<_, Option<f64>>(1)?.unwrap_or(0.0),
            ))
        };
        let rows = if let (Some(from), Some(to)) = (date_from, date_to) {
            stmt.query_map(params![currency_code, from, to], map_row)?
        } else {
            stmt.query_map(params![currency_code], map_row)?
        };
        Ok(rows.filter_map(Result::ok).collect())
    }

    /// Exact stored rate for `currency_code` on `date`, if any (Python `get_currency_exchange_rate_by_date`).
    pub fn rate_exact(&self, currency_code: &str, date: &str) -> Result<Option<f64>> {
        if currency_code == "USD" {
            return Ok(Some(1.0));
        }
        let currency = self
            .currency_by_code(currency_code)
            .ok()
            .flatten()
            .context("currency")?;
        Ok(self
            .conn
            .query_row(
                "SELECT rate FROM exchange_rates
                 WHERE _id_currency = ?1 AND date = ?2
                 LIMIT 1",
                params![currency.id, date],
                |row| row.get::<_, Option<f64>>(0),
            )
            .optional()?
            .flatten())
    }

    pub fn update_rate(&self, currency_code: &str, date: &str, rate: f64) -> Result<()> {
        let currency = self
            .currency_by_code(currency_code)
            .ok()
            .flatten()
            .context("currency")?;
        let existing: Option<i64> = self
            .conn
            .query_row(
                "SELECT _id FROM exchange_rates WHERE _id_currency = ?1 AND date = ?2",
                params![currency.id, date],
                |row| row.get(0),
            )
            .optional()?;
        if let Some(id) = existing {
            self.conn.execute(
                "UPDATE exchange_rates SET rate = ?1 WHERE _id = ?2",
                params![rate, id],
            )?;
        } else {
            self.conn.execute(
                "INSERT INTO exchange_rates (_id_currency, rate, date) VALUES (?1, ?2, ?3)",
                params![currency.id, rate, date],
            )?;
        }
        Ok(())
    }

    pub fn delete_rates_last_days(&self, days: i64) -> Result<usize> {
        let changed = self.conn.execute(
            "DELETE FROM exchange_rates WHERE date >= ?1",
            params![CivilDate::today().add_days(-(days as i32)).format()],
        )?;
        Ok(changed)
    }

    pub fn earliest_transaction_date(&self) -> Result<Option<String>> {
        Ok(self
            .conn
            .query_row(
                "SELECT MIN(date) FROM transactions WHERE date IS NOT NULL",
                [],
                |row| row.get(0),
            )
            .optional()?
            .flatten())
    }

    pub fn delete_transaction(&self, id: i64) -> Result<()> {
        self.conn.execute(
            "DELETE FROM transaction_tags WHERE _id_transactions = ?1",
            params![id],
        )?;
        self.conn
            .execute("DELETE FROM transactions WHERE _id = ?1", params![id])?;
        Ok(())
    }

    pub fn update_transaction(
        &self,
        id: i64,
        amount_major: f64,
        description: &str,
        category_id: i64,
        currency_id: i64,
        date: &str,
        tag: &str,
    ) -> Result<()> {
        let subdivision = self
            .currency_by_id(currency_id)?
            .map(|c| c.subdivision)
            .unwrap_or(100);
        let amount = major_to_minor(amount_major, subdivision);
        self.conn.execute(
            "UPDATE transactions
             SET amount = ?1, description = ?2, _id_categories = ?3, _id_currencies = ?4,
                 date = ?5,
                 description_en = CASE WHEN TRIM(description) = ?2 THEN description_en END
             WHERE _id = ?6",
            params![
                amount,
                description.trim(),
                category_id,
                currency_id,
                date,
                id
            ],
        )?;
        self.set_transaction_tags(id, tag)?;
        Ok(())
    }

    pub fn category_id_by_name_and_type(
        &self,
        name: &str,
        category_type: i64,
    ) -> Result<Option<i64>> {
        Ok(self
            .conn
            .query_row(
                "SELECT _id FROM categories WHERE name = ?1 AND type = ?2",
                params![name, category_type],
                |row| row.get(0),
            )
            .optional()?)
    }

    pub fn add_currency(
        &self,
        code: &str,
        name: &str,
        symbol: &str,
        subdivision: i64,
    ) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO currencies (code, name, symbol, subdivision)
             VALUES (?1, ?2, ?3, ?4)",
            params![code, name, symbol, subdivision],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn add_category(&self, name: &str, category_type: i64) -> Result<i64> {
        self.add_category_details(name, category_type, "", "", "")
    }

    pub fn add_category_details(
        &self,
        name: &str,
        category_type: i64,
        icon: &str,
        name_local: &str,
        icon_lucide: &str,
    ) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO categories (name, type, icon, name_local, icon_lucide)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                name.trim(),
                category_type,
                icon.trim(),
                name_local.trim(),
                icon_lucide.trim()
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn add_account(
        &self,
        name: &str,
        balance_major: f64,
        currency_id: i64,
        liquid: bool,
        cash: bool,
    ) -> Result<()> {
        let subdivision = self
            .currency_by_id(currency_id)?
            .map(|c| c.subdivision)
            .unwrap_or(100);
        self.conn.execute(
            "INSERT INTO accounts (name, balance, _id_currencies, is_liquid, is_cash)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                name,
                major_to_minor(balance_major, subdivision),
                currency_id,
                i64::from(liquid),
                i64::from(cash)
            ],
        )?;
        Ok(())
    }

    pub fn delete_account(&self, id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM accounts WHERE _id = ?1", params![id])?;
        Ok(())
    }

    pub fn delete_exchange(&self, id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM currency_exchanges WHERE _id = ?1", params![id])?;
        Ok(())
    }

    pub fn standard_items(&self) -> Result<Vec<(i64, String, String, String)>> {
        let mut stmt = self.conn.prepare(
            "SELECT s._id, s.name, IFNULL(s.name_en, ''), IFNULL(c.name, '')
             FROM standard_items s
             LEFT JOIN categories c ON c._id = s._id_categories
             ORDER BY s.name",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })?;
        Ok(rows.filter_map(Result::ok).collect())
    }

    pub fn descriptions_missing_en(&self, limit: i64) -> Result<Vec<String>> {
        let mut stmt = self.conn.prepare(
            "SELECT description FROM transactions
             WHERE description IS NOT NULL AND TRIM(description) != ''
               AND (description_en IS NULL OR TRIM(description_en) = '')
             GROUP BY description
             ORDER BY MAX(_id) DESC
             LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit], |row| row.get(0))?;
        Ok(rows.filter_map(Result::ok).collect())
    }

    pub fn set_description_en(&self, description: &str, english: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE transactions SET description_en = ?1
             WHERE TRIM(description) = TRIM(?2)
               AND (description_en IS NULL OR TRIM(description_en) = '')",
            params![english, description],
        )?;
        Ok(())
    }

    pub fn currency_ticker(&self, currency_id: i64) -> Result<Option<String>> {
        Ok(self
            .conn
            .query_row(
                "SELECT ticker FROM currencies WHERE _id = ?1",
                params![currency_id],
                |row| row.get::<_, Option<String>>(0),
            )
            .optional()?
            .flatten()
            .filter(|value| !value.is_empty()))
    }

    pub fn set_currency_ticker(&self, currency_id: i64, ticker: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE currencies SET ticker = ?1 WHERE _id = ?2",
            params![ticker, currency_id],
        )?;
        Ok(())
    }

    pub fn rate_dates(&self, currency_id: i64) -> Result<Vec<String>> {
        let mut stmt = self
            .conn
            .prepare("SELECT date FROM exchange_rates WHERE _id_currency = ?1")?;
        let rows = stmt.query_map(params![currency_id], |row| row.get(0))?;
        Ok(rows.filter_map(Result::ok).collect())
    }

    pub fn last_rate_before(&self, currency_id: i64, date: &str) -> Result<Option<f64>> {
        Ok(self
            .conn
            .query_row(
                "SELECT rate FROM exchange_rates
                 WHERE _id_currency = ?1 AND date < ?2 AND rate > 0
                 ORDER BY date DESC LIMIT 1",
                params![currency_id, date],
                |row| row.get(0),
            )
            .optional()?)
    }

    pub fn clean_invalid_rates(&self) -> Result<()> {
        self.conn.execute(
            "DELETE FROM exchange_rates WHERE rate IS NULL OR rate = 0",
            [],
        )?;
        Ok(())
    }

    pub fn update_category(
        &self,
        id: i64,
        name: &str,
        category_type: i64,
        name_local: &str,
        icon: &str,
        icon_lucide: &str,
    ) -> Result<()> {
        self.conn.execute(
            "UPDATE categories
             SET name = ?1, type = ?2, name_local = ?3, icon = ?4, icon_lucide = ?5
             WHERE _id = ?6",
            params![
                name.trim(),
                category_type,
                name_local.trim(),
                icon.trim(),
                icon_lucide.trim(),
                id
            ],
        )?;
        Ok(())
    }

    pub fn category_in_use(&self, id: i64) -> Result<bool> {
        let count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM transactions WHERE _id_categories = ?1",
            params![id],
            |row| row.get(0),
        )?;
        Ok(count > 0)
    }

    pub fn delete_category(&self, id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM categories WHERE _id = ?1", params![id])?;
        Ok(())
    }

    pub fn update_currency(
        &self,
        id: i64,
        code: &str,
        name: &str,
        symbol: &str,
        subdivision: i64,
    ) -> Result<()> {
        self.conn.execute(
            "UPDATE currencies SET code = ?1, name = ?2, symbol = ?3, subdivision = ?4 WHERE _id = ?5",
            params![code.trim(), name.trim(), symbol.trim(), subdivision.max(1), id],
        )?;
        Ok(())
    }

    pub fn currency_in_use(&self, id: i64) -> Result<bool> {
        let tx: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM transactions WHERE _id_currencies = ?1",
            params![id],
            |row| row.get(0),
        )?;
        let accounts: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM accounts WHERE _id_currencies = ?1",
            params![id],
            |row| row.get(0),
        )?;
        Ok(tx > 0 || accounts > 0)
    }

    pub fn delete_currency(&self, id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM currencies WHERE _id = ?1", params![id])?;
        Ok(())
    }

    pub fn update_account(
        &self,
        id: i64,
        name: &str,
        balance_major: f64,
        currency_id: i64,
        liquid: bool,
        cash: bool,
    ) -> Result<()> {
        let subdivision = self
            .currency_by_id(currency_id)?
            .map(|c| c.subdivision)
            .unwrap_or(100);
        self.conn.execute(
            "UPDATE accounts
             SET name = ?1, balance = ?2, _id_currencies = ?3, is_liquid = ?4, is_cash = ?5
             WHERE _id = ?6",
            params![
                name.trim(),
                major_to_minor(balance_major, subdivision),
                currency_id,
                i64::from(liquid),
                i64::from(cash),
                id
            ],
        )?;
        Ok(())
    }

    pub fn update_exchange(
        &self,
        id: i64,
        from_id: i64,
        to_id: i64,
        amount_from: f64,
        amount_to: f64,
        rate: f64,
        fee: f64,
        date: &str,
        description: &str,
    ) -> Result<()> {
        let from = self.currency_by_id(from_id)?.context("from currency")?;
        let to = self.currency_by_id(to_id)?.context("to currency")?;
        self.conn.execute(
            "UPDATE currency_exchanges
             SET _id_currency_from = ?1, _id_currency_to = ?2, amount_from = ?3, amount_to = ?4,
                 exchange_rate = ?5, fee = ?6, date = ?7, description = ?8
             WHERE _id = ?9",
            params![
                from_id,
                to_id,
                major_to_minor(amount_from, from.subdivision),
                major_to_minor(amount_to, to.subdivision),
                rate,
                major_to_minor(fee, from.subdivision),
                date,
                description.trim(),
                id
            ],
        )?;
        Ok(())
    }

    pub fn set_transaction_date(&self, id: i64, date: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE transactions SET date = ?1 WHERE _id = ?2",
            params![date, id],
        )?;
        Ok(())
    }

    /// Add an item, or change the category of an existing one.
    pub fn add_standard_item(&self, name: &str, category_id: i64) -> Result<()> {
        let changed = self.conn.execute(
            "UPDATE standard_items SET _id_categories = ?2 WHERE TRIM(name) = ?1",
            params![name.trim(), category_id],
        )?;
        if changed > 0 {
            return Ok(());
        }
        let english = self.known_english(name)?.unwrap_or_default();
        self.add_standard_item_details(name, &english, category_id)
    }

    pub fn add_standard_item_details(
        &self,
        name: &str,
        name_en: &str,
        category_id: i64,
    ) -> Result<()> {
        self.conn.execute(
            "INSERT OR IGNORE INTO standard_items (name, name_en, _id_categories)
             VALUES (?1, ?2, ?3)",
            params![name.trim(), name_en.trim(), category_id],
        )?;
        Ok(())
    }

    pub fn standard_item_by_id(&self, id: i64) -> Result<Option<(String, String, String)>> {
        let mut stmt = self.conn.prepare(
            "SELECT s.name, IFNULL(s.name_en, ''), IFNULL(c.name, '')
             FROM standard_items s
             LEFT JOIN categories c ON c._id = s._id_categories
             WHERE s._id = ?1",
        )?;
        let mut rows = stmt.query(params![id])?;
        let Some(row) = rows.next()? else {
            return Ok(None);
        };
        Ok(Some((row.get(0)?, row.get(1)?, row.get(2)?)))
    }

    pub fn update_standard_item(
        &self,
        id: i64,
        name: &str,
        name_en: &str,
        category_id: i64,
    ) -> Result<()> {
        self.conn.execute(
            "UPDATE standard_items SET name = ?1, name_en = ?2, _id_categories = ?3 WHERE _id = ?4",
            params![name.trim(), name_en.trim(), category_id, id],
        )?;
        Ok(())
    }

    pub fn delete_standard_item(&self, id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM standard_items WHERE _id = ?1", params![id])?;
        Ok(())
    }

    /// Past description → category pairs, most used first.
    pub fn category_history(&self, limit: i64) -> Result<Vec<(String, String, i64)>> {
        let mut stmt = self.conn.prepare(
            "SELECT t.description, c.name, COUNT(*)
             FROM transactions t
             JOIN categories c ON c._id = t._id_categories
             WHERE TRIM(t.description) != ''
             GROUP BY t.description, c.name
             ORDER BY COUNT(*) DESC
             LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })?;
        Ok(rows.filter_map(Result::ok).collect())
    }

    pub fn recent_descriptions(&self, limit: i64) -> Result<Vec<String>> {
        let mut stmt = self.conn.prepare(
            "SELECT description FROM transactions
             WHERE TRIM(description) != ''
             GROUP BY description
             ORDER BY MAX(_id) DESC
             LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit], |row| row.get(0))?;
        Ok(rows.filter_map(Result::ok).collect())
    }

    pub fn revision_ids_on_date(&self, currency_id: i64, date: &str) -> Result<Vec<i64>> {
        let mut stmt = self.conn.prepare(
            "SELECT t._id FROM transactions t
             JOIN categories c ON c._id = t._id_categories
             WHERE t._id_currencies = ?1 AND t.date = ?2
               AND c.name IN ('Revision Income', 'Revision Expense')",
        )?;
        let rows = stmt.query_map(params![currency_id, date], |row| row.get(0))?;
        Ok(rows.filter_map(Result::ok).collect())
    }

    /// Tag names, most recently used first.
    pub fn tag_names(&self) -> Result<Vec<String>> {
        let mut stmt = self.conn.prepare(
            "SELECT tg.name
             FROM tags tg
             LEFT JOIN transaction_tags tt ON tt._id_tags = tg._id
             LEFT JOIN transactions t ON t._id = tt._id_transactions
             GROUP BY tg._id
             ORDER BY MAX(t.date) DESC, tg.name COLLATE NOCASE",
        )?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
        Ok(rows.filter_map(Result::ok).collect())
    }

    /// Transactions that carry `tag`.
    pub fn transactions_by_tag(&self, tag: &str) -> Result<Vec<TransactionRow>> {
        let sql = format!(
            "{TX_SELECT}
             WHERE t._id IN (
               SELECT tt._id_transactions
               FROM transaction_tags tt
               JOIN tags tg ON tg._id = tt._id_tags
               WHERE tg.name = ?1
             )
             ORDER BY t.date DESC, t._id DESC"
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(params![tag], map_tx)?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    /// Drop one tag from a transaction and refresh the fallback tag text.
    pub fn remove_transaction_tag(&self, transaction_id: i64, tag: &str) -> Result<()> {
        self.conn.execute(
            "DELETE FROM transaction_tags
             WHERE _id_transactions = ?1
               AND _id_tags = (SELECT _id FROM tags WHERE name = ?2)",
            params![transaction_id, tag],
        )?;
        let remaining: String = self
            .conn
            .query_row(
                "SELECT COALESCE(GROUP_CONCAT(tg.name, ', '), '')
                 FROM transaction_tags tt
                 JOIN tags tg ON tg._id = tt._id_tags
                 WHERE tt._id_transactions = ?1",
                params![transaction_id],
                |row| row.get(0),
            )
            .unwrap_or_default();
        self.conn.execute(
            "UPDATE transactions SET tag = ?1 WHERE _id = ?2",
            params![remaining, transaction_id],
        )?;
        Ok(())
    }

    /// Years that have expenses, the newest first.
    pub fn expense_years(&self) -> Result<Vec<i32>> {
        let mut stmt = self.conn.prepare(
            "SELECT DISTINCT CAST(substr(t.date, 1, 4) AS INTEGER) AS year
             FROM transactions t
             JOIN categories c ON c._id = t._id_categories
             WHERE c.type = 0 AND t.date IS NOT NULL
             ORDER BY year DESC",
        )?;
        let rows = stmt.query_map([], |row| row.get(0))?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    /// Revision expenses of a currency as id and minor amount, the newest first.
    pub fn revision_expenses(&self, currency_id: i64) -> Result<Vec<(i64, i64)>> {
        let mut stmt = self.conn.prepare(
            "SELECT t._id, t.amount FROM transactions t
             JOIN categories c ON c._id = t._id_categories
             WHERE t._id_currencies = ?1 AND c.name = 'Revision Expense'
             ORDER BY t.date DESC, t._id DESC",
        )?;
        let rows = stmt.query_map(params![currency_id], |row| Ok((row.get(0)?, row.get(1)?)))?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    /// Run several changes together: an error undoes all of them.
    pub fn in_transaction<T>(&self, change: impl FnOnce() -> Result<T>) -> Result<T> {
        self.conn.execute_batch("BEGIN")?;
        let result = change();
        let end = if result.is_ok() { "COMMIT" } else { "ROLLBACK" };
        self.conn.execute_batch(end)?;
        result
    }

    /// Amount, currency code, and category of the latest transaction with this text.
    pub fn last_by_description(&self, text: &str) -> Result<Option<(f64, String, String)>> {
        Ok(self
            .conn
            .query_row(
                "SELECT t.amount, IFNULL(cu.subdivision, 100), cu.code, c.name
                 FROM transactions t
                 JOIN categories c ON c._id = t._id_categories
                 JOIN currencies cu ON cu._id = t._id_currencies
                 WHERE TRIM(t.description) = ?1
                 ORDER BY t.date DESC, t._id DESC LIMIT 1",
                params![text.trim()],
                |row| {
                    let amount = minor_to_major(row.get(0)?, row.get(1)?);
                    Ok((amount, row.get(2)?, row.get(3)?))
                },
            )
            .optional()?)
    }

    /// Copy English texts that are already known to the transactions without one.
    pub fn fill_known_english(&self) -> Result<usize> {
        let mut filled = 0;
        for text in self.descriptions_missing_en(i64::MAX)? {
            if let Some(english) = self.known_english(&text)? {
                self.set_description_en(&text, &english)?;
                filled += 1;
            }
        }
        Ok(filled)
    }
}
