/// The requested limit and optional continuation cursor for a list query.
/// Each query is responsible for validating its own limits and cursor.
pub struct CursorPageRequest<C> {
    limit: usize,
    cursor: Option<C>,
}

impl<C> CursorPageRequest<C> {
    pub fn new(limit: usize, cursor: Option<C>) -> Self {
        Self { limit, cursor }
    }

    pub fn limit(&self) -> usize {
        self.limit
    }

    pub fn cursor(&self) -> Option<&C> {
        self.cursor.as_ref()
    }
}
