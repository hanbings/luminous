pub trait Extractor<T, R> {
    fn extract(&self, data: T) -> R;
}
