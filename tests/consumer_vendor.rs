// ABOUTME: Pins that a consumer crate can name its own External provider by implementing Vendor.
// ABOUTME: Guards the blanket Provenance impl that replaced tagid's closed list of providers.

use pretty_assertions::assert_eq;
use tagid::id::provenance::{External, Vendor, providers};
use tagid::{Id, LabelMode, MakeLabeling, Provenance, Sourced};

#[derive(Debug)]
struct Item;
impl tagid::Label for Item {
    type Labeler = MakeLabeling<Self>;
    fn labeler() -> Self::Labeler {
        MakeLabeling::default()
    }
}

/// A provider tagid does not know about.
#[derive(Debug, Default, Clone, Copy)]
struct Beads;
impl Vendor for Beads {
    const VENDOR: &'static str = "beads";
}

type ItemId = Id<Sourced<Item, External<Beads>>, String>;

#[test]
fn consumer_vendor_is_an_external_provenance() {
    assert_eq!(<External<Beads> as Provenance>::VENDOR, Some("beads"));
    assert_eq!(<External<Beads> as Provenance>::SLUG, "ext");
    let id = ItemId::from_source("tea-1".to_string());
    assert_eq!(id.to_string(), "tea-1");
    assert!(
        id.labeled()
            .mode(LabelMode::Full)
            .to_string()
            .contains("beads")
    );
}

#[test]
fn built_in_providers_keep_their_vendor_names() {
    assert_eq!(
        <External<providers::Stripe> as Provenance>::VENDOR,
        Some("stripe")
    );
    assert_eq!(
        <External<providers::AwsS3> as Provenance>::VENDOR,
        Some("aws-s3")
    );
    assert_eq!(<External<()> as Provenance>::VENDOR, None);
}
