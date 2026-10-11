//! B5 isolated cache comparison. No ANVL feature or weak-memory proof.
#![deny(unsafe_code)]
#![allow(dead_code)]
#[allow(unsafe_code)]
#[path = "../../crates/anvl-elaborate/examples/support/admission_alloc.rs"]
mod allocation;
#[global_allocator]
static ALLOCATOR: allocation::CountedSystem = allocation::CountedSystem;
use std::sync::{Arc, Mutex, Barrier, mpsc::{self, SyncSender}, atomic::{AtomicU64, Ordering::SeqCst}};
use std::thread::{self, JoinHandle};
use std::time::Instant;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Cell { value: u64, version: u64 }
#[derive(Clone, Copy, Debug)]
struct Op { key: usize, add: Option<u64> }
fn read(key: usize) -> Op { Op { key, add: None } }
fn add(key: usize, delta: u64) -> Op { Op { key, add: Some(delta) } }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reply { Value(Cell), Overflow, Incomplete }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode { Locked, Snapshot, Owner, Checked }
const MODES: [Mode;4] = [Mode::Locked,Mode::Snapshot,Mode::Owner,Mode::Checked];

fn candidate_step(cell: &mut Cell, op: Op) -> Reply {
    if let Some(delta)=op.add {
        let Some(value)=cell.value.checked_add(delta) else { return Reply::Overflow; };
        let Some(version)=cell.version.checked_add(1) else { return Reply::Overflow; };
        *cell=Cell{value,version};
    }
    Reply::Value(*cell)
}
enum Request { Call(Op, SyncSender<Reply>), Stop }
enum Access {
    Locked(Mutex<Vec<Cell>>),
    Snapshot(Mutex<Arc<Vec<Cell>>>),
    Owner(SyncSender<Request>),
    Checked(Mutex<Vec<Cell>>),
}
struct Cache { access: Access, owner: Option<JoinHandle<()>>, retries: AtomicU64 }
impl Cache {
    fn new(mode: Mode, keys: usize, initial: Cell) -> Self {
        assert!((1..=256).contains(&keys));
        let values = vec![initial; keys];
        let mut owner=None;
        let access=match mode {
            Mode::Locked=>Access::Locked(Mutex::new(values)),
            Mode::Snapshot=>Access::Snapshot(Mutex::new(Arc::new(values))),
            Mode::Checked=>Access::Checked(Mutex::new(values)),
            Mode::Owner=>{
                let (tx,rx)=mpsc::sync_channel(2);
                owner=Some(thread::spawn(move|| {
                    let mut values=values;
                    while let Ok(request)=rx.recv() {
                        match request {
                            Request::Call(op,reply)=>{
                                let outcome=candidate_step(&mut values[op.key],op);
                                reply.send(outcome).unwrap();
                            }
                            Request::Stop=>break,
                        }
                    }
                }));
                Access::Owner(tx)
            }
        };
        Self { access, owner, retries: AtomicU64::new(0) }
    }
    fn call(&self, op: Op) -> Reply {
        match &self.access {
            Access::Locked(values)=>{
                let mut values=values.lock().unwrap();
                if cfg!(stale_reply) && op.add.is_none() { return Reply::Value(Cell::default()); }
                candidate_step(&mut values[op.key],op)
            }
            Access::Snapshot(values)=>{
                if op.add.is_none() { return Reply::Value(self.snapshot()[op.key]); }
                let mut published=values.lock().unwrap();
                let mut next=(**published).clone();
                let answer=candidate_step(&mut next[op.key],op);
                if matches!(answer,Reply::Value(_)) && !cfg!(drop_publication) {
                    *published=Arc::new(next);
                }
                answer
            }
            Access::Owner(sender)=>{
                let (tx,rx)=mpsc::sync_channel(0);
                sender.send(Request::Call(op,tx)).unwrap();
                rx.recv().unwrap() // Only the post-operation reply is success.
            }
            Access::Checked(values)=>{
                for _ in 0..128 {
                    let stamp=values.lock().unwrap()[op.key];
                    if op.add.is_none() { return Reply::Value(stamp); }
                    let mut next=stamp;
                    let answer=candidate_step(&mut next,op);
                    let mut current=values.lock().unwrap();
                    if current[op.key]==stamp {
                        current[op.key]=next;
                        return answer;
                    }
                    self.retries.fetch_add(1,SeqCst);
                }
                Reply::Incomplete
            }
        }
    }
    fn snapshot(&self) -> Arc<Vec<Cell>> {
        let Access::Snapshot(current) = &self.access else { panic!("not snapshot") };
        Arc::clone(&current.lock().unwrap())
    }
}
impl Drop for Cache {
    fn drop(&mut self) {
        if let Access::Owner(sender) = &self.access {
            sender.send(Request::Stop).unwrap();
        }
        if let Some(owner) = self.owner.take() { owner.join().unwrap(); }
    }
}
#[derive(Clone, Copy, Debug)]
struct Event { start: u64, end: Option<u64>, op: Op, reply: Reply }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Verdict { Valid, Invalid, Unsupported }
fn verify(events: &[Event], initial: &[Cell]) -> Verdict {
    if events.len()>8 || initial.len()>256
        || events.iter().any(|e|e.end.is_none() || e.reply==Reply::Incomplete) {
        return Verdict::Unsupported;
    }
    let mut ticks=std::collections::BTreeSet::new();
    for e in events {
        if e.op.key>=initial.len() || e.start>=e.end.unwrap()
            || !ticks.insert(e.start) || !ticks.insert(e.end.unwrap()) {
            return Verdict::Invalid;
        }
    }
    fn search(events:&[Event], values:&[Cell], done:u16, visits:&mut usize)->Result<bool,()> {
        if *visits==100_000 { return Err(()); }
        *visits+=1;
        if done.count_ones() as usize==events.len() { return Ok(true); }
        for (i,e) in events.iter().enumerate() {
            if done & (1<<i)!=0 { continue; }
            if !cfg!(oracle_ignores_time) && events.iter().enumerate().any(|(j,p)|
                done & (1<<j)==0 && p.end.unwrap()<e.start) { continue; }
            // Independent specification: wider arithmetic, no candidate_step.
            let prior=values[e.op.key];
            let expected=match e.op.add {
                None=>Reply::Value(prior),
                Some(delta)=>{
                    let value=prior.value as u128+delta as u128;
                    let version=prior.version as u128+1;
                    if value>u64::MAX as u128 || version>u64::MAX as u128 {
                        Reply::Overflow
                    } else { Reply::Value(Cell{value:value as u64,version:version as u64}) }
                }
            };
            if expected!=e.reply { continue; }
            let mut next=values.to_vec();
            if let Reply::Value(cell)=expected { next[e.op.key]=cell; }
            if search(events,&next,done | (1<<i),visits)? { return Ok(true); }
        }
        Ok(false)
    }
    match search(events,initial,0,&mut 0) {
        Ok(true)=>Verdict::Valid, Ok(false)=>Verdict::Invalid, Err(())=>Verdict::Unsupported
    }
}
fn event(start:u64, end:u64, op:Op, value:u64, version:u64) -> Event {
    Event { start, end:Some(end), op, reply:Reply::Value(Cell{value,version}) }
}
fn history(mode: Mode, hint: usize) -> Vec<Event> {
    let cache=Arc::new(Cache::new(mode,1,Cell::default()));
    let gate=Arc::new(Barrier::new(3));
    let clock=Arc::new(AtomicU64::new(1));
    let mut workers=Vec::new();
    for id in 0..3 {
        let (cache,gate,clock)=(cache.clone(),gate.clone(),clock.clone());
        workers.push(thread::spawn(move || {
            gate.wait();
            let mut events=Vec::with_capacity(2);
            for op in [add(0,id+1),read(0)] {
                let start=clock.fetch_add(1,SeqCst);
                if (hint+id as usize)%3==0 { thread::yield_now(); }
                let reply=cache.call(op);
                let end=clock.fetch_add(1,SeqCst);
                events.push(Event{start,end:Some(end),op,reply});
            }
            events
        }));
    }
    let events=workers.into_iter().flat_map(|t|t.join().unwrap()).collect::<Vec<_>>();
    assert_eq!(cache.call(read(0)),Reply::Value(Cell{value:6,version:3}),"{mode:?}/{hint}/final");
    events
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn history_oracle_literals() {
        let zero=[Cell::default()];
        let cases = [
            ("empty",vec![],Verdict::Valid),
            ("sequential",vec![event(1,2,add(0,3),3,1),event(3,4,read(0),3,1)],Verdict::Valid),
            ("overlap-adds",vec![event(1,4,add(0,2),2,1),event(2,3,add(0,3),5,2)],Verdict::Valid),
            ("overlap-old-read",vec![event(1,4,add(0,3),3,1),event(2,3,read(0),0,0)],Verdict::Valid),
            ("stale-after-write",vec![event(1,2,add(0,3),3,1),event(3,4,read(0),0,0)],Verdict::Invalid),
            ("torn",vec![event(1,2,add(0,3),3,0)],Verdict::Invalid),
            ("lost-update",vec![event(1,4,add(0,2),2,1),event(2,3,add(0,3),3,1)],Verdict::Invalid),
            ("bad-interval",vec![event(2,1,read(0),0,0)],Verdict::Invalid),
            ("bad-key",vec![event(1,2,read(1),0,0)],Verdict::Invalid),
            ("duplicate-tick",vec![event(1,2,read(0),0,0),event(2,3,read(0),0,0)],Verdict::Invalid),
            ("pending",vec![Event{start:1,end:None,op:read(0),reply:Reply::Value(Cell::default())}],Verdict::Unsupported),
            ("over-eight",(0..9).map(|i|event(2*i+1,2*i+2,read(0),0,0)).collect(),Verdict::Unsupported),
        ];
        for (label,events,expected) in cases {
            assert_eq!(verify(&events,&zero),expected,"{label}");
        }
        let overflow=Event{start:1,end:Some(2),op:add(0,1),reply:Reply::Overflow};
        assert_eq!(verify(&[overflow],&[Cell{value:u64::MAX,version:0}]),Verdict::Valid);
        assert_eq!(verify(&[overflow],&zero),Verdict::Invalid,"false overflow");
        let incomplete=Event{reply:Reply::Incomplete,..overflow};
        assert_eq!(verify(&[incomplete],&zero),Verdict::Unsupported);
    }
    fn literal_cache(mode:Mode) {
        let cache=Cache::new(mode,2,Cell::default());
        for (op,answer) in [
            (read(0),Reply::Value(Cell{value:0,version:0})),
            (add(0,3),Reply::Value(Cell{value:3,version:1})),
            (read(0),Reply::Value(Cell{value:3,version:1})),
            (read(1),Reply::Value(Cell{value:0,version:0})),
            (add(0,u64::MAX),Reply::Overflow),
            (read(0),Reply::Value(Cell{value:3,version:1})),
            (add(1,2),Reply::Value(Cell{value:2,version:1})),
        ] { assert_eq!(cache.call(op),answer,"{mode:?}/{op:?}"); }
        let cache=Cache::new(mode,1,Cell{value:0,version:u64::MAX});
        assert_eq!(cache.call(add(0,1)),Reply::Overflow,"version overflow");
        assert_eq!(cache.call(read(0)),Reply::Value(Cell{value:0,version:u64::MAX}));
    }
    #[test] fn locked_literals(){literal_cache(Mode::Locked);}
    #[test] fn snapshot_literals(){literal_cache(Mode::Snapshot);}
    #[test] fn owner_literals(){literal_cache(Mode::Owner);}
    #[test] fn checked_literals(){literal_cache(Mode::Checked);}
    #[test] fn sequential_literals(){
        let mut cell=Cell::default();
        assert_eq!(candidate_step(&mut cell,add(0,3)),Reply::Value(Cell{value:3,version:1}));
        assert_eq!(candidate_step(&mut cell,add(0,u64::MAX)),Reply::Overflow);
        assert_eq!(cell,Cell{value:3,version:1});
    }
    fn threaded(mode:Mode) {
        for hint in 0..12 {
            let events=history(mode,hint);
            assert_eq!(verify(&events,&[Cell::default()]),Verdict::Valid,"{mode:?}/{hint}: {events:?}");
            println!("HISTORY\t{mode:?}\t{hint}\t{events:?}");
        }
    }
    #[test] fn locked_histories(){threaded(Mode::Locked);}
    #[test] fn snapshot_histories(){threaded(Mode::Snapshot);}
    #[test] fn owner_histories(){threaded(Mode::Owner);}
    #[test] fn checked_histories(){threaded(Mode::Checked);}
    #[test]
    fn retained_snapshot_releases_after_reader() {
        let cache=Cache::new(Mode::Snapshot,1,Cell::default());
        let old=cache.snapshot();
        let weak=Arc::downgrade(&old);
        assert_eq!(cache.call(add(0,3)),Reply::Value(Cell{value:3,version:1}));
        assert_eq!(old[0],Cell::default());
        assert_eq!(cache.snapshot()[0],Cell{value:3,version:1});
        assert!(weak.upgrade().is_some());
        drop(old);
        assert!(weak.upgrade().is_none(),"old payload survived reader");
        let current=Arc::downgrade(&cache.snapshot());
        drop(cache);
        assert!(current.upgrade().is_none(),"current payload survived cache");
    }
    #[test]
    fn split_lock_lost_update_is_rejected() {
        let state=Arc::new(Mutex::new(Cell::default()));
        let gate=Arc::new(Barrier::new(2));
        let clock=Arc::new(AtomicU64::new(1));
        let mut workers=Vec::new();
        for delta in [2,3] {
            let (state,gate,clock)=(state.clone(),gate.clone(),clock.clone());
            workers.push(thread::spawn(move|| {
                let start=clock.fetch_add(1,SeqCst);
                let before=*state.lock().unwrap();
                gate.wait(); // Both read old state before either publishes.
                let next=Cell{value:before.value+delta,version:before.version+1};
                *state.lock().unwrap()=next; // Deliberate logical race, no data race.
                Event{start,end:Some(clock.fetch_add(1,SeqCst)),op:add(0,delta),reply:Reply::Value(next)}
            }));
        }
        let events=workers.into_iter().map(|w|w.join().unwrap()).collect::<Vec<_>>();
        assert_eq!(verify(&events,&[Cell::default()]),Verdict::Invalid,"{events:?}");
        println!("CONTROL\tsplit-lock\t{events:?}\tfinal={:?}",*state.lock().unwrap());
    }
    #[test] fn allocator_self_check(){allocation::self_check();}
}
fn expected_final(keys:usize,workers:usize,writes:usize,key:usize)->u64 {
    if keys==1 { return (64*workers*writes) as u64; }
    assert_eq!(keys,64);
    (8*(0..workers).filter(|worker|(key+64-worker)%8<writes).count()) as u64
}
fn percentile(values:&[u128],percent:usize)->u128 {
    assert!(!values.is_empty() && (1..=100).contains(&percent));
    values[(values.len()*percent).div_ceil(100)-1]
}
#[cfg(test)]
mod measurement_tests {
    use super::*;
    #[test] fn measurement_counts_literal() {
        assert_eq!(expected_final(1,4,7,0),1792);
        assert_eq!(expected_final(64,1,1,0),8);
        assert_eq!(expected_final(64,1,1,1),0);
        assert_eq!(expected_final(64,4,1,3),8);
        assert_eq!(expected_final(64,4,1,4),0);
        assert_eq!(expected_final(64,4,7,0),24);
        assert_eq!(expected_final(64,4,7,3),32);
    }
    #[test] fn measurement_percentiles_literal() {
        let values=(1..=100).collect::<Vec<u128>>();
        assert_eq!(percentile(&values,50),50);
        assert_eq!(percentile(&values,95),95);
        assert_eq!(percentile(&values,99),99);
        assert_eq!(percentile(&[7],99),7);
    }
}
fn bench(mode:Option<Mode>,keys:usize,workers:usize,writes:usize,sample:usize) {
    assert!(workers*512<=4096);
    let base=allocation::reset();
    let start=Instant::now();
    let mut latencies=Vec::with_capacity(workers*512);
    let retries;
    if let Some(mode)=mode {
        let cache=Arc::new(Cache::new(mode,keys,Cell::default()));
        let gate=Arc::new(Barrier::new(workers));
        let mut handles=Vec::with_capacity(workers);
        for worker in 0..workers {
            let (cache,gate)=(cache.clone(),gate.clone());
            handles.push(thread::spawn(move|| {
                let mut times=Vec::with_capacity(512);
                gate.wait();
                for i in 0..512 {
                    let key=(i+worker)%keys;
                    let op=if i%8<writes {add(key,1)} else {read(key)};
                    let tick=Instant::now();
                    let reply=cache.call(op);
                    let ns=tick.elapsed().as_nanos();
                    let Reply::Value(cell)=reply else {panic!("incomplete/failed cell: {reply:?}")};
                    assert_eq!(cell.value,cell.version,"unit-increment pair");
                    times.push(ns);
                }
                times
            }));
        }
        for h in handles {latencies.extend(h.join().unwrap());}
        for key in 0..keys {
            let n=expected_final(keys,workers,writes,key);
            assert_eq!(cache.call(read(key)),Reply::Value(Cell{value:n,version:n}));
        }
        retries=cache.retries.load(SeqCst);
        drop(cache); // Joins owner; no detached work after timing.
    } else {
        assert_eq!(workers,1);
        let mut values=vec![Cell::default();keys];
        for i in 0..512 {
            let key=i%keys;
            let op=if i%8<writes {add(key,1)} else {read(key)};
            let tick=Instant::now();
            let reply=candidate_step(&mut values[key],op);
            latencies.push(tick.elapsed().as_nanos());
            let Reply::Value(cell)=reply else {panic!("unexpected sequential failure")};
            assert_eq!(cell.value,cell.version);
        }
        for (key,cell) in values.iter().enumerate() {
            let n=expected_final(keys,1,writes,key);
            assert_eq!(*cell,Cell{value:n,version:n});
        }
        drop(values);
        retries=0;
    }
    let elapsed=start.elapsed().as_nanos();
    latencies.sort_unstable();
    let (p50,p95,p99)=(percentile(&latencies,50),percentile(&latencies,95),percentile(&latencies,99));
    drop(latencies);
    let [requested,peak]=allocation::requests_and_peak(base);
    let residual=allocation::live() as i128-base as i128;
    let label=mode.map_or("Sequential".to_owned(),|m|format!("{m:?}"));
    println!("{label},{keys},{workers},{writes},{sample},{},{elapsed},{p50},{p95},{p99},{requested},{peak},{residual},{retries}",workers*512);
    assert!(requested<=128*1024*1024 && peak<=32*1024*1024,"allocation ceiling");
    assert_eq!(residual,0,"quiescent allocation change");
}
fn main() {
    if std::env::args().nth(1).as_deref()==Some("--retention-diagnostic") {
        retention_diagnostic();
        return;
    }
    allocation::self_check();
    if std::env::args().nth(1).as_deref()==Some("--warm-caller") {
        println!("PROFILE initialized caller; fixed runtime bytes accounted separately");
        let base=allocation::reset();
        let (tx,rx)=mpsc::sync_channel::<u8>(0);
        assert_eq!(rx.recv_timeout(std::time::Duration::from_millis(5)),Err(mpsc::RecvTimeoutError::Timeout));
        drop(rx); drop(tx);
        let [requested,peak,retained]=allocation::snapshot(base);
        println!("CALLER_CONTEXT,{requested},{peak},{retained}");
        assert_eq!(retained,48,"pinned-host diagnostic changed");
    }
    println!("mode,keys,workers,writes,sample,ops,elapsed_ns,p50_ns,p95_ns,p99_ns,requested,peak,residual,retries");
    for keys in [1,64] {for writes in [1,7] {
        for mode in [None,Some(Mode::Locked),Some(Mode::Snapshot),Some(Mode::Owner),Some(Mode::Checked)] {
            for workers in [1,4] {
                if mode.is_none() && workers!=1 {continue;}
                for sample in 0..=5 {bench(mode,keys,workers,writes,sample);}
            }
        }
    }}
}

fn retention_diagnostic() {
    fn once()->i128 {
        let before=allocation::live();
        let (tx,rx)=mpsc::sync_channel::<u8>(0);
        assert_eq!(rx.recv_timeout(std::time::Duration::from_millis(5)),Err(mpsc::RecvTimeoutError::Timeout));
        drop(rx); drop(tx);
        allocation::live() as i128-before as i128
    }
    println!("DIAGNOSTIC empty native channel; cache candidates absent");
    for round in 0..3 {let delta=once();println!("MAIN,{round},{delta}");}
    let before=allocation::live();
    let changes=thread::spawn(||[once(),once()]).join().unwrap();
    let after=allocation::live() as i128-before as i128;
    println!("CHILD,{},{}",changes[0],changes[1]);
    println!("AFTER_JOIN,{after}");
}
