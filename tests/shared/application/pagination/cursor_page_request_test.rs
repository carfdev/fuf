use fuf::shared::application::pagination::CursorPageRequest;

#[test]
fn first_page_preserves_the_requested_limit_without_a_cursor() {
    let request = CursorPageRequest::<String>::new(25, None);

    assert_eq!(request.limit(), 25);
    assert!(request.cursor().is_none());
}

#[test]
fn continuation_preserves_the_requested_limit_and_typed_cursor() {
    #[derive(Debug, PartialEq, Eq)]
    struct ListCursor {
        sequence: u64,
        id: u64,
    }

    let request = CursorPageRequest::new(
        10,
        Some(ListCursor {
            sequence: 91,
            id: 7,
        }),
    );

    assert_eq!(request.limit(), 10);
    assert_eq!(
        request.cursor(),
        Some(&ListCursor {
            sequence: 91,
            id: 7
        })
    );
}
