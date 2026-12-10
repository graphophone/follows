pub mod comments;
pub mod follows;

fn get_page_last_id(items_count: usize, limit: i64, last_id: Option<i64>) -> Option<i64> {
    last_id.filter(|_| items_count as i64 >= limit)
}
