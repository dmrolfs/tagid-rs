// ABOUTME: Pins the fallible constructors that validate an identifier through its value type.
// ABOUTME: Shows the same rule holds for deserialize, because serde delegates to the value type.

use pretty_assertions::assert_eq;
use serde::Deserialize;
use tagid::id::provenance::{ClientProvided, External};
use tagid::{Id, Label, MakeLabeling, Sourced};

#[derive(Debug)]
struct Item;
impl Label for Item {
    type Labeler = MakeLabeling<Self>;
    fn labeler() -> Self::Labeler {
        MakeLabeling::default()
    }
}

/// A value type with a rule: trimmed, then not empty.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
struct ItemKey(String);

#[derive(Debug, PartialEq, Eq)]
struct EmptyKey;

impl std::fmt::Display for EmptyKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("item key is empty")
    }
}

impl TryFrom<String> for ItemKey {
    type Error = EmptyKey;
    fn try_from(raw: String) -> Result<Self, Self::Error> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            Err(EmptyKey)
        } else {
            Ok(Self(trimmed.to_string()))
        }
    }
}

impl TryFrom<&str> for ItemKey {
    type Error = EmptyKey;
    fn try_from(raw: &str) -> Result<Self, Self::Error> {
        Self::try_from(raw.to_string())
    }
}

type ItemId = Id<Sourced<Item, External>, ItemKey>;
type ClientItemId = Id<Sourced<Item, ClientProvided>, ItemKey>;

#[test]
fn try_from_source_rejects_what_the_value_type_rejects() {
    assert_eq!(
        ItemId::try_from_source("   ").map(|id| id.into_inner()),
        Err(EmptyKey)
    );
}

#[test]
fn try_from_source_keeps_the_value_types_sanitized_form() {
    let id = ItemId::try_from_source(" tea-6ad.2 ").expect("valid key");
    assert_eq!(id.as_ref(), &ItemKey("tea-6ad.2".to_string()));
    assert_eq!(id.label.as_str(), "Item");
}

#[test]
fn try_from_client_and_canonical_validate_the_same_way() {
    assert_eq!(
        ClientItemId::try_from_client("").map(|id| id.into_inner()),
        Err(EmptyKey)
    );
    assert_eq!(
        ItemId::try_from_canonical(String::new()).map(|id| id.into_inner()),
        Err(EmptyKey)
    );
    assert!(ClientItemId::try_from_client("a").is_ok());
}

#[test]
fn deserialize_applies_the_value_types_rule() {
    assert!(serde_json::from_str::<ItemId>("\"  \"").is_err());
    let id: ItemId = serde_json::from_str("\" tea-1 \"").expect("valid key");
    assert_eq!(id.as_ref(), &ItemKey("tea-1".to_string()));
}
