//! B4 host query contract; not ANVL implementation or a stable FFI.
#![deny(unsafe_code)]
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ServiceKey(String);
impl ServiceKey { pub fn new(text: &str) -> Self { Self(text.to_owned()) } }
pub struct HostKey(String);
impl HostKey { pub fn new(text: &str) -> Self { Self(text.to_owned()) } pub fn text(&self) -> &str { &self.0 } }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats { count: u64, sum: u64, max: u32 }
impl Stats {
    pub fn count(self) -> u64 { self.count }
    pub fn sum(self) -> u64 { self.sum }
    pub fn max(self) -> u32 { self.max }
}
#[derive(Debug, PartialEq, Eq)]
pub struct Failure { pub line: usize, pub kind: &'static str }
fn advance(prior: Stats,duration:u32,ceiling:u64,line:usize)->Result<Stats,Failure> {
    let overflow=||Failure {line,kind:"overflow"};
    let count=prior.count.checked_add(1).filter(|n|*n<=ceiling).ok_or_else(overflow)?;
    let sum=prior.sum.checked_add(duration.into()).filter(|n|*n<=ceiling).ok_or_else(overflow)?;
    Ok(Stats {count,sum,max:prior.max.max(duration)})
}
pub trait Query { type Key; fn lookup(&self, key: &Self::Key) -> Option<Stats>; }
#[derive(Default, Debug)]
pub struct Sorted { rows: Vec<(ServiceKey,Stats)> }
#[derive(Default, Debug)]
pub struct Tree { rows: BTreeMap<ServiceKey,Stats> }
impl Sorted {
    pub fn from_records(input: &[(&str,u32)], groups: usize, ceiling: u64) -> Result<Self,Failure> {
        let mut result=Self::default();
        for (index,&(key,duration)) in input.iter().enumerate() {
            let line=index+1;
            #[cfg(early_capacity)]
            if result.rows.len()>=groups {return Err(Failure {line,kind:"groups"});}
            match result.rows.binary_search_by(|row| row.0.0.as_str().cmp(key)) {
                Ok(at)=>result.rows[at].1=advance(result.rows[at].1,duration,ceiling,line)?,
                Err(at)=>{
                    if result.rows.len()>=groups {return Err(Failure {line,kind:"groups"});}
                    let value=advance(Stats::default(),duration,ceiling,line)?;
                    result.rows.insert(at,(ServiceKey::new(key),value));
                }
            }
        }
        Ok(result)
    }
    #[inline]
    pub fn get(&self, key: &ServiceKey) -> Option<Stats> {
        self.rows.binary_search_by(|row| row.0.cmp(key)).ok().map(|at|self.rows[at].1)
    }
}
impl Tree {
    pub fn from_records(input: &[(&str,u32)], groups: usize, ceiling: u64) -> Result<Self,Failure> {
        let mut result=Self::default();
        for (index,&(key,duration)) in input.iter().enumerate() {
            let line=index+1;
            #[cfg(early_capacity)]
            if result.rows.len()>=groups {return Err(Failure {line,kind:"groups"});}
            let key=ServiceKey::new(key);
            if let Some(prior)=result.rows.get_mut(&key) { *prior=advance(*prior,duration,ceiling,line)?; }
            else {
                if result.rows.len()>=groups {return Err(Failure {line,kind:"groups"});}
                result.rows.insert(key,advance(Stats::default(),duration,ceiling,line)?);
            }
        }
        Ok(result)
    }
    #[inline]
    pub fn get(&self, key: &ServiceKey) -> Option<Stats> {
        #[cfg(missing_existing)]
        if key.0=="z" {return None;}
        self.rows.get(key).copied()
    }
}
impl Query for Sorted {
    type Key = ServiceKey;
    #[inline] fn lookup(&self, key: &ServiceKey) -> Option<Stats> { self.get(key) }
}
impl Query for Tree {
    type Key = ServiceKey;
    #[inline] fn lookup(&self, key: &ServiceKey) -> Option<Stats> { self.get(key) }
}
