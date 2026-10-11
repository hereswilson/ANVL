//! B3 host control comparison, not an ANVL decoder or iterator implementation.
#![deny(unsafe_code)]
#[allow(unsafe_code, dead_code)]
#[path = "../../crates/anvl-elaborate/examples/support/admission_alloc.rs"]
mod allocation;
#[global_allocator]
static ALLOCATOR: allocation::CountedSystem = allocation::CountedSystem;
use std::cell::{Cell, RefCell};

#[derive(Clone, Copy, Debug)]
enum Mode { Loop, Pull, ScopedPush, Eager }
const MODES: [Mode; 3] = [Mode::Loop, Mode::Pull, Mode::ScopedPush];
#[derive(Clone, Copy)]
struct Record { valid: bool, selected: bool, duration: u32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Summary { count: u64, sum: u64 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Failure { line: usize, kind: &'static str }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Event { Read(usize), Validate(usize), Update(usize), Eof, Release }
#[derive(Debug)]
struct Report { result: Result<Summary, Failure>, events: Vec<Event>, counters: [usize; 4] }

struct Telemetry { counters: Cell<[usize;4]>, events: RefCell<Vec<Event>>, trace: bool }
impl Telemetry {
    fn event(&self, event: Event) {
        let mut counts = self.counters.get();
        let index = match event { Event::Read(_) | Event::Eof => 0, Event::Validate(_) => 1, Event::Update(_) => 2, Event::Release => 3 };
        counts[index] += 1;
        self.counters.set(counts);
        if self.trace { self.events.borrow_mut().push(event); }
    }
}
struct Source<'a> { input: &'a [Record], position: usize, telemetry: &'a Telemetry }
impl Iterator for Source<'_> {
    type Item = (usize, Record);
    fn next(&mut self) -> Option<Self::Item> {
        let Some(&record) = self.input.get(self.position) else {
            self.telemetry.event(Event::Eof); return None;
        };
        self.position += 1;
        self.telemetry.event(Event::Read(self.position));
        Some((self.position,record))
    }
}
impl Drop for Source<'_> {
    fn drop(&mut self) { self.telemetry.event(Event::Release); }
}
fn step(previous: Summary, (line,record): (usize,Record), ceiling: u64, telemetry: &Telemetry) -> Result<Summary,Failure> {
    #[cfg(filter_first)]
    if !record.selected { return Ok(previous); }
    telemetry.event(Event::Validate(line));
    if !record.valid { return Err(Failure {line,kind:"record"}); }
    if !record.selected { return Ok(previous); }
    telemetry.event(Event::Update(line));
    let overflow = || Failure {line,kind:"overflow"};
    let count = previous.count.checked_add(1).filter(|n| *n<=ceiling).ok_or_else(overflow)?;
    let sum = previous.sum.checked_add(record.duration.into()).filter(|n| *n<=ceiling).ok_or_else(overflow)?;
    Ok(Summary {count,sum})
}
fn visit(source: &mut Source<'_>, mut consume: impl FnMut((usize,Record)) -> Result<(),Failure>) -> Result<(),Failure> {
    for item in source {
        consume(item)?;
        #[cfg(double_visit)]
        consume(item)?;
    }
    Ok(())
}
fn process(mode: Mode, input: &[Record], ceiling: u64, trace: bool) -> Report {
    let telemetry = Telemetry {counters:Cell::new([0;4]),events:RefCell::new(Vec::new()),trace};
    let result = {
        let mut source = Source {input,position:0,telemetry:&telemetry};
        match mode {
            Mode::Loop => {
                let mut summary = Summary::default();
                loop {
                    let Some(item) = source.next() else {break Ok(summary)};
                    match step(summary,item,ceiling,&telemetry) {
                        Ok(next) => summary=next, Err(error) => break Err(error),
                    }
                }
            }
            Mode::Pull => source.try_fold(Summary::default(), |summary,item| step(summary,item,ceiling,&telemetry)),
            Mode::ScopedPush => {
                let mut summary = Summary::default();
                visit(&mut source, |item| {summary=step(summary,item,ceiling,&telemetry)?; Ok(())}).map(|()| summary)
            }
            Mode::Eager => {
                let buffered: Vec<_> = source.by_ref().collect();
                buffered.into_iter().try_fold(Summary::default(), |summary,item| step(summary,item,ceiling,&telemetry))
            }
        }
    };
    Report {result,events:telemetry.events.into_inner(),counters:telemetry.counters.get()}
}

fn literal_contract(mode: Mode) {
    use Event::*;
    let row = |valid, selected, duration| Record { valid, selected, duration };
    let fail = |line, kind| Err(Failure { line, kind });
    let cases = [
        ("empty", vec![], u64::MAX, Ok(Summary::default()), vec![Eof, Release], [1,0,0,1]),
        ("ordered-filter", vec![row(true,true,7),row(true,false,3),row(true,true,2)], u64::MAX,
            Ok(Summary {count:2,sum:9}), vec![Read(1),Validate(1),Update(1),Read(2),Validate(2),Read(3),Validate(3),Update(3),Eof,Release], [4,3,2,1]),
        ("hidden-invalid", vec![row(true,false,7),row(false,false,3)], u64::MAX,
            fail(2,"record"), vec![Read(1),Validate(1),Read(2),Validate(2),Release], [2,2,0,1]),
        ("late-invalid", vec![row(true,true,7),row(false,false,3)], u64::MAX,
            fail(2,"record"), vec![Read(1),Validate(1),Update(1),Read(2),Validate(2),Release], [2,2,1,1]),
        ("overflow-first", vec![row(true,true,7),row(true,true,1),row(false,true,0)], 7,
            fail(2,"overflow"), vec![Read(1),Validate(1),Update(1),Read(2),Validate(2),Update(2),Release], [2,2,2,1]),
        ("invalid-first", vec![row(false,true,7),row(true,true,8)], 7,
            fail(1,"record"), vec![Read(1),Validate(1),Release], [1,1,0,1]),
        ("count-overflow", vec![row(true,true,0);3], 1,
            fail(2,"overflow"), vec![Read(1),Validate(1),Update(1),Read(2),Validate(2),Update(2),Release], [2,2,2,1]),
        ("u32max", vec![row(true,true,u32::MAX)], u64::MAX,
            Ok(Summary {count:1,sum:4294967295}), vec![Read(1),Validate(1),Update(1),Eof,Release], [2,1,1,1]),
    ];
    for (name, input, ceiling, result, events, counters) in cases {
        let observed = process(mode, &input, ceiling, true);
        assert_eq!(observed.result, result, "{mode:?}/{name}/result");
        assert_eq!(observed.events, events, "{mode:?}/{name}/events");
        assert_eq!(observed.counters, counters, "{mode:?}/{name}/counters");
    }
}
#[test] fn loop_contract() { literal_contract(Mode::Loop); }
#[test] fn pull_contract() { literal_contract(Mode::Pull); }
#[test] fn push_contract() { literal_contract(Mode::ScopedPush); }
#[test] fn allocation_counter() { allocation::self_check(); }
#[test]
fn zip_consumption_boundary() {
    let left_trace = RefCell::new(Vec::new());
    let right_trace = RefCell::new(Vec::new());
    let mut left = [1,2,3].into_iter();
    let mut right = [10].into_iter();
    let left = std::iter::from_fn(|| { let value = left.next(); left_trace.borrow_mut().push(value); value });
    let right = std::iter::from_fn(|| { let value = right.next(); right_trace.borrow_mut().push(value); value });
    assert_eq!(left.zip(right).collect::<Vec<_>>(), [(1,10)]);
    assert_eq!(*left_trace.borrow(), [Some(1),Some(2)]);
    assert_eq!(*right_trace.borrow(), [Some(10),None]);
    let right_calls = Cell::new(0);
    let left = std::iter::from_fn(|| None::<u32>);
    let right = std::iter::from_fn(|| {right_calls.set(right_calls.get()+1); Some(7)});
    assert_eq!(left.zip(right).next(), None);
    assert_eq!(right_calls.get(), 0);
}
fn measure() {
    allocation::self_check();
    for mode in MODES { literal_contract(mode); }
    println!("n,stride,sample,mode,ns,requested,peak,residual,pulls,validations,updates,releases");
    for n in [0_usize,1,1024,65536] { for stride in [1_usize,4] {
        let input: Vec<_> = (0..n).map(|i| Record {valid:true,selected:i%stride==0,duration:7}).collect();
        let count = n.div_ceil(stride);
        for sample in 0..6 { for offset in 0..3 {
            let mode = MODES[(sample + offset)%3];
            let base = allocation::reset();
            let start = std::time::Instant::now();
            let output = process(mode, std::hint::black_box(&input), u64::MAX, false);
            std::hint::black_box(&output);
            let elapsed = start.elapsed().as_nanos();
            let [requested,peak,residual] = allocation::snapshot(base);
            assert_eq!(output.result, Ok(Summary {count:count as u64,sum:7*count as u64}));
            assert_eq!(output.counters, [n+1,n,count,1]);
            assert!(output.events.is_empty());
            assert!(requested<=65536 && peak<=65536 && residual==0, "allocation budget");
            drop(output);
            assert_eq!(allocation::live(), base, "release to baseline");
            if sample>0 { println!("{n},{stride},{sample},{mode:?},{elapsed},{requested},{peak},{residual},{},{},{},{}",n+1,n,count,1); }
        } }
    } }
}
fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("measure") => measure(),
        Some("eager") => literal_contract(Mode::Eager),
        _ => { for mode in MODES { literal_contract(mode); } }
    }
}
