fn rows() -> Vec<fjell_types::Item> {
    fjell_types::loads(include_str!("../fixtures/items.json")).unwrap()
}
use fjell_core::Reader;
use fjell_http_api::{IdType, Response, Route, Segment};
use fjell_types::{Error, Item, Key, Result};
fn route() -> Result<Route> {
    Route::new(vec![
        Segment::new("accounts", "account", IdType::Text)?,
        Segment::new("statements", "statement", IdType::Text)?,
        Segment::new("entries", "entry", IdType::Number)?,
    ])
}

use fjell_router::Endpoint;
use serde_json::json;
const PATH: &str = "/accounts/acct-7/statements/2026-11/entries/0";
struct Fixed(Option<Item>);
impl Reader for Fixed {
    fn get(&mut self, _: &Key) -> Result<Option<Item>> {
        Ok(self.0.clone())
    }
}
struct Never;
impl Reader for Never {
    fn get(&mut self, _: &Key) -> Result<Option<Item>> {
        panic!("denied path reached reader")
    }
}
#[test]
fn before_lookup_and_absence() -> Result<()> {
    let mut denied = Endpoint::new(route()?, Never, |_| false, &[], &[])?;
    assert_eq!(denied.get(PATH)?.status, 404);
    assert_eq!(denied.get("wrong")?.status, 400);
    let mut raw = rows()[2].data().clone();
    raw["events"]["deleted"] = raw["events"]["created"].clone();
    for item in [None, Some(Item::new(raw)?)] {
        let res = Endpoint::new(route()?, Fixed(item), |_| true, &[], &[])?.get(PATH)?;
        assert_eq!(res.status, 404);
        assert!(res.body.is_empty());
    }
    Ok(())
}
#[test]
fn projections_and_independent_reference_grants() -> Result<()> {
    let items = rows();
    let key = items[2].key();
    let mut raw = items[2].data().clone();
    raw["events"]["created"]["by"] = json!(items[0].key());
    raw["refs"]["merchant"]["internal"] = json!("secret");
    for allowed in [false, true] {
        let reader = Fixed(Some(Item::new(raw.clone())?));
        let result = Endpoint::new(
            route()?,
            reader,
            |k| k == key || allowed,
            &["amountMinor", "currency"],
            &["merchant"],
        )?
        .get(PATH)?;
        assert_eq!(result.status, 200);
        assert_eq!(Response::HEADERS[1].1, "private, no-store");
        let record = Item::from_json(&result.body)?;
        assert_eq!(
            record.reference("merchant")?,
            allowed.then(|| items[4].key().clone())
        );
        assert_eq!(record.data()["amountMinor"], -1250);
        for private in ["secret", "category", "by"] {
            assert!(!result.body.contains(private));
        }
    }
    Ok(())
}
#[test]
fn bad_projection_or_reader() -> Result<()> {
    assert!(Endpoint::new(route()?, Never, |_| true, &["events"], &[]).is_err());
    for (row, name) in [
        (rows()[0].clone(), "label"),
        (rows()[2].clone(), "missing"),
        (rows()[2].with_field("private", json!([1]))?, "private"),
    ] {
        let mut api = Endpoint::new(route()?, Fixed(Some(row)), |_| true, &[name], &[])?;
        assert!(matches!(api.get(PATH), Err(Error::Invalid(_))));
    }
    Ok(())
}
