#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::sync::{
    Arc, Condvar, Mutex,
    atomic::{AtomicU8, Ordering},
};

pub const PROFILE: &str = "anvl-restricted-host/0.1";
pub const AUDIENCE: &str = "anvl-host-worker/0.1";
pub const ISSUER: &str = "anvl-trusted-local-supervisor/0.1";
pub const SCOPE: &str = "canonical-u8-identity";
pub const POLICY: &str = "anvl-complete-mediation-no-retry/0.1";
pub const MAX_FUEL: u64 = 1_000_000;
pub const MAX_REQUESTS: usize = 128;
pub const MAX_TRACE_BYTES: usize = 16_384;

fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._:-".contains(&byte))
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EngineKind {
    Wasmtime,
    Wasmi,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Grant {
    pub schema: String,
    pub id: String,
    pub issuer: String,
    pub subject_sha256: String,
    pub audience: String,
    pub resource: String,
    pub action: String,
    pub scope: String,
    pub policy: String,
    pub not_before: u64,
    pub not_after: u64,
    pub lineage: String,
    pub generation: u64,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Revocation {
    pub lineage: String,
    pub through_generation: u64,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Failure {
    LanguagePanic,
    CapabilityDenied,
    CapabilityRevoked,
    Cancelled,
    DeadlineExceeded,
    FuelExhausted,
    GuestTrap,
    ResourceExhausted,
    WorkerCrash,
    ProtocolViolation,
}

impl std::fmt::Display for Failure {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{self:?}")
    }
}

impl std::error::Error for Failure {}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Execution {
    pub encoded: i64,
    pub inout: Vec<i64>,
    pub trace: Vec<u8>,
    pub fuel_consumed: u64,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Invocation {
    pub id: String,
    pub module: Vec<u8>,
    pub arguments: Vec<i64>,
    pub inout_offset: u32,
    pub inout_count: usize,
    pub now: u64,
    pub grant: Grant,
    pub revocations: Vec<Revocation>,
}

type EffectSink = Arc<dyn Fn(u64, u8) -> Result<(), Failure> + Send + Sync>;

#[derive(Clone)]
pub struct Control {
    state: Arc<AtomicU8>,
    trace: Arc<Mutex<Vec<u8>>>,
    acknowledgement: Arc<(Mutex<u64>, Condvar)>,
    effect_sink: Option<EffectSink>,
}

impl std::fmt::Debug for Control {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Control")
            .field("state", &self.state.load(Ordering::SeqCst))
            .field("trace", &self.trace())
            .finish()
    }
}

impl Default for Control {
    fn default() -> Self {
        Self {
            state: Arc::new(AtomicU8::new(0)),
            trace: Arc::new(Mutex::new(Vec::new())),
            acknowledgement: Arc::new((Mutex::new(u64::MAX), Condvar::new())),
            effect_sink: None,
        }
    }
}

impl Control {
    #[doc(hidden)]
    pub fn supervised(
        effect_sink: impl Fn(u64, u8) -> Result<(), Failure> + Send + Sync + 'static,
    ) -> Self {
        Self {
            state: Arc::new(AtomicU8::new(0)),
            trace: Arc::new(Mutex::new(Vec::new())),
            acknowledgement: Arc::new((Mutex::new(0), Condvar::new())),
            effect_sink: Some(Arc::new(effect_sink)),
        }
    }
    pub fn revoke(&self) {
        self.stop(1);
    }
    pub fn cancel(&self) {
        self.stop(2);
    }
    #[doc(hidden)]
    pub fn revoke_at(&self, sequence: u64) -> Result<(), Failure> {
        self.transition_at(sequence, 1)
    }
    #[doc(hidden)]
    pub fn cancel_at(&self, sequence: u64) -> Result<(), Failure> {
        self.transition_at(sequence, 2)
    }
    #[doc(hidden)]
    pub fn protocol_violation(&self) {
        self.stop(3);
    }
    fn stop(&self, state: u8) {
        // Serialize with effect commitment and the predicate/wait gap.
        let _trace = self.trace.lock().unwrap_or_else(|error| error.into_inner());
        let _acknowledgement = self
            .acknowledgement
            .0
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let _ = self
            .state
            .compare_exchange(0, state, Ordering::SeqCst, Ordering::SeqCst);
        self.acknowledgement.1.notify_all();
    }
    #[doc(hidden)]
    pub fn acknowledge(&self, sequence: u64) -> Result<(), Failure> {
        let trace = self.trace.lock().map_err(|_| Failure::WorkerCrash)?;
        let (lock, wake) = &*self.acknowledgement;
        let mut current = lock.lock().map_err(|_| Failure::WorkerCrash)?;
        if sequence != trace.len() as u64
            || sequence != current.checked_add(1).ok_or(Failure::ProtocolViolation)?
        {
            return Err(Failure::ProtocolViolation);
        }
        *current = sequence;
        wake.notify_all();
        Ok(())
    }
    fn transition_at(&self, sequence: u64, state: u8) -> Result<(), Failure> {
        let trace = self.trace.lock().map_err(|_| Failure::WorkerCrash)?;
        let observed = trace.len() as u64;
        let (lock, wake) = &*self.acknowledgement;
        let current = lock.lock().map_err(|_| Failure::WorkerCrash)?;
        if sequence != observed
            || sequence < *current
            || sequence > current.checked_add(1).ok_or(Failure::ProtocolViolation)?
        {
            return Err(Failure::ProtocolViolation);
        }
        self.state
            .compare_exchange(0, state, Ordering::SeqCst, Ordering::SeqCst)
            .map_err(|_| Failure::ProtocolViolation)?;
        drop(current);
        wake.notify_all();
        Ok(())
    }
    pub fn trace(&self) -> Vec<u8> {
        self.trace.lock().expect("trace lock").clone()
    }
    fn check(&self) -> Result<(), Failure> {
        match self.state.load(Ordering::SeqCst) {
            0 => Ok(()),
            1 => Err(Failure::CapabilityRevoked),
            2 => Err(Failure::Cancelled),
            _ => Err(Failure::ProtocolViolation),
        }
    }
    fn echo(&self, value: i32) -> Result<i32, Failure> {
        self.check()?;
        if !(0..=255).contains(&value) {
            return Err(Failure::ProtocolViolation);
        }
        let mut trace = self.trace.lock().map_err(|_| Failure::WorkerCrash)?;
        if trace.len() >= MAX_REQUESTS || trace.len() + 1 > MAX_TRACE_BYTES {
            return Err(Failure::ResourceExhausted);
        }
        self.check()?;
        trace.push(value as u8);
        let sequence = trace.len() as u64;
        drop(trace);
        if let Some(sink) = &self.effect_sink {
            sink(sequence, value as u8)?;
            let (lock, wake) = &*self.acknowledgement;
            let mut acknowledged = lock.lock().map_err(|_| Failure::WorkerCrash)?;
            while *acknowledged < sequence && self.state.load(Ordering::SeqCst) == 0 {
                acknowledged = wake.wait(acknowledged).map_err(|_| Failure::WorkerCrash)?;
            }
            self.check()?;
        }
        Ok(value)
    }
}

pub fn module_sha256(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut encoded = String::with_capacity(71);
    encoded.push_str("sha256:");
    for byte in digest {
        encoded.push_str(&format!("{byte:02x}"));
    }
    encoded
}

pub fn authorize(invocation: &Invocation) -> Result<(), Failure> {
    let grant = &invocation.grant;
    if grant.schema != "anvl-capability-grant/0.1"
        || !valid_id(&grant.id)
        || grant.issuer != ISSUER
        || grant.subject_sha256 != module_sha256(&invocation.module)
        || grant.audience != AUDIENCE
        || grant.resource != anvl_wasm::TRACE_CAPABILITY
        || grant.action != anvl_wasm::TRACE_OPERATION
        || grant.scope != SCOPE
        || grant.policy != POLICY
        || grant.generation == 0
        || grant.not_after < grant.not_before
        || invocation.now < grant.not_before
        || invocation.now > grant.not_after
        || !valid_id(&grant.lineage)
    {
        return Err(Failure::CapabilityDenied);
    }
    if invocation
        .revocations
        .iter()
        .any(|item| item.lineage == grant.lineage && item.through_generation >= grant.generation)
    {
        return Err(Failure::CapabilityRevoked);
    }
    Ok(())
}

pub fn preflight(invocation: &Invocation) -> Result<(), Failure> {
    if invocation.arguments.len() > 128
        || invocation.inout_count > 128
        || invocation.revocations.len() > 128
    {
        return Err(Failure::ResourceExhausted);
    }
    let inout_end = (invocation.inout_offset as usize)
        .checked_add(
            invocation
                .inout_count
                .checked_mul(8)
                .ok_or(Failure::ProtocolViolation)?,
        )
        .ok_or(Failure::ProtocolViolation)?;
    if !valid_id(&invocation.id)
        || !invocation.inout_offset.is_multiple_of(8)
        || inout_end > 65_536
        || invocation
            .revocations
            .iter()
            .any(|item| !valid_id(&item.lineage) || item.through_generation == 0)
    {
        return Err(Failure::ProtocolViolation);
    }
    anvl_wasm::admit_restricted_host_core(&invocation.module)
        .map_err(|_| Failure::ProtocolViolation)?;
    authorize(invocation)
}

/// Executes an already-admitted, capability-free M2 portable Core subject.
/// This is intentionally narrower than the restricted host protocol: it has
/// no imports, arguments, mutable host state, or authority-bearing effects.
pub fn execute_portable_core(engine: EngineKind, module: &[u8]) -> Result<i64, Failure> {
    anvl_wasm::validate(module).map_err(|_| Failure::ProtocolViolation)?;
    match engine {
        EngineKind::Wasmtime => engines::wasmtime_portable_core(module),
        EngineKind::Wasmi => engines::wasmi_portable_core(module),
    }
}

#[doc(hidden)]
pub fn execute_worker(
    engine: EngineKind,
    invocation: &Invocation,
    control: Control,
) -> Result<Execution, Failure> {
    preflight(invocation)?;
    control.check()?;
    match engine {
        EngineKind::Wasmtime => engines::wasmtime(invocation, control),
        EngineKind::Wasmi => engines::wasmi(invocation, control),
    }
}

mod engines;

pub mod log_stream;

#[cfg(test)]
mod control_tests {
    use super::*;
    use std::{sync::mpsc, thread, time::Duration};

    #[test]
    fn acknowledgements_cannot_preapprove_unobserved_effects() {
        let (effects, observed) = mpsc::channel();
        let control = Control::supervised(move |sequence, value| {
            effects.send((sequence, value)).unwrap();
            Ok(())
        });
        assert_eq!(control.acknowledge(1), Err(Failure::ProtocolViolation));
        let worker_control = control.clone();
        let worker = thread::spawn(move || [worker_control.echo(42), worker_control.echo(7)]);
        for (sequence, value) in [(1, 42), (2, 7)] {
            assert_eq!(
                observed.recv_timeout(Duration::from_secs(1)).unwrap(),
                (sequence, value)
            );
            assert_eq!(
                control.acknowledge(sequence - 1),
                Err(Failure::ProtocolViolation)
            );
            assert_eq!(
                control.acknowledge(sequence + 1),
                Err(Failure::ProtocolViolation)
            );
            control.acknowledge(sequence).unwrap();
        }
        assert_eq!(worker.join().unwrap(), [Ok(42), Ok(7)]);
        assert_eq!(control.trace(), [42, 7]);
    }

    #[test]
    fn terminal_transitions_share_effect_and_acknowledgement_mutexes() {
        for (stop, expected) in [
            (Control::revoke as fn(&Control), Failure::CapabilityRevoked),
            (Control::cancel, Failure::Cancelled),
            (Control::protocol_violation, Failure::ProtocolViolation),
            (
                |control| control.revoke_at(0).unwrap(),
                Failure::CapabilityRevoked,
            ),
            (|control| control.cancel_at(0).unwrap(), Failure::Cancelled),
        ] {
            for mutex in ["effect", "acknowledgement"] {
                let control = Control::supervised(|_, _| Ok(()));
                let effect_guard = (mutex == "effect").then(|| control.trace.lock().unwrap());
                let acknowledgement_guard =
                    (mutex == "acknowledgement").then(|| control.acknowledgement.0.lock().unwrap());
                assert_eq!(control.check(), Ok(()));
                let (started, ready) = mpsc::channel();
                let (finished, done) = mpsc::channel();
                let worker_control = control.clone();
                let worker = thread::spawn(move || {
                    started.send(()).unwrap();
                    stop(&worker_control);
                    finished.send(()).unwrap();
                });
                ready.recv_timeout(Duration::from_secs(1)).unwrap();
                let completed_before_release =
                    done.recv_timeout(Duration::from_millis(100)).is_ok();
                drop(acknowledgement_guard);
                drop(effect_guard);
                worker.join().unwrap();
                assert!(
                    !completed_before_release,
                    "terminal state changed inside the {mutex} critical section"
                );
                assert_eq!(control.check(), Err(expected));
                control.cancel();
                control.revoke();
                control.protocol_violation();
                assert_eq!(control.check(), Err(expected));
            }
        }
    }

    #[test]
    fn terminal_controls_release_a_real_pending_effect_wait() {
        for (stop, expected) in [
            (Control::revoke as fn(&Control), Failure::CapabilityRevoked),
            (Control::cancel, Failure::Cancelled),
            (Control::protocol_violation, Failure::ProtocolViolation),
        ] {
            let (effects, observed) = mpsc::channel();
            let (finished, done) = mpsc::channel();
            let control = Control::supervised(move |sequence, value| {
                effects.send((sequence, value)).unwrap();
                Ok(())
            });
            let worker_control = control.clone();
            let worker = thread::spawn(move || finished.send(worker_control.echo(42)).unwrap());
            assert_eq!(
                observed.recv_timeout(Duration::from_secs(1)).unwrap(),
                (1, 42)
            );
            stop(&control);
            let result = done.recv_timeout(Duration::from_secs(1));
            if result.is_err() {
                control.acknowledge(1).unwrap(); // release a missed notification before failing
            }
            worker.join().unwrap();
            assert_eq!(result.unwrap(), Err(expected));
            assert_eq!(control.trace(), [42]);
            assert_eq!(control.echo(7), Err(expected));
            assert_eq!(control.trace(), [42]);
        }
    }
}
