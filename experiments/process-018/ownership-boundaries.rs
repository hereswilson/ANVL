//! Isolated B5 host witnesses; not an ANVL runtime or public API.
#![forbid(unsafe_code)]
#![allow(dead_code, unused_imports)]
use std::cell::RefCell;
use std::rc::{Rc, Weak};
use std::sync::{Arc, Barrier, Mutex, TryLockError, mpsc};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
use std::thread;

#[derive(Debug)]
struct Resource { id: u8, drops: Arc<AtomicUsize> }
impl Resource {
    fn new(id: u8, drops: &Arc<AtomicUsize>) -> Self { Self { id, drops: drops.clone() } }
}
impl Drop for Resource {
    fn drop(&mut self) { self.drops.fetch_add(1, SeqCst); }
}
fn counter() -> Arc<AtomicUsize> { Arc::new(AtomicUsize::new(0)) }

fn delivery() -> (Vec<(u8,u8)>, usize) {
    let drops=counter();
    let (tx,rx)=mpsc::sync_channel(1);
    let mut workers=Vec::new();
    for producer in [0,1] {
        let tx=tx.clone(); let drops=drops.clone();
        workers.push(thread::spawn(move || {
            for sequence in [0,1] {
                tx.send((producer,Resource::new(sequence,&drops))).unwrap();
            }
        }));
    }
    drop(tx);
    let mut seen=Vec::new();
    for (producer,value) in rx {
        seen.push((producer,value.id));
        if cfg!(duplicate_delivery) && producer==0 && value.id==0 {
            seen.push((producer,value.id));
        }
    }
    for worker in workers {worker.join().unwrap();}
    (seen,drops.load(SeqCst))
}
fn transfer_edges() -> Vec<usize> {
    let drops=counter();
    let (tx,rx)=mpsc::sync_channel(1);
    tx.send(Resource::new(1,&drops)).unwrap();
    let Err(mpsc::TrySendError::Full(rejected))=tx.try_send(Resource::new(2,&drops))
        else {panic!("expected full")};
    let mut seen=vec![drops.load(SeqCst)];
    drop(rejected); seen.push(drops.load(SeqCst));
    let accepted=rx.recv().unwrap(); assert_eq!(accepted.id,1);
    drop(accepted); seen.push(drops.load(SeqCst));
    drop(rx);
    let Err(mpsc::TrySendError::Disconnected(rejected))=tx.try_send(Resource::new(3,&drops))
        else {panic!("expected disconnected")};
    seen.push(drops.load(SeqCst));
    drop(rejected); seen.push(drops.load(SeqCst));
    seen
}
fn abandoned_queue() -> (usize,usize) {
    let drops=counter();
    let (tx,rx)=mpsc::sync_channel(1);
    tx.send(Resource::new(1,&drops)).unwrap();
    let before=drops.load(SeqCst);
    drop(rx);
    (before,drops.load(SeqCst))
}
fn cancel_checkpoint(cooperative: bool) -> (usize,usize) {
    let drops=counter(); let effects=counter();
    let cancelled=Arc::new(AtomicBool::new(false));
    let (ready_tx,ready_rx)=mpsc::sync_channel(0);
    let (go_tx,go_rx)=mpsc::sync_channel(0);
    let (d,e,c)=(drops.clone(),effects.clone(),cancelled.clone());
    let worker=thread::spawn(move || {
        let resource=Resource::new(1,&d);
        ready_tx.send(()).unwrap();
        go_rx.recv().unwrap();
        if !cooperative || !c.load(SeqCst) {e.fetch_add(1,SeqCst);}
        if cfg!(omit_cleanup) {std::mem::forget(resource);} else {drop(resource);}
    });
    ready_rx.recv().unwrap();
    cancelled.store(true,SeqCst);
    go_tx.send(()).unwrap();
    worker.join().unwrap();
    (effects.load(SeqCst),drops.load(SeqCst))
}
fn lost_ack() -> (usize,usize,bool) {
    let drops=counter(); let effects=counter();
    let (ready_tx,ready_rx)=mpsc::sync_channel(0);
    let (go_tx,go_rx)=mpsc::sync_channel(0);
    let (ack_tx,ack_rx)=mpsc::sync_channel(0);
    let (d,e)=(drops.clone(),effects.clone());
    let worker=thread::spawn(move || {
        let resource=Resource::new(1,&d);
        e.fetch_add(1,SeqCst);
        ready_tx.send(()).unwrap();
        go_rx.recv().unwrap();
        let lost=ack_tx.send(()).is_err();
        drop(resource);
        lost
    });
    ready_rx.recv().unwrap();
    drop(ack_rx);
    go_tx.send(()).unwrap();
    let lost=worker.join().unwrap();
    (effects.load(SeqCst),drops.load(SeqCst),lost)
}
fn circular_wait() -> [bool;2] {
    let a=Arc::new(Mutex::new(())); let b=Arc::new(Mutex::new(()));
    let barrier=Arc::new(Barrier::new(2));
    let mut workers=Vec::new();
    for (first,second) in [(a.clone(),b.clone()),(b,a)] {
        let barrier=barrier.clone();
        workers.push(thread::spawn(move || {
            let _held=first.lock().unwrap();
            barrier.wait();
            let blocked=matches!(second.try_lock(),Err(TryLockError::WouldBlock));
            barrier.wait(); // Both observations occur before either first guard is released.
            blocked
        }));
    }
    let right=workers.pop().unwrap().join().unwrap();
    let left=workers.pop().unwrap().join().unwrap();
    [left,right]
}
fn partial_panic() -> ((u8,u8),bool) {
    let pair=Arc::new(Mutex::new((0,0))); let other=pair.clone();
    assert!(thread::spawn(move || {
        let mut held=other.lock().unwrap();
        held.0=1;
        panic!("registered partial-update panic");
    }).join().is_err());
    let poisoned=pair.is_poisoned();
    let contents=*pair.lock().unwrap_err().into_inner();
    (contents,poisoned)
}
struct StrongNode { value: Resource, next: RefCell<Option<Rc<StrongNode>>> }
fn strong_cycle() -> (usize,bool,usize) {
    let drops=counter();
    let a=Rc::new(StrongNode {value:Resource::new(1,&drops),next:RefCell::new(None)});
    let b=Rc::new(StrongNode {value:Resource::new(2,&drops),next:RefCell::new(Some(a.clone()))});
    *a.next.borrow_mut()=Some(b.clone());
    let (wa,wb)=(Rc::downgrade(&a),Rc::downgrade(&b));
    drop(a);drop(b);
    let before=drops.load(SeqCst);
    let retained=wa.upgrade().is_some() && wb.upgrade().is_some();
    let repair_root=wa.upgrade().unwrap();
    repair_root.next.borrow_mut().take();
    drop(repair_root);
    (before,retained,drops.load(SeqCst))
}
struct WeakNode {
    value: Resource, next: RefCell<Option<Rc<WeakNode>>>, back: RefCell<Weak<WeakNode>>,
}
fn weak_graph() -> ([u8;2],usize,bool) {
    let drops=counter();
    let a=Rc::new(WeakNode {value:Resource::new(1,&drops),next:RefCell::new(None),back:RefCell::new(Weak::new())});
    let b=Rc::new(WeakNode {value:Resource::new(2,&drops),next:RefCell::new(None),back:RefCell::new(Rc::downgrade(&a))});
    *a.next.borrow_mut()=Some(b.clone());
    let answers=[a.next.borrow().as_ref().unwrap().value.id,b.back.borrow().upgrade().unwrap().value.id];
    let (wa,wb)=(Rc::downgrade(&a),Rc::downgrade(&b));
    drop(a);drop(b);
    (answers,drops.load(SeqCst),wa.upgrade().is_some() || wb.upgrade().is_some())
}
fn phase_graph() -> ([u8;2],usize) {
    let drops=counter();
    // ponytail: one phase owner; indices are not generation-checked external handles.
    let nodes=vec![(Resource::new(1,&drops),1),(Resource::new(2,&drops),0)];
    let answers=[nodes[nodes[0].1].0.id,nodes[nodes[1].1].0.id];
    drop(nodes);
    (answers,drops.load(SeqCst))
}
#[derive(PartialEq)]
enum Phase { Pending, Committed, Cancelled }
struct RuntimeHandle { value: Option<Resource>, phase: Phase }
impl RuntimeHandle {
    fn new(value: Resource) -> Self { Self { value: Some(value), phase: Phase::Pending } }
    fn commit(&mut self, effects: &AtomicUsize) -> Result<(), &'static str> {
        if self.phase!=Phase::Pending {return Err("terminal");}
        effects.fetch_add(1,SeqCst);
        self.phase=Phase::Committed;
        Ok(())
    }
    fn cancel(&mut self) -> Result<(), &'static str> {
        if self.phase!=Phase::Pending {return Err("terminal");}
        drop(self.value.take());
        self.phase=Phase::Cancelled;
        Ok(())
    }
}
struct Pending(Resource);
struct Committed(Resource);
impl Pending {
    fn commit(self, effects: &AtomicUsize) -> Committed {
        effects.fetch_add(1,SeqCst);
        Committed(self.0)
    }
    fn cancel(self) { drop(self); }
}
impl Committed { fn id(&self) -> u8 { self.0.id } }

