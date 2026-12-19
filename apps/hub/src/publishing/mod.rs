pub mod application;
mod domain;
pub(crate) mod infrastructure;

pub(crate) fn now() -> i64 {
    laravel::now().timestamp().as_second()
}
mod threads;
pub mod worker;
