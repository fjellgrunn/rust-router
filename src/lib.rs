//! An authorization-aware GET endpoint with explicit projections for Fjell Items.
#![forbid(unsafe_code)]

use fjell_core::Reader;
use fjell_http_api::{Response, Route};
use fjell_logging::{Operation, Outcome, emit};
use fjell_types::{Error, Item, Key, Result, check, kind};
use fjell_validation::validate_result;
use serde_json::json;
/// Allowlist scalar properties and reference keys. Managed event actors and
/// populated relationship data never pass through automatically.
pub struct Endpoint<R, F> {
    route: Route,
    reader: R,
    can_read: F,
    fields: Vec<String>,
    refs: Vec<String>,
}
impl<R: Reader, F: Fn(&Key) -> bool> Endpoint<R, F> {
    pub fn new(
        route: Route,
        reader: R,
        can_read: F,
        fields: &[&str],
        refs: &[&str],
    ) -> Result<Self> {
        for s in fields.iter().chain(refs) {
            kind(s)?;
        }
        check(
            fields
                .iter()
                .all(|s| !matches!(*s, "key" | "events" | "refs" | "aggs")),
            "reserved field",
        )?;
        Ok(Self {
            route,
            reader,
            can_read,
            fields: fields.iter().map(|s| s.to_string()).collect(),
            refs: refs.iter().map(|s| s.to_string()).collect(),
        })
    }
    pub fn get(&mut self, path: &str) -> Result<Response> {
        let Ok(key) = self.route.parse(path) else {
            return Ok(Response::empty(400));
        };
        emit(Operation::Read, Outcome::Requested);
        if !(self.can_read)(&key) {
            return Ok(Response::empty(404));
        }
        let Some(item) = self.reader.get(&key)? else {
            return Ok(Response::empty(404));
        };
        validate_result(&key, Some(&item))?;
        let data = item.data();
        if !data["events"]["deleted"]["at"].is_null() {
            return Ok(Response::empty(404));
        }
        let mut out = json!({"key":key,"events":{}});
        for event in ["created", "updated", "deleted"] {
            out["events"][event] = json!({"at":data["events"][event]["at"]});
        }
        for field in &self.fields {
            let v = data.get(field).ok_or(Error::Invalid("missing field"))?;
            check(!v.is_object() && !v.is_array(), "expected a public scalar")?;
            out[field] = v.clone();
        }
        for name in &self.refs {
            if let Some(target) = item.reference(name)?
                && (self.can_read)(&target)
            {
                out["refs"][name] = json!({"key":target});
            }
        }
        Ok(Response {
            status: 200,
            body: Item::new(out)?.to_json(),
        })
    }
}
