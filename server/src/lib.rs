#![no_std]

#[cfg(test)]
extern crate std;

mod acceptor;
mod client;
mod config;
mod constants;
mod errors;
mod pubsub;
mod upgrade;

pub use errors::ServerError;
pub use mpclipboard_shared::Stderr;

use acceptor::Acceptor;
use constants::{EVENTS, FDS, ROOT_TASK_SIZE, TASK_SIZE, TASKS, TIMERS};
use core::mem::MaybeUninit;
use externally_driven_async_rt::LoopStorageConfig;
use mpclipboard_shared::Logger;

type Context<'a> = externally_driven_async_rt::Context<'a, !, TASK_SIZE>;
type EventLoop<'a> =
    externally_driven_async_rt::EventLoop<'a, !, TASK_SIZE, ROOT_TASK_SIZE, Result<!, ServerError>>;
type LoopStorage<'a> = externally_driven_async_rt::LoopStorage<'a, !, TASK_SIZE, ROOT_TASK_SIZE>;
type TcpListener<'a> = externally_driven_async_rt::net::TcpListener<'a>;
type TcpStream<'a> = externally_driven_async_rt::net::TcpStream<'a>;
type BorrowedReadHalf<'s, 'a> = externally_driven_async_rt::net::BorrowedReadHalf<'s, 'a>;
type BorrowedWriteHalf<'s, 'a> = externally_driven_async_rt::net::BorrowedWriteHalf<'s, 'a>;

const STORAGE_CONFIG: LoopStorageConfig = LoopStorageConfig {
    events: EVENTS,
    tasks: TASKS,
    timers: TIMERS,
    fds: FDS,
};

pub fn run() -> Result<!, ServerError> {
    Logger::init().map_err(ServerError::Logger)?;

    let (address, raw_address, token) = config::from_env()?;

    let mut acceptor = Acceptor::new(address, raw_address, token);

    let mut blob = [MaybeUninit::uninit(); LoopStorage::required_size(STORAGE_CONFIG)];
    let mut storage = LoopStorage::new(STORAGE_CONFIG, &mut blob)
        .unwrap_or_else(|err| unreachable!("blob is sized by required_size: {err}"));
    // SAFETY: `event_loop` is dropped explicitly below, before `storage`, and only the event
    // loop's tasks hold wakers, so every waker is gone before `storage` is.
    let mut event_loop = unsafe { EventLoop::new(&mut storage, |ctx| acceptor.run(ctx)) }
        .map_err(ServerError::EventLoopStart)?;

    let output = event_loop.spin();
    drop(event_loop);
    output.map_err(ServerError::EventLoop)?
}