fn main() {
    let drops=counter();
    let effects=AtomicUsize::new(0);
    let p=Pending(Resource::new(1,&drops));
    let done=p.commit(&effects);
    assert_eq!(done.id(),1);
    #[cfg(bad_reuse)] let _again=p.commit(&effects);
    #[cfg(bad_cancel)] done.cancel();
    #[cfg(not(bad_cancel))] drop(done);
    Pending(Resource::new(2,&drops)).cancel();
    assert_eq!(effects.load(SeqCst),1);
    assert_eq!(drops.load(SeqCst),2);

    #[cfg(bad_send)] {
        struct Wrapper<T>(T);
        let wrapped=Wrapper(Rc::new(7_u8));
        thread::spawn(move || { std::hint::black_box(wrapped); }).join().unwrap();
    }
    #[cfg(bad_escape)] {
        fn escape<'a>() -> &'a u8 {
            let values=vec![1_u8,2_u8];
            &values[0]
        }
        std::hint::black_box(escape());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn delivery_literal() {
        let (seen,drops)=delivery();
        println!("OBS delivery {seen:?} drops={drops}");
        let mut sorted=seen.clone(); sorted.sort();
        assert_eq!(sorted,vec![(0,0),(0,1),(1,0),(1,1)]);
        for p in [0,1] {
            assert_eq!(seen.iter().filter(|x|x.0==p).map(|x|x.1).collect::<Vec<_>>(),vec![0,1]);
        }
        assert_eq!(drops,4);
    }
    #[test] fn transfer_edges_literal() {
        let got=transfer_edges(); println!("OBS transfer {got:?}");
        assert_eq!(got,vec![0,1,2,2,3]);
    }
    #[test] fn abandonment_literal() {
        let got=abandoned_queue(); println!("OBS abandon {got:?}");
        assert_eq!(got,(0,1));
    }
    #[test] fn cancellation_before_commit() {
        let got=cancel_checkpoint(true); println!("OBS cooperative {got:?}");
        assert_eq!(got,(0,1));
    }
    #[test] fn cancellation_request_is_not_completion() {
        let got=cancel_checkpoint(false); println!("OBS uncooperative {got:?}");
        assert_eq!(got,(1,1));
    }
    #[test] fn commit_survives_lost_acknowledgement() {
        let got=lost_ack(); println!("OBS lost-ack {got:?}");
        assert_eq!(got,(1,1,true));
    }
    #[test] fn circular_wait_ingredients() {
        let got=circular_wait(); println!("OBS opposite-locks {got:?}");
        assert_eq!(got,[true,true]);
    }
    #[test] fn poisoning_does_not_repair() {
        let got=partial_panic(); println!("OBS partial-panic {got:?}");
        assert_eq!(got,((1,0),true));
    }
    #[test] fn strong_cycle_retains_until_explicit_break() {
        let got=strong_cycle(); println!("OBS strong-cycle {got:?}");
        assert_eq!(got,(0,true,2));
    }
    #[test] fn weak_back_edge_releases_payloads() {
        let got=weak_graph(); println!("OBS weak-graph {got:?}");
        assert_eq!(got,([2,1],2,false));
    }
    #[test] fn phase_owner_releases_indexed_cycle() {
        let got=phase_graph(); println!("OBS phase-graph {got:?}");
        assert_eq!(got,([2,1],2));
    }
    #[test] fn runtime_protocol_checks_terminal_states() {
        let drops=counter(); let effects=AtomicUsize::new(0);
        let mut h=RuntimeHandle::new(Resource::new(1,&drops));
        assert_eq!(h.commit(&effects),Ok(()));
        assert_eq!(h.commit(&effects),Err("terminal"));
        assert_eq!(h.cancel(),Err("terminal"));
        drop(h);
        let mut h=RuntimeHandle::new(Resource::new(2,&drops));
        assert_eq!(h.cancel(),Ok(()));
        assert_eq!(h.commit(&effects),Err("terminal"));
        assert_eq!(h.cancel(),Err("terminal"));
        drop(h);
        assert_eq!(effects.load(SeqCst),1);
        assert_eq!(drops.load(SeqCst),2);
        println!("OBS runtime-protocol effects=1 drops=2 invalid-transitions=4");
    }
    #[test] fn typed_protocol_valid_clients() {
        super::main();
        println!("OBS typed-protocol effects=1 drops=2");
    }
}
