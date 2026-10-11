//! External B4 consumer, using private library providers.
#![deny(unsafe_code)]
#![allow(dead_code)]
#[allow(unsafe_code)]
#[path = "../../crates/anvl-elaborate/examples/support/admission_alloc.rs"]
mod allocation;
#[global_allocator]
static ALLOCATOR: allocation::CountedSystem = allocation::CountedSystem;
use b4_provider::{ServiceKey,Stats,Failure,Query,Sorted,Tree};

#[derive(Clone, Copy, Debug)]
enum Mode { Direct, Generic, Dynamic, Dictionary }
const MODES: [Mode;4] = [Mode::Direct,Mode::Generic,Mode::Dynamic,Mode::Dictionary];
#[derive(Clone,Copy)]
enum Provider<'a> { Sorted(&'a Sorted), Tree(&'a Tree) }
type Answer = (u64,u64,u32);
struct Dictionary<'a,T> { state: &'a T, lookup: fn(&T,&ServiceKey)->Option<Stats> }
// New client operations use only the original primitive, never provider fields.
fn totals(keys: &[ServiceKey], lookup: &impl Fn(&ServiceKey)->Option<Stats>) -> (u64,u64) {
    keys.iter().filter_map(lookup).fold((0,0), |(count,sum),s| (count+s.count(),sum+s.sum()))
}
fn maximum(keys: &[ServiceKey], lookup: &impl Fn(&ServiceKey)->Option<Stats>) -> u32 {
    keys.iter().filter_map(lookup).map(Stats::max).max().unwrap_or(0)
}
fn operations(keys: &[ServiceKey], lookup: impl Fn(&ServiceKey)->Option<Stats>) -> Answer {
    let (count,sum)=totals(keys,&lookup); (count,sum,maximum(keys,&lookup))
}
#[inline(never)]
fn direct_sorted(s: &Sorted, keys: &[ServiceKey]) -> Answer { operations(keys,|k| s.get(k)) }
#[inline(never)]
fn direct_tree(s: &Tree, keys: &[ServiceKey]) -> Answer { operations(keys,|k| s.get(k)) }
#[inline(never)]
fn generic<S:Query<Key=ServiceKey>>(s: &S, keys: &[ServiceKey]) -> Answer { operations(keys,|k| s.lookup(k)) }
#[inline(never)]
fn dynamic(s: &dyn Query<Key=ServiceKey>, keys: &[ServiceKey]) -> Answer { operations(keys,|k| s.lookup(k)) }
#[inline(never)]
fn dictionary<T>(d: Dictionary<'_,T>, keys: &[ServiceKey]) -> Answer { operations(keys,|k| (d.lookup)(d.state,k)) }
fn run(mode: Mode, provider: Provider<'_>, keys: &[ServiceKey]) -> Answer {
    use std::hint::black_box;
    match (mode,provider) {
        (Mode::Direct,Provider::Sorted(s))=>direct_sorted(black_box(s),keys),
        (Mode::Direct,Provider::Tree(s))=>direct_tree(black_box(s),keys),
        (Mode::Generic,Provider::Sorted(s))=>generic(black_box(s),keys),
        (Mode::Generic,Provider::Tree(s))=>generic(black_box(s),keys),
        (Mode::Dynamic,Provider::Sorted(s))=>dynamic(black_box(s as &dyn Query<Key=ServiceKey>),keys),
        (Mode::Dynamic,Provider::Tree(s))=>dynamic(black_box(s as &dyn Query<Key=ServiceKey>),keys),
        (Mode::Dictionary,Provider::Sorted(s))=>dictionary(black_box(Dictionary {state:s,lookup:Sorted::get}),keys),
        (Mode::Dictionary,Provider::Tree(s))=>dictionary(black_box(Dictionary {state:s,lookup:Tree::get}),keys),
    }
}
fn literal_contract(mode: Mode) {
    let cases: &[(&str,&[(&str,u32)],usize,u64,&[&str],Answer)] = &[
        ("queries", &[("z",7),("a",2),("z",3)],2,u64::MAX,&["z","missing","a","z"],(5,22,7)),
        ("empty",&[],0,0,&["missing"],(0,0,0)),
        ("existing-at-full",&[("a",2),("a",3)],1,u64::MAX,&["a"],(2,5,3)),
        ("no-normalization",&[("é",3),("e\u{301}",4)],2,u64::MAX,&["é","e\u{301}","absent"],(2,7,4)),
    ];
    for &(name,input,groups,ceiling,queries,expected) in cases {
        let keys: Vec<_>=queries.iter().map(|s| ServiceKey::new(s)).collect();
        let sorted=Sorted::from_records(input,groups,ceiling).unwrap_or_else(|e|panic!("{mode:?}/{name}/Sorted constructor: {e:?}"));
        let tree=Tree::from_records(input,groups,ceiling).unwrap_or_else(|e|panic!("{mode:?}/{name}/Tree constructor: {e:?}"));
        for (label,provider) in [("Sorted",Provider::Sorted(&sorted)),("Tree",Provider::Tree(&tree))] {
            assert_eq!(run(mode,provider,&keys),expected,"{mode:?}/{label}/{name}");
        }
    }
    let failures: &[(&str,&[(&str,u32)],usize,u64,usize,&str)] = &[
        ("zero-capacity",&[("a",0)],0,u64::MAX,1,"groups"),
        ("new-at-full",&[("a",2),("b",1)],1,u64::MAX,2,"groups"),
        ("count-overflow",&[("a",0),("a",0)],1,1,2,"overflow"),
        ("sum-overflow",&[("a",3),("a",3)],1,5,2,"overflow"),
        ("group-before-counter",&[("a",2),("b",6)],1,5,2,"groups"),
    ];
    for &(name,input,groups,ceiling,line,kind) in failures {
        assert_eq!(Sorted::from_records(input,groups,ceiling).err(),Some(Failure {line,kind}),"{name}/Sorted");
        assert_eq!(Tree::from_records(input,groups,ceiling).err(),Some(Failure {line,kind}),"{name}/Tree");
    }
}
#[test] fn direct_contract(){literal_contract(Mode::Direct)}
#[test] fn generic_contract(){literal_contract(Mode::Generic)}
#[test] fn dynamic_contract(){literal_contract(Mode::Dynamic)}
#[test] fn dictionary_contract(){literal_contract(Mode::Dictionary)}
#[test] fn allocator_control(){allocation::self_check()}

#[cfg(private_constructor)]
fn invalid_private() { let _=ServiceKey(String::new()); }
#[cfg(wrong_domain)]
fn invalid_domain(s:&Sorted) { let _=s.get(&b4_provider::HostKey::new("a")); }
#[cfg(lost_equality)]
fn invalid_equality<S:Query>(s:&S) { let _=s.lookup(&ServiceKey::new("a")); }
#[cfg(overlap)]
mod invalid_overlap {
    struct Left; struct Right; trait Combine<R>{}
    impl<T> Combine<T> for Left {}
    impl<T> Combine<Right> for T {}
}
#[cfg(non_dynamic)]
mod invalid_dynamic {
    trait GenericMethod { fn apply<T>(&self,value:T)->T; }
    fn use_object(_: &dyn GenericMethod) {}
}
#[cfg(narrow_lifetime)]
mod invalid_lifetime {
    fn static_only(_: &'static str) {}
    fn all_inputs(_: for<'a> fn(&'a str)) {}
    fn invalid() { all_inputs(static_only); }
}
fn measure() {
    allocation::self_check();
    for mode in MODES {literal_contract(mode);}
    println!("groups,queries,sample,provider,mode,ns,requested,peak,residual");
    for groups in [1_usize,32,1024] { for queries in [512_usize,65536] {
        let names:Vec<_>=(0..groups).map(|n|format!("service-{n:04}")).collect();
        let records:Vec<_>=names.iter().map(|s|(s.as_str(),7)).collect();
        let sorted=Sorted::from_records(&records,groups,u64::MAX).unwrap();
        let tree=Tree::from_records(&records,groups,u64::MAX).unwrap();
        let keys:Vec<_>=(0..queries).map(|i|ServiceKey::new(&names[(i*17)%groups])).collect();
        for sample in 0..6 { for offset in 0..8 {
            let index=(sample+offset)%8;
            let mode=MODES[index%4];
            let (name,provider)=if index<4 {("Sorted",Provider::Sorted(&sorted))} else {("Tree",Provider::Tree(&tree))};
            let base=allocation::reset();
            let start=std::time::Instant::now();
            let answer=run(mode,provider,std::hint::black_box(&keys));
            std::hint::black_box(answer);
            let ns=start.elapsed().as_nanos();
            let [requested,peak,residual]=allocation::snapshot(base);
            assert_eq!(answer,(queries as u64,7*queries as u64,7),"measurement literal");
            assert!(requested<=65536 && peak<=65536 && residual==0,"query allocation budget");
            assert_eq!(allocation::live(),base,"query release");
            if sample>0 {println!("{groups},{queries},{sample},{name},{mode:?},{ns},{requested},{peak},{residual}");}
        } }
    } }
}
#[cfg(not(footprint))]
fn main() {
    if std::env::args().nth(1).as_deref()==Some("measure") {measure();}
    else {for mode in MODES {literal_contract(mode);} println!("PASS: external providers and both client operations");}
}
#[cfg(footprint)]
fn main() {
    #[cfg(direct)] let mode=Mode::Direct;
    #[cfg(generic)] let mode=Mode::Generic;
    #[cfg(dynamic)] let mode=Mode::Dynamic;
    #[cfg(dictionary)] let mode=Mode::Dictionary;
    let records=std::hint::black_box([("z",7),("a",2),("z",3)]);
    let sorted=Sorted::from_records(&records,2,u64::MAX).unwrap();
    let tree=Tree::from_records(&records,2,u64::MAX).unwrap();
    let keys:Vec<_>=["z","missing","a","z"].into_iter().map(ServiceKey::new).collect();
    for provider in [Provider::Sorted(&sorted),Provider::Tree(&tree)] {
        let answer=run(mode,provider,std::hint::black_box(&keys));
        assert_eq!(answer,(5,22,7)); println!("{answer:?}");
    }
}
