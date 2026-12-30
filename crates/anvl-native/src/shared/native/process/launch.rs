//! Windows native runs. The trusted launcher may start before the
//! linker returns, but cannot connect or create a profile until released.
use super::*;
use std::sync::mpsc;

pub(super) struct Pending {
    gate: Option<mpsc::Sender<()>>,
    task: Option<thread::JoinHandle<Result<Worker, NativeError>>>,
}

impl Pending {
    pub(super) fn start(
        directory: &Directory,
        executable: &Path,
        contract: [u8; 32],
    ) -> Result<Self, NativeError> {
        let (gate, release) = mpsc::channel();
        let dir = directory.0.clone();
        let exe = executable.to_owned();
        let task = thread::Builder::new()
            .spawn(move || Worker::launch_inner(&dir, &exe, contract, false, Some(release)))
            .map_err(io_error)?;
        Ok(Self {
            gate: Some(gate),
            task: Some(task),
        })
    }

    pub(super) fn finish(mut self) -> Result<Worker, NativeError> {
        // A disconnected receiver has a more specific spawn/timeout error.
        let _ = self.gate.take().unwrap().send(());
        self.task
            .take()
            .unwrap()
            .join()
            .map_err(|_| NativeError::Protocol("launcher thread"))?
    }
}

impl Drop for Pending {
    fn drop(&mut self) {
        drop(self.gate.take());
        if let Some(task) = self.task.take() {
            // Cancellation reaps the unreleased launcher before staging drops.
            let _ = task.join();
        }
    }
}

pub(super) fn release(
    gate: mpsc::Receiver<()>,
    deadline: Instant,
    child: &mut Running,
    cleanup: &mut ProfileCleanup,
) -> Result<(), NativeError> {
    let remaining = deadline.saturating_duration_since(Instant::now());
    gate.recv_timeout(remaining).map_err(|error| match error {
        mpsc::RecvTimeoutError::Disconnected => NativeError::Protocol("link cancelled"),
        mpsc::RecvTimeoutError::Timeout => NativeError::Protocol("native time limit"),
    })?;
    let mut pipe = child
        .0
        .stdin
        .take()
        .ok_or(NativeError::Protocol("launcher gate"))?;
    if Instant::now() >= deadline {
        return Err(NativeError::Protocol("native time limit"));
    }
    cleanup.completed = false;
    pipe.write_all(b"G").map_err(io_error)
}

impl Artifact<'_> {
    /// Return the ordinary execution and the portion of its child wall
    /// already counted in link time. Report successful links before execution.
    pub fn link_and_execute_ordinary(
        &self,
        workers: NonZeroUsize,
        input: &MachineInput,
        report: impl FnOnce(&LinkedProgram<'_>),
    ) -> Result<(Execution, Duration), NativeError> {
        self.link_and_execute_gated(workers, input, report, true)
    }

    pub(in crate::shared::native) fn link_and_execute_verified(
        &self,
        workers: NonZeroUsize,
        input: &MachineInput,
        report: impl FnOnce(&LinkedProgram<'_>),
    ) -> Result<(Execution, Duration), NativeError> {
        self.link_and_execute_gated(workers, input, report, false)
    }

    fn link_and_execute_gated(
        &self,
        workers: NonZeroUsize,
        input: &MachineInput,
        report: impl FnOnce(&LinkedProgram<'_>),
        ordinary: bool,
    ) -> Result<(Execution, Duration), NativeError> {
        let (linked, pending, finished) =
            self.link_prepared(workers, self.dev_runtime()?, false, |dir, exe| {
                Pending::start(dir, exe, self.contract)
            })?;
        report(&linked);
        let mut overlap = Duration::ZERO;
        // Both paths validate input before releasing the gate or surfacing launch errors.
        let launch = || {
            let worker = pending?.finish()?;
            overlap = finished
                .saturating_duration_since(worker.started)
                .min(linked.link_time);
            Ok(worker)
        };
        let execution = if ordinary {
            linked.run_ordinary(input, launch)
        } else {
            linked.execute_worker(input, launch)
        }?;
        Ok((execution, overlap))
    }
}
