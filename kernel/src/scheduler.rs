pub trait Scheduler<T, R> {
    fn scheduler(&self, fact: T) -> R;
}
