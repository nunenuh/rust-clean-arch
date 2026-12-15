use crate::modules::auth::domain::SecretGenerator;
use crate::modules::auth::services::RandomSecrets;

#[test]
fn secrets_are_long_random_hex() {
    let a = RandomSecrets.generate();
    assert_eq!(a.len(), 64);
    assert!(a.chars().all(|c| c.is_ascii_hexdigit()));
    assert_ne!(a, RandomSecrets.generate());
}

#[test]
fn hash_is_sha256_hex_and_stable() {
    let h = RandomSecrets.hash("abc");
    assert_eq!(h.0, "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    assert_eq!(RandomSecrets.hash("abc"), h);
}
