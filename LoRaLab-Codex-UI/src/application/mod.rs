mod catalog;
mod decoder;
mod events;

pub use catalog::{bindings, change_application, change_binding, list};
pub use events::{csv, detail, ingest, page, reprocess, revisions};

use crate::web::{ApiError, Result};
use serde_json::Value;
use std::collections::HashSet;

const APPLICATIONS: &str = "/api/v1/applications";

pub fn positive(s: &str) -> Result<i64> {
    crate::history::integer(s, 1, i64::MAX)
}

struct Pagination {
    page: i64,
    limit: i64,
}

impl Default for Pagination {
    fn default() -> Self {
        Self { page: 1, limit: 50 }
    }
}
impl Pagination {
    fn parse(&mut self, key: &str, value: &str) -> Result<bool> {
        match key {
            "page" => self.page = crate::history::integer(value, 1, i64::MAX / 200)?,
            "limit" => self.limit = crate::history::integer(value, 1, 200)?,
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn offset(&self) -> i64 {
        (self.page - 1) * self.limit
    }

    fn response(&self, items: Vec<Value>, total: i64) -> Value {
        serde_json::json!({"items":items,"total":total,"page":self.page,"limit":self.limit})
    }
}

fn query_pairs(
    query: &str,
) -> impl Iterator<Item = Result<(std::borrow::Cow<'_, str>, std::borrow::Cow<'_, str>)>> {
    let mut seen = HashSet::new();
    form_urlencoded::parse(query.as_bytes()).map(move |(key, value)| {
        if !seen.insert(key.clone()) {
            return Err(ApiError::bad("Filter berulang"));
        }
        Ok((key, value))
    })
}
