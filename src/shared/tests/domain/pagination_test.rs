use crate::shared::domain::PageRequest;

#[test]
fn defaults_to_first_page_of_ten() {
    let p = PageRequest::new(None, None);
    assert_eq!((p.page, p.page_size, p.offset()), (1, 10, 0));
}

#[test]
fn clamps_invalid_values() {
    let p = PageRequest::new(Some(0), Some(1000));
    assert_eq!((p.page, p.page_size), (1, 100));
    assert_eq!(PageRequest::new(Some(1), Some(0)).page_size, 1);
}

#[test]
fn offset_skips_previous_pages() {
    assert_eq!(PageRequest::new(Some(3), Some(20)).offset(), 40);
}

#[test]
fn huge_page_is_capped_so_offset_cannot_overflow() {
    let r = PageRequest::new(Some(u64::MAX), Some(u64::MAX));
    assert_eq!(r.page, PageRequest::MAX_PAGE);
    assert_eq!(r.page_size, PageRequest::MAX_PAGE_SIZE);
    assert!(r.offset() < i64::MAX as u64);
}
