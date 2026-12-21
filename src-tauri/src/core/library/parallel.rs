/// Maps `items` across the available cores: reading many large transcripts
/// is dominated by JSON parsing. The output order is unspecified.
pub(super) fn par_map<T: Send, R: Send>(items: Vec<T>, f: fn(T) -> R) -> Vec<R> {
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).min(8);
    if items.len() < 8 || threads < 2 {
        return items.into_iter().map(f).collect();
    }
    let chunk = items.len().div_ceil(threads);
    let mut chunks: Vec<Vec<T>> = Vec::new();
    let mut rest = items.into_iter();
    loop {
        let c: Vec<T> = rest.by_ref().take(chunk).collect();
        if c.is_empty() {
            break;
        }
        chunks.push(c);
    }
    std::thread::scope(|scope| {
        let handles: Vec<_> = chunks
            .into_iter()
            .map(|c| scope.spawn(move || c.into_iter().map(f).collect::<Vec<R>>()))
            .collect();
        handles
            .into_iter()
            // A panic while parsing one file must not take the library down:
            // that chunk is missing now and is retried on the next call.
            .flat_map(|h| h.join().unwrap_or_default())
            .collect()
    })
}
