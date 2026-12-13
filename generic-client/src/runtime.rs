use crate::{
    Connectivity,
    config::Config,
    connection::Connection,
    constants::{FREEZE_TIME, ROOT_TASK_SIZE, STORAGE_CONFIG, TASK_SIZE},
    loop_state::{LoopEvent, LoopState},
    outbox::Outbox,
};
use alloc::{boxed::Box, sync::Arc};
use core::{
    mem::{ManuallyDrop, MaybeUninit},
    ptr::NonNull,
    sync::atomic::{AtomicBool, Ordering},
    task::Poll,
};
use externally_driven_async_rt::EventLoopError;
use mpclipboard_shared::Message;
use rustix::{
    fd::{AsFd, BorrowedFd},
    io::Errno,
};
use rustls::ClientConfig;

/// cbindgen:ignore
pub(crate) type Context<'a> = externally_driven_async_rt::Context<'a, LoopEvent, TASK_SIZE>;
/// cbindgen:ignore
type EventLoop =
    externally_driven_async_rt::EventLoop<'static, LoopEvent, TASK_SIZE, ROOT_TASK_SIZE, !>;
/// cbindgen:ignore
type LoopStorage =
    externally_driven_async_rt::LoopStorage<'static, LoopEvent, TASK_SIZE, ROOT_TASK_SIZE>;
/// cbindgen:ignore
pub(crate) type TcpStream = externally_driven_async_rt::net::TcpStream<'static>;
/// cbindgen:ignore
pub(crate) type UdpSocket = externally_driven_async_rt::net::UdpSocket<'static>;
/// cbindgen:ignore
pub(crate) type BorrowedReadHalf<'s> =
    externally_driven_async_rt::net::BorrowedReadHalf<'s, 'static>;
/// cbindgen:ignore
pub(crate) type BorrowedWriteHalf<'s> =
    externally_driven_async_rt::net::BorrowedWriteHalf<'s, 'static>;

static CREATED: AtomicBool = AtomicBool::new(false);

pub(crate) struct Runtime {
    event_loop: ManuallyDrop<EventLoop>,
    data: NonNull<Data>,
    storage: NonNull<LoopStorage>,
    blob: NonNull<[MaybeUninit<u8>]>,
}

impl Runtime {
    pub(crate) fn new(config: Config, tls_config: Arc<ClientConfig>) -> Result<Self, RuntimeError> {
        if CREATED.swap(true, Ordering::Relaxed) {
            return Err(RuntimeError::AlreadyCreated);
        }

        let blob = NonNull::from(Box::leak(Box::new_uninit_slice(
            LoopStorage::required_size(STORAGE_CONFIG),
        )));
        // SAFETY: `blob` is a leaked heap allocation, freed only after the storage (the only
        // holder of this reference) is dropped.
        let storage = LoopStorage::new(STORAGE_CONFIG, unsafe { &mut *blob.as_ptr() })
            .unwrap_or_else(|err| unreachable!("blob is sized by required_size: {err}"));
        let storage = NonNull::from(Box::leak(Box::new(storage)));
        let (data, outbox, config, tls_config) = Data::new(config, tls_config);

        // SAFETY: `storage` is a leaked heap allocation, freed only after the event loop (the only
        // holder of this reference) is dropped, which also drops every waker it handed out.
        // The event loop is never leaked: `Runtime` drops it either here or in `Drop`.
        let result = unsafe {
            EventLoop::new(&mut *storage.as_ptr(), |ctx| {
                Self::main(ctx, config, tls_config, outbox)
            })
        };

        match result {
            Ok(event_loop) => Ok(Self {
                event_loop: ManuallyDrop::new(event_loop),
                data,
                storage,
                blob,
            }),
            Err(err) => {
                // SAFETY: the event loop that borrowed `data` and `storage` is already gone, and
                // `storage` that borrowed `blob` is freed before it.
                unsafe {
                    drop(Box::from_raw(data.as_ptr()));
                    drop(Box::from_raw(storage.as_ptr()));
                    drop(Box::from_raw(blob.as_ptr()));
                }
                Err(RuntimeError::Start(err))
            }
        }
    }

    async fn main(
        ctx: Context<'static>,
        config: &'static Config,
        tls_config: &'static Arc<ClientConfig>,
        outbox: &'static Outbox,
    ) -> ! {
        let connection = Connection::new(ctx, config, tls_config, outbox);

        loop {
            if let Err(event) = ctx.dispatch(LoopEvent::Connectivity(Connectivity::Connecting)) {
                log::warn!("events queue is full, dropping {event:?}");
            }

            let Err(err) = connection.run().await;
            log::error!("{err}");

            if let Err(event) = ctx.dispatch(LoopEvent::Connectivity(Connectivity::Disconnected)) {
                log::warn!("events queue is full, dropping {event:?}");
            }
            ctx.sleep(FREEZE_TIME)
                .await
                .unwrap_or_else(|err| unreachable!("too many timers: {err:?}"));
        }
    }

    pub(crate) fn drain(
        &mut self,
    ) -> Result<(Option<Connectivity>, Option<Message>), RuntimeError> {
        let Poll::Pending = self
            .event_loop
            .drain_events_without_blocking()
            .map_err(RuntimeError::Drain)?;
        let mut state = LoopState::new();
        for event in self.event_loop.events() {
            state.apply(event);
        }
        Ok(state.take_updates())
    }

    pub(crate) fn push(&self, message: Message) -> Result<(), RuntimeError> {
        // SAFETY: see `Runtime::new`, the outbox is only ever borrowed immutably.
        let outbox = unsafe { &(*self.data.as_ptr()).outbox };
        outbox.put(message);
        self.event_loop.notify().map_err(RuntimeError::Notify)
    }
}

impl Drop for Runtime {
    fn drop(&mut self) {
        // SAFETY: the event loop is dropped exactly once, before the `data` and `storage` it
        // borrows, which are freed exactly once, and `storage` is freed before the `blob` it
        // borrows.
        unsafe {
            ManuallyDrop::drop(&mut self.event_loop);
            drop(Box::from_raw(self.data.as_ptr()));
            drop(Box::from_raw(self.storage.as_ptr()));
            drop(Box::from_raw(self.blob.as_ptr()));
        }
    }
}

impl AsFd for Runtime {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.event_loop.as_fd()
    }
}

struct Data {
    outbox: Outbox,
    config: Config,
    tls_config: Arc<ClientConfig>,
}

impl Data {
    fn new(
        config: Config,
        tls_config: Arc<ClientConfig>,
    ) -> (
        NonNull<Self>,
        &'static Outbox,
        &'static Config,
        &'static Arc<ClientConfig>,
    ) {
        let data = NonNull::from(Box::leak(Box::new(Self {
            outbox: Outbox::default(),
            config,
            tls_config,
        })));

        // SAFETY: `data` is a leaked heap allocation, so it lives until it's freed through the
        // returned pointer, which `Runtime` does only in `Drop`, after the event loop (the only
        // holder of these references) is dropped. The references point to disjoint fields, and
        // `Runtime` never creates a reference to the whole `Data`.
        unsafe {
            let ptr = data.as_ptr();
            (data, &(*ptr).outbox, &(*ptr).config, &(*ptr).tls_config)
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum RuntimeError {
    #[error("MPClipboard can be created only once per process")]
    AlreadyCreated,
    #[error("failed to start event loop: {0}")]
    Start(EventLoopError),
    #[error("failed to drain event loop: {0}")]
    Drain(EventLoopError),
    #[error("failed to notify event loop: {0}")]
    Notify(Errno),
}
