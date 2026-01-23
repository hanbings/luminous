pub trait MemoryIndexable<T, R, SR> {
    fn index(&self, query: T) -> Vec<R>;
    fn status(&self) -> SR;
}
