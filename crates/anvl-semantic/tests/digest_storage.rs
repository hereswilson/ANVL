//! Storage changes must preserve identity, not substitute pointer identity.
use anvl_semantic::DigestDescriptor;
use std::{
    collections::{BTreeSet, HashSet},
    hash::{DefaultHasher, Hash, Hasher},
};

fn parse(domain: &str, digit: char) -> DigestDescriptor {
    DigestDescriptor::parse(
        "anvl-digest/1",
        domain,
        "sha256",
        &digit.to_string().repeat(64),
    )
    .unwrap()
}

#[test]
fn independently_parsed_identities_keep_content_contracts() {
    fn send_sync<T: Send + Sync>() {}
    send_sync::<DigestDescriptor>();
    let first = parse("definition-v2", 'a');
    let equal = parse("definition-v2", 'a');
    let later = parse("definition-v2", 'b');
    let other_domain = parse("node-v1", 'a');
    let digest = "a".repeat(64);
    assert_eq!(
        (
            first.schema(),
            first.domain(),
            first.algorithm(),
            first.digest()
        ),
        ("anvl-digest/1", "definition-v2", "sha256", digest.as_str())
    );
    assert_eq!(
        first.qualified(),
        format!("anvl-digest/1:definition-v2:sha256:{digest}")
    );
    assert_eq!(
        format!("{first:?}"),
        format!(
            "DigestDescriptor {{ schema: \"anvl-digest/1\", domain: \"definition-v2\", algorithm: \"sha256\", digest: \"{digest}\" }}"
        )
    );
    assert_eq!(first, equal);
    assert!(first < later && later < other_domain);
    assert_ne!(first, other_domain);
    let mut actual = DefaultHasher::new();
    first.hash(&mut actual);
    let mut expected = DefaultHasher::new();
    for field in ["anvl-digest/1", "definition-v2", "sha256", &digest] {
        field.hash(&mut expected);
    }
    assert_eq!(actual.finish(), expected.finish());
    let values = [first.clone(), equal, later, other_domain];
    assert_eq!(values.iter().collect::<HashSet<_>>().len(), 3);
    assert_eq!(values.iter().collect::<BTreeSet<_>>().len(), 3);
    let retained = first.clone();
    drop(first);
    assert_eq!(retained.digest(), digest);
}

#[test]
fn invalid_descriptors_are_not_admitted_by_shared_storage() {
    let valid = "a".repeat(64);
    for (schema, domain, algorithm, digest) in [
        ("anvl-digest/2", "definition-v2", "sha256", valid.as_str()),
        ("anvl-digest/1", "unknown", "sha256", &valid),
        ("anvl-digest/1", "definition-v2", "sha1", &valid),
        ("anvl-digest/1", "definition-v2", "sha256", &valid[..63]),
        ("anvl-digest/1", "definition-v2", "sha256", &"A".repeat(64)),
        ("anvl-digest/1", "definition-v2", "sha256", &"g".repeat(64)),
    ] {
        assert!(DigestDescriptor::parse(schema, domain, algorithm, digest).is_err());
    }
}
