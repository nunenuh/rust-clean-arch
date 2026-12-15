use crate::http::middleware::{cors, is_valid_request_id};

#[test]
fn cors_takes_a_list_of_origins_or_nothing() {
    assert!(cors("").is_ok());
    assert!(cors("https://a.example.com, http://localhost:3000").is_ok());
}

#[test]
fn cors_refuses_wildcards_paths_and_junk() {
    for bad in ["*", "https://a.example.com/", "a.example.com", "https://a.example.com/app"] {
        assert!(cors(bad).is_err(), "{bad}");
    }
}

#[test]
fn request_ids_are_short_and_plain() {
    assert!(is_valid_request_id(b"abc-123_x.y:z"));
    assert!(is_valid_request_id(&[b'a'; 64]));
    assert!(!is_valid_request_id(&[b'a'; 65]));
    assert!(!is_valid_request_id(b""));
    assert!(!is_valid_request_id(b"a b"));
    assert!(!is_valid_request_id(b"a\nb"));
}
