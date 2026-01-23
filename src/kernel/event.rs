pub trait Event<T> {
    fn get_event(&self) -> T;
}
