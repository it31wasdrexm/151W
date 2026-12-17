//! Фоновые потоки. По умолчанию tokio создаёт их по числу ядер, а приложению
//! хватает одного: он ждёт сеть. Обложки и файлы идут в отдельные временные потоки.

use std::time::Duration;

use tokio::runtime::{Builder, Runtime};

const WORKERS: usize = 1;
const MAX_BLOCKING: usize = 4;
const IDLE_THREAD_LIFE: Duration = Duration::from_secs(3);

pub struct SmallRuntime(Runtime);

impl iced::Executor for SmallRuntime {
    fn new() -> std::io::Result<Self> {
        Builder::new_multi_thread()
            .worker_threads(WORKERS)
            .max_blocking_threads(MAX_BLOCKING)
            .thread_keep_alive(IDLE_THREAD_LIFE)
            .enable_all()
            .build()
            .map(SmallRuntime)
    }

    fn spawn(&self, future: impl Future<Output = ()> + Send + 'static) {
        drop(self.0.spawn(future));
    }

    fn block_on<T>(&self, future: impl Future<Output = T>) -> T {
        self.0.block_on(future)
    }

    fn enter<R>(&self, work: impl FnOnce() -> R) -> R {
        let _guard = self.0.enter();
        work()
    }
}
