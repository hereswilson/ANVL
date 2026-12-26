//! Trusted AOT conformance drivers; generated instructions never load into Rust.
//!
//! These drivers link and run real native objects, so they need the pinned
//! native SDK. Without it the host has no admitted toolchain, and the
//! conformance evidence cannot be produced at all.
#![cfg(anvl_native_sdk)]
use super::*;
use std::{
    fs,
    path::PathBuf,
    process::{Command, Stdio},
    sync::atomic::{AtomicU64, Ordering},
    thread,
    time::{Duration, Instant},
};
static NEXT: AtomicU64 = AtomicU64::new(0);
struct Driver {
    directory: PathBuf,
    executable: PathBuf,
}
impl Driver {
    fn new(objects: &[&[u8]], source: &str) -> Self {
        let directory = std::env::temp_dir().canonicalize().unwrap().join(format!(
            "anvl-conformance-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&directory).unwrap();
        let target = host_target();
        let sdk = crate::dev_sdk::Sdk::admit(
            target.triple(),
            std::path::Path::new(env!("ANVL_NATIVE_RUST_SYSROOT")),
        )
        .unwrap();
        sdk.check_link_inputs().unwrap();
        let c = directory.join("driver.c");
        fs::write(&c, source).unwrap();
        let support = directory.join("driver.o");
        sdk.compile_runtime(&c, &support).unwrap();
        let executable = directory.join("program.exe");
        let mut command = Command::new(&sdk.linker.path);
        command.args(&sdk.link_before);
        if cfg!(windows) {
            command.arg(format!("/out:{}", executable.display()));
        } else {
            command.arg("-o").arg(&executable);
        }
        command.arg(&support);
        for (i, bytes) in objects.iter().enumerate() {
            let p = directory.join(format!("module{i}.o"));
            fs::write(&p, bytes).unwrap();
            command.arg(p);
        }
        let result = command.args(&sdk.link_after).output().unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        Self {
            directory,
            executable,
        }
    }
    fn run(&self, args: &[String]) -> std::process::Output {
        let mut child = Command::new(&self.executable)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let start = Instant::now();
        loop {
            if child.try_wait().unwrap().is_some() {
                return child.wait_with_output().unwrap();
            }
            if start.elapsed() > Duration::from_secs(120) {
                child.kill().unwrap();
                panic!("conformance child exceeded its bounded run");
            }
            thread::sleep(Duration::from_millis(5));
        }
    }
    fn success(&self, args: &[String]) -> String {
        let out = self.run(args);
        assert!(
            out.status.success(),
            "status {:?}, stdout {}, stderr {}",
            out.status.code(),
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    }
}
impl Drop for Driver {
    fn drop(&mut self) {
        for entry in fs::read_dir(&self.directory).unwrap() {
            let entry = entry.unwrap();
            assert!(entry.file_type().unwrap().is_file());
            let _ = fs::remove_file(entry.path());
        }
        let _ = fs::remove_dir(&self.directory);
    }
}
fn host_target() -> Target {
    if cfg!(windows) {
        Target::WindowsX64V2
    } else {
        Target::LinuxX64V2
    }
}
pub(super) fn lowered(source: &str) -> VerifiedLoweredProgram {
    let mut budget = anvl_semantic::AdmissionBudget::new(
        anvl_semantic::AdmissionLimits::new(10_000_000, 1_000_000, 256).unwrap(),
    );
    let program = anvl_elaborate::compile_source_with_admission(
        source.as_bytes(),
        anvl_runtime::TargetPointerWidth::W64,
        &mut budget,
    )
    .unwrap();
    let lowered = super::super::lower_and_verify(
        &program.program,
        host_target(),
        Limits::default(),
        NonZeroUsize::MIN,
    )
    .unwrap();
    if lowered.program.functions[lowered.program.entry as usize]
        .signature
        .parameters
        .is_empty()
    {
        let input = input([]);
        let reference = anvl_ssa::SsaInterpreter::new(&program.program, input.clone()).run();
        assert_eq!(
            crate::shared::interpret_with_input(&lowered, &input, ExecutionLimits::default())
                .unwrap(),
            reference
        );
    }
    lowered
}
const PRELUDE: &str = r#"
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <math.h>
#define CC __attribute__((sysv_abi))
extern const uint64_t anvl_native_function_count,anvl_native_functions[];
uint64_t anvl_argument_low(uint64_t n){(void)n;return 0;}
uint64_t anvl_argument_high(uint64_t n){(void)n;return 0;}
uint64_t anvl_argument_text(void){exit(94);}
void anvl_return_scalar(uint64_t t,uint64_t a,uint64_t b){(void)t;(void)a;(void)b;exit(91);}
void anvl_return_value(uint64_t t,uint64_t a){(void)t;(void)a;exit(92);}
void anvl_panic(uint64_t s,uint64_t t,uint64_t d,uint64_t p,uint64_t n){(void)s;(void)t;(void)d;(void)p;(void)n;exit(101);}
void anvl_out_of_memory(void){exit(102);}
uint64_t anvl_owned(uint64_t op,uint64_t a,uint64_t b,uint64_t c,uint64_t d,uint64_t e){(void)d;(void)e;if(op==9){memmove((void*)(uintptr_t)a,(void*)(uintptr_t)b,(size_t)c);return 0;}if(op==10){memset((void*)(uintptr_t)a,0,(size_t)b);return 0;}exit(93);}
double now(void){struct timespec t;timespec_get(&t,TIME_UTC);return (double)t.tv_sec+(double)t.tv_nsec*1e-9;}
"#;
fn prelude() -> String {
    format!("{PRELUDE}\n{}\n", include_str!("../native_numeric.h"))
}
mod bounds;
mod e7_v0;
mod inline;
mod ordinary;
mod simd;
mod storage;

#[cfg(target_os = "linux")]
#[test]
fn linux_worker_filter_matches_policy_and_shares_descriptor_checks() {
    let driver = include_str!("conformance/linux_filter.c").replace(
        "#include \"native_sandbox_linux.h\"",
        include_str!("../native_sandbox_linux.h"),
    );
    Driver::new(&[], &driver).success(&[]);
}
fn e7_source(name: &str) -> &'static str {
    match name {
        "fib" => {
            "module main;fn fib(n:u64,s:u64)->u64 !{panic}{if n<2_u64 {n+s}else{fib(n-1_u64,s)+fib(n-2_u64,s)}} fn main(n:u64,s:u64)->u64 !{panic}{fib(n,s)}"
        }
        "loop2" => {
            "module main;fn mul(x:u64,y:u64)->u64 !{panic}{x*y}fn add(x:u64,y:u64)->u64 !{panic}{x+y}fn main(n:u64,s:u64)->u64 !{panic}{var i=0_u64;var acc=0_u64;while i<n {acc=add(mul(acc&1048575_u64,31_u64),i^s);i=i+1_u64;};acc}"
        }
        "optret" => {
            "module main;fn opt(x:u64)->Option<u64> !{panic}{if (x&7_u64)==0_u64{Option::None}else{Option::Some(x*3_u64)}}fn main(n:u64,s:u64)->u64 !{panic}{var i=0_u64;var acc=0_u64;while i<n {let v=match opt(i^s){Option::Some(v)=>v,Option::None=>1_u64,};acc=acc+v;i=i+1_u64;};acc}"
        }
        "pairarg" => {
            "module main;fn dot(p:(u32,u32),k:u64)->u64 !{panic}{match p {(lo,hi)=>u64(lo)*k+u64(hi),}}fn main(n:u64,s:u64)->u64 !{panic}{var i=0_u64;var acc=0_u64;let k=s|3_u64;while i<n {let p=(u32::wrapping_from(i),u32::wrapping_from(i>>1_u64));acc=acc+dot(p,k);i=i+1_u64;};acc}"
        }
        "inout" => {
            "module main;fn bump(inout x:u64,i:u64,k:u64) !{panic}{x=x+i*k;}fn main(n:u64,s:u64)->u64 !{panic}{var i=0_u64;var x=0_u64;let k=s|3_u64;while i<n {bump(inout x,i,k);i=i+1_u64;};x}"
        }
        _ => unreachable!(),
    }
}
fn e7_answer(name: &str, n: u64) -> u64 {
    match name {
        "fib" => {
            let (mut a, mut b) = (0, 1);
            for _ in 0..n {
                (a, b) = (b, a + b);
            }
            a
        }
        "loop2" => (0..n).fold(0_u64, |acc, i| {
            ((acc & 0xfffff) * 31).checked_add(i).unwrap()
        }),
        "optret" => (0..n).map(|i| if i & 7 == 0 { 1 } else { i * 3 }).sum(),
        "pairarg" => (0..n)
            .map(|i| (i & 0xffffffff) * 3 + ((i >> 1) & 0xffffffff))
            .sum(),
        "inout" => 3 * n * (n - 1) / 2,
        _ => unreachable!(),
    }
}
#[test]
#[ignore = "isolated E7 laptop performance gate; run explicitly in release on both OSes"]
fn e7_v0_abi_gate() {
    let mut ratios = Vec::new();
    for name in ["fib", "loop2", "optret", "pairarg", "inout"] {
        let p = lowered(e7_source(name));
        let actual = compile(
            &p,
            &Options {
                verifier: true,
                ..Options::default()
            },
        )
        .unwrap();
        let baseline = e7_v0::object(name);
        let n = if name == "fib" { 35 } else { 50_000_000 };
        let want = e7_answer(name, n);
        let mut samples = Vec::new();
        for pad in [0, 16, 32, 48] {
            let driver = Driver::new(
                &[&baseline, actual.object_bytes()],
                &format!(
                    "{}\n__asm__(\".text\\n.p2align 4\\n.space {},0x90\\n\");\nextern uint64_t CC v0_entry(uint64_t,uint64_t);\nvoid CC v0_panic(uint64_t s){{fprintf(stderr,\"V0 panic %llu\\n\",(unsigned long long)s);exit(101);}}\nint main(void){{typedef uint64_t(CC *Fn)(uint64_t,uint64_t);Fn fs[2]={{v0_entry,(Fn)(uintptr_t)anvl_native_functions[{}]}};double best[2]={{1e9,1e9}};for(unsigned it=0;it<16;++it){{for(unsigned j=0;j<2;++j){{unsigned k=(j+it)%2;double t=now();uint64_t r=fs[k]({}ULL,0);double dt=now()-t;if(r!={}ULL)return 3;if(it&&dt<best[k])best[k]=dt;}}}}printf(\"%.9f %.9f\\n\",best[0],best[1]);return 0;}}",
                    prelude(),
                    pad,
                    p.program.entry,
                    n,
                    want
                ),
            );
            for process in 0..5 {
                let out = driver.success(&[]);
                let t = out
                    .split_whitespace()
                    .map(|v| v.parse::<f64>().unwrap())
                    .collect::<Vec<_>>();
                assert_eq!(t.len(), 2);
                assert!(t[0] > 0.0 && t[1] > 0.0);
                samples.push(t[1] / t[0]);
                println!(
                    "E7 {name} pad={pad} process={process} V0_ms={:.3} native_ms={:.3} ratio={:.6}",
                    t[0] * 1e3,
                    t[1] * 1e3,
                    t[1] / t[0]
                );
            }
        }
        samples.sort_by(f64::total_cmp);
        let median = (samples[9] + samples[10]) / 2.0;
        ratios.push(median);
        println!("E7 {name} median ratio={median:.6}");
    }
    let geomean = (ratios.iter().map(|v| v.ln()).sum::<f64>() / ratios.len() as f64).exp();
    println!("E7 geomean={geomean:.6}");
    assert!(geomean <= 1.10, "E7 ABI gate {geomean:.6} exceeds 1.10");
}
#[test]
fn generated_signature_shapes_match_independent_c_callers_and_callbacks() {
    // Each prefix crosses a different integer/float register and stack boundary.
    let shapes = [
        ("u8", "255_u8", vec!["uint64_t"], vec!["==255"]),
        ("i8", "~127_i8", vec!["uint64_t"], vec!["==UINT64_MAX-127"]),
        ("u16", "65535_u16", vec!["uint64_t"], vec!["==65535"]),
        (
            "i16",
            "~32767_i16",
            vec!["uint64_t"],
            vec!["==UINT64_MAX-32767"],
        ),
        (
            "u32",
            "4294967295_u32",
            vec!["uint64_t"],
            vec!["==4294967295ULL"],
        ),
        (
            "i32",
            "~2147483647_i32",
            vec!["uint64_t"],
            vec!["==UINT64_MAX-2147483647"],
        ),
        (
            "u64",
            "18446744073709551615_u64",
            vec!["uint64_t"],
            vec!["==UINT64_MAX"],
        ),
        (
            "i64",
            "~9223372036854775807_i64",
            vec!["uint64_t"],
            vec!["==0x8000000000000000ULL"],
        ),
        (
            "u128",
            "170141183460469231750134047789593657343_u128",
            vec!["uint64_t", "uint64_t"],
            vec!["==UINT64_MAX", "==0x8000000000000000ULL"],
        ),
        (
            "i128",
            "~170141183460469231731687303715884105727_i128",
            vec!["uint64_t", "uint64_t"],
            vec!["==0", "==0x8000000000000000ULL"],
        ),
        (
            "f32",
            "-0.0_f32",
            vec!["float"],
            vec!["==0.0f&&signbit({p})"],
        ),
        ("f64", "1.5_f64", vec!["double"], vec!["==1.5"]),
        ("char", "'🦀'", vec!["uint64_t"], vec!["==0x1f980"]),
        ("bool", "true", vec!["uint64_t"], vec!["==1"]),
        ("unit", "()", vec![], vec![]),
        (
            "(u32,u32)",
            "(4294967295_u32,7_u32)",
            vec!["uint64_t", "uint64_t"],
            vec!["==4294967295ULL", "==7"],
        ),
        (
            "Option<u64>",
            "Option::Some(18446744073709551615_u64)",
            vec!["uint64_t", "uint64_t"],
            vec!["==0", "==UINT64_MAX"],
        ),
        (
            "R",
            "R {a:3_u64,b:4_u64,c:5_u64}",
            vec!["const uint64_t*"],
            vec!["[0]==3&&{p}[1]==4&&{p}[2]==5&&((uintptr_t){p}%8)==0"],
        ),
        (
            "[u64;3]",
            "[3_u64,4_u64,5_u64]",
            vec!["const uint64_t*"],
            vec!["[0]==3&&{p}[1]==4&&{p}[2]==5&&((uintptr_t){p}%8)==0"],
        ),
        (
            "[u128;2]",
            "[1_u128,18446744073709551616_u128]",
            vec!["const uint64_t*"],
            vec!["[0]==1&&{p}[1]==0&&{p}[2]==0&&{p}[3]==1&&((uintptr_t){p}%16)==0"],
        ),
    ];

    // Pin each C argument width before zip can silently discard a lane.
    let lanes = [1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 0, 2, 2, 1, 1, 1];
    assert_eq!(shapes.each_ref().map(|s| s.2.len()), lanes);
    assert_eq!(shapes.each_ref().map(|s| s.3.len()), lanes);

    for n in 0..=shapes.len() {
        let parameters = shapes[..n]
            .iter()
            .enumerate()
            .map(|(i, x)| format!("a{i}:{}", x.0))
            .collect::<Vec<_>>()
            .join(",");
        let types = shapes[..n]
            .iter()
            .map(|x| x.0)
            .collect::<Vec<_>>()
            .join(",");
        let values = shapes[..n]
            .iter()
            .map(|x| x.1)
            .collect::<Vec<_>>()
            .join(",");
        let source = format!(
            "module main;struct R {{a:u64,b:u64,c:u64,}}fn callee({parameters})->(u64,f64){{(7_u64,1.5_f64)}}fn invoke(f:fn({types})->(u64,f64))->(u64,f64){{f({values})}}fn main()->bool{{invoke(callee)==(7_u64,1.5_f64)}}"
        );
        let mut cs = Vec::new();
        let mut checks = Vec::new();
        for shape in &shapes[..n] {
            for (ty, check) in shape.2.iter().zip(&shape.3) {
                let name = format!("p{}", cs.len());
                cs.push(format!("{ty} {name}"));
                checks.push(format!("({name}{})", check.replace("{p}", &name)));
            }
        }
        let p = lowered(&source);
        let id = p
            .program
            .functions
            .iter()
            .position(|f| {
                f.signature.parameters.len() == 1
                    && f.signature.parameters[0]
                        .0
                        .aggregate_id()
                        .is_some_and(|id| p.program.layouts[id as usize].callable.is_some())
            })
            .unwrap();
        let support = format!(
            r#"{}
struct Pair {{uint64_t a;double b;}};
static unsigned calls;
struct Pair CC callback({}) {{
    if (++calls != 1) {{fprintf(stderr,"shape {n} repeated callback\n"); exit(9);}}
    {}
    struct Pair r={{11,-2.5}};
    return r;
}}
int main(void) {{
    typedef struct Pair(CC*Invoke)(uint64_t);
    struct Pair r=((Invoke)(uintptr_t)anvl_native_functions[{id}])((uint64_t)(uintptr_t)callback);
    if (calls != 1) {{fprintf(stderr,"shape {n} missing callback\n"); return 8;}}
    return r.a!=11 || r.b!=-2.5;
}}"#,
            prelude(),
            if cs.is_empty() {
                "void".into()
            } else {
                cs.join(",")
            },
            checks
                .iter()
                .enumerate()
                .map(|(i, c)| format!(
                    "if(!{c}){{fprintf(stderr,\"shape {n} lane {i} failed\\n\");exit(7);}} "
                ))
                .collect::<String>()
        );
        for optimization in [Optimization::None, Optimization::Speed] {
            let artifact = compile(
                &p,
                &Options {
                    optimization,
                    verifier: true,
                    ..Options::default()
                },
            )
            .unwrap();
            Driver::new(&[artifact.object_bytes()], &support).success(&[]);
        }
    }
}
const INTEGER_MODEL: &str = r#"
extern void CC primitive_probe(uint64_t,uint64_t,uint64_t,uint64_t,uint64_t*);
uint64_t expected(uint64_t a,uint64_t b,uint64_t *validity){
 const uint64_t range=UINT64_C(1)<<BITS,mask=range-1,half=range/2;
 int64_t x=SIGNED&&a>=half?(int64_t)a-(int64_t)range:(int64_t)a;
 int64_t y=SIGNED&&b>=half?(int64_t)b-(int64_t)range:(int64_t)b;
 int64_t low=SIGNED?-(int64_t)half:0,high=SIGNED?(int64_t)half-1:(int64_t)mask;
 int valid=1;int64_t r=0;
 switch(OP){
 case 0:r=x+y;valid=r>=low&&r<=high;break;
 case 1:r=x-y;valid=r>=low&&r<=high;break;
 case 2:r=x*y;valid=r>=low&&r<=high;break;
 case 3:case 4:valid=y!=0&&!(SIGNED&&x==low&&y==-1);if(valid)r=OP==3?x/y:x%y;break;
 case 5:r=(int64_t)(a&b);break;case 6:r=(int64_t)(a|b);break;case 7:r=(int64_t)(a^b);break;
 case 8:valid=b<BITS;if(valid)r=(int64_t)(a<<b);break;
 case 9:valid=b<BITS;if(valid)r=(int64_t)(x<0?(~((~a&mask)>>b)&mask):(a>>b));break;
 case 32:r=-x;valid=x!=low;break;case 33:r=(int64_t)(~a&mask);break;case 10:r=x==y;break;case 11:r=x!=y;break;case 12:r=x<y;break;case 13:r=x<=y;break;case 14:r=x>y;break;case 15:r=x>=y;break;
 default:abort();}
 *validity=(uint64_t)valid;return valid?((uint64_t)r&mask):0;
}
int main(int argc,char**argv){if(argc!=3)return 2;uint64_t start=strtoull(argv[1],0,10),end=strtoull(argv[2],0,10);if(end>(UINT64_C(1)<<BITS)||start>end)return 2;
 for(uint64_t a=start;a<end;++a)for(uint64_t b=0;b<(OP>=32?1:(UINT64_C(1)<<BITS));++b){uint64_t valid,want=expected(a,b,&valid),got[3];primitive_probe(a,0,b,0,got);if(want!=got[0]||got[1]||got[2]!=valid){fprintf(stderr,"mismatch bits=%u sign=%u op=%u a=%llu b=%llu want=%llx got=%llx\n",BITS,SIGNED,OP,(unsigned long long)a,(unsigned long long)b,(unsigned long long)want,(unsigned long long)got[0]);return 3;}}
 return 0;}
"#;
fn exhaustive_integer_pairs(bits: u8, optimization: Optimization) {
    let operations = [
        "+", "-", "*", "/", "%", "&", "|", "^", "<<", ">>", "==", "!=", "<", "<=", ">", ">=",
    ];
    for signed in [false, true] {
        for (code, op) in operations.iter().enumerate() {
            let ty = format!("{}{bits}", if signed { "i" } else { "u" });
            let result = if code >= 10 { "bool" } else { &ty };
            let p = lowered(&format!(
                "module main;fn main(x:{ty},y:{ty})->{result} !{{panic}}{{x{op}y}}"
            ));
            let object = super::codegen::primitive_probe(&p, optimization);
            let support = format!(
                "{}\n#define BITS {bits}\n#define SIGNED {}\n#define OP {code}\n{INTEGER_MODEL}",
                prelude(),
                u8::from(signed)
            );
            let driver = Driver::new(&[&object], &support);
            let range = 1_u32 << bits;
            let batch = if bits == 8 { 256 } else { 1024 };
            for start in (0..range).step_by(batch) {
                driver.success(&[
                    start.to_string(),
                    (start + batch as u32).min(range).to_string(),
                ]);
            }
            println!(
                "exhaustive {ty} {op}: {} operand pairs",
                u64::from(range) * u64::from(range)
            );
        }
    }
}
#[test]
fn exhaustive_byte_operand_pairs() {
    exhaustive_integer_pairs(8, Optimization::Speed);
    exhaustive_integer_pairs(8, Optimization::None);
}
#[test]
#[ignore = "exhaustive 16-bit cross products; bounded child batches, run explicitly on both OSes"]
fn exhaustive_word_operand_pairs() {
    exhaustive_integer_pairs(16, Optimization::Speed);
}
#[test]
#[ignore = "exhaustive unoptimized 16-bit cross products; bounded child batches, run on both OSes"]
fn exhaustive_word_operand_pairs_without_optimization() {
    exhaustive_integer_pairs(16, Optimization::None);
}

fn runtime_fixture(file: &str, from: &str, to: &str) -> Vec<u8> {
    let directory = std::env::temp_dir().canonicalize().unwrap().join(format!(
        "anvl-conformance-runtime-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&directory).unwrap();
    let output = directory.join("runtime.o");
    let holder = Driver {
        directory: directory.clone(),
        executable: output.clone(),
    };
    for (name, source) in [
        ("native_runtime.c", include_str!("../native_runtime.c")),
        ("native_numeric.h", include_str!("../native_numeric.h")),
        (
            "native_aggregate_runtime.h",
            include_str!("../native_aggregate_runtime.h"),
        ),
        (
            "native_owned_runtime.h",
            include_str!("../native_owned_runtime.h"),
        ),
        (
            "native_sandbox_linux.h",
            include_str!("../native_sandbox_linux.h"),
        ),
    ] {
        let source = if name == file {
            assert_eq!(
                source.matches(from).count(),
                1,
                "mutation must have exactly one site"
            );
            source.replacen(from, to, 1)
        } else {
            source.into()
        };
        fs::write(directory.join(name), source).unwrap();
    }
    let sdk = crate::dev_sdk::Sdk::admit(
        host_target().triple(),
        std::path::Path::new(env!("ANVL_NATIVE_RUST_SYSROOT")),
    )
    .unwrap();
    sdk.compile_runtime(&directory.join("native_runtime.c"), &output)
        .unwrap();
    let bytes = fs::read(output).unwrap();
    drop(holder);
    bytes
}
fn input(
    arguments: impl IntoIterator<Item = anvl_runtime::RuntimeValue>,
) -> anvl_runtime::MachineInput {
    anvl_runtime::MachineInput::new(arguments, [], [], anvl_runtime::MachineLimits::generous())
        .unwrap()
        .with_sufficient_resources()
}
#[test]
fn native_text_entry_preserves_bytes_across_allocation_and_repeated_calls() {
    use anvl_runtime::{Outcome, RuntimeValue};
    let p = lowered(r#"module main;fn main(src:text)->text !{alloc,panic}{text::concat(src,"!")}"#);
    let linked = compile(&p, &Options::default())
        .unwrap()
        .link(NonZeroUsize::MIN)
        .unwrap();
    let run = |s: &str| linked.execute(&input([RuntimeValue::Text(s.into())]));
    for s in ["", "a\0é🦀", &"🦀".repeat(16_384)] {
        let result = run(s).unwrap();
        assert_eq!(
            result.observation.outcome(),
            Some(&Outcome::Return(RuntimeValue::Text(format!("{s}!").into())))
        );
    }
    assert!(matches!(
        run(&"a".repeat(65_537)),
        Err(NativeError::Unsupported(
            "native text input exceeds 65536 bytes"
        ))
    ));
    assert!(matches!(
        linked.execute(&input([RuntimeValue::Bool(false)])),
        Err(NativeError::Protocol("entry text validity"))
    ));
}
#[test]
fn validated_entry_reuses_scalar_count_and_direct_ascii_indices() {
    use anvl_runtime::{Outcome, RuntimeValue};
    let p = lowered(
        r#"module main; fn main(src:text) -> bool {
            text::scalar_count(src) == 3_usize &&
            text::scalar_at(src, 2_usize) == Option::Some('z') &&
            text::scalar_at(src, 3_usize) == Option::None &&
            text::scalar_at(src, 18446744073709551615_usize) == Option::None &&
            text::scalar_at(src, 0_usize) == Option::Some('a')
        }"#,
    );
    // START must still decode all three scalars. Reject a repeated scan of
    // the ASCII input or a second count of the multi-byte input.
    let runtime = runtime_fixture(
        "native_owned_runtime.h",
        "uint32_t scalar=bytes[i++];",
        "static unsigned seen; if ((count || length==3) && ++seen>3) infrastructure(36);
         uint32_t scalar=bytes[i++];",
    );
    let linked = compile(&p, &Options::default())
        .unwrap()
        .link_test_runtime(&runtime)
        .unwrap();
    for (s, expected) in [("a\0z", true), ("a🦀z", true), ("aé", false), ("", false)] {
        let result = linked
            .execute(&input([RuntimeValue::Text(s.into())]))
            .unwrap();
        assert_eq!(
            result.observation.outcome(),
            Some(&Outcome::Return(RuntimeValue::Bool(expected))),
            "{s:?}"
        );
    }
}
#[test]
fn native_text_scalar_interleaved_scans_decode_linear_work() {
    use anvl_runtime::{Outcome, RuntimeValue};
    let p = lowered(&format!(
        r#"module main;
        fn main() -> bool !{{panic}} {{
            let a = "{}";
            let b = "{}";
            var i = 0_usize;
            while i < 64_usize {{
                if text::scalar_at(a, i) != Option::Some('🦀') ||
                   text::scalar_at(b, i) != Option::Some('é') ||
                   text::scalar_at(a, i) != Option::Some('🦀') {{ return false; }};
                i = i + 1_usize;
                if text::scalar_at(a, i) != Option::Some('a') ||
                   text::scalar_at(b, i) != Option::Some('水') {{ return false; }};
                i = i + 1_usize;
            }};
            text::scalar_at(a, i) == Option::None &&
            text::scalar_at(b, 18446744073709551615_usize) == Option::None &&
            text::scalar_count(a) == 64_usize &&
            text::scalar_at(a, 0_usize) == Option::Some('🦀') &&
            text::scalar_at(b, 1_usize) == Option::Some('水')
        }}"#,
        "🦀a".repeat(32),
        "é水".repeat(32),
    ));
    // Allow two decodes per scalar plus rewinds. Restarting each lookup
    // decodes over 4,000 scalars even without the repeated reads.
    let bytes = runtime_fixture(
        "native_owned_runtime.h",
        "uint32_t scalar=bytes[i++];",
        "static unsigned decoded; if (!count && ++decoded>260) infrastructure(36);
         uint32_t scalar=bytes[i++];",
    );
    let result = compile(&p, &Options::default())
        .unwrap()
        .link_test_runtime(&bytes)
        .unwrap()
        .execute(&input([]))
        .unwrap();
    assert_eq!(
        result.observation.outcome(),
        Some(&Outcome::Return(RuntimeValue::Bool(true)))
    );
}
#[test]
fn native_text_reads_far_apart_start_at_a_mark() {
    use anvl_runtime::{Outcome, RuntimeValue};
    // Four long texts are read in turn. One is freed halfway and replaced by a
    // text of the same size, which must not inherit its marks.
    let pieces = ["a🦀é水", "z", "é", "水b"];
    let (replaced, copies, reads, width) = ("🦀水éa", 512, 2000, 2100);
    let p = lowered(&format!(
        r#"module main;
        fn grow(piece: text) -> text !{{alloc, panic}} {{
            var t = text::concat(piece, "");
            var n = 1_usize;
            while n < {copies}_usize {{ t = text::concat(t, t); n = n * 2_usize; }};
            take t
        }}
        fn code(t: text, at: usize) -> u64 !{{panic}} {{
            match text::scalar_at(t, at) {{ Option::Some(c) => u64(u32(c)), Option::None => 7_u64, }}
        }}
        fn main() -> u64 !{{alloc, panic}} {{
            var a = grow("{}"); let b = grow("{}"); let c = grow("{}"); let d = grow("{}");
            var total = 0_u64; var at = 0_usize; var i = 0_usize;
            while i < {reads}_usize {{
                if i == {reads}_usize / 2_usize {{ a = "short"; a = grow("{replaced}"); }};
                let turn = i % 4_usize;
                let found = if turn == 0_usize {{ code(a, at) }} else if turn == 1_usize {{ code(b, at) }}
                    else if turn == 2_usize {{ code(c, at) }} else {{ code(d, at) }};
                total = (total * 31_u64 + found) % 1000003_u64;
                at = (at * 1021_usize + 617_usize) % {width}_usize;
                i = i + 1_usize;
            }};
            total
        }}"#,
        pieces[0], pieces[1], pieces[2], pieces[3],
    ));
    let long = |piece: &str| piece.repeat(copies).chars().collect::<Vec<_>>();
    let mut texts = pieces.map(long);
    let (mut total, mut at) = (0_u64, 0);
    for i in 0..reads {
        if i == reads / 2 {
            texts[0] = long(replaced);
        }
        let found = texts[i % 4].get(at).map_or(7, |c| u64::from(u32::from(*c)));
        total = (total * 31 + found) % 1_000_003;
        at = (at * 1021 + 617) % width;
    }
    // Placing the marks and skipping from them passes 12,820 blocks of 16 bytes
    // in a separate model. Walking from the start each time passes about 170,000.
    let bytes = runtime_fixture(
        "native_owned_runtime.h",
        "n-=starts;i+=16;",
        "static unsigned blocks; if (++blocks>13000) infrastructure(36);
         n-=starts;i+=16;",
    );
    let result = compile(&p, &Options::default())
        .unwrap()
        .link_test_runtime(&bytes)
        .unwrap()
        .execute(&input([]))
        .unwrap();
    assert_eq!(
        result.observation.outcome(),
        Some(&Outcome::Return(RuntimeValue::Unsigned {
            width: anvl_runtime::IntegerWidth::W64,
            value: u128::from(total)
        }))
    );
}
#[test]
fn native_slices_find_both_ends_from_a_mark() {
    use anvl_runtime::{Outcome, RuntimeValue};
    let (piece, copies, words) = ("a🦀é水b", 512_usize, 500_usize);
    let p = lowered(&format!(
        r#"module main;
        fn grow(piece: text) -> text !{{alloc, panic}} {{
            var t = text::concat(piece, "");
            var n = 1_usize;
            while n < {copies}_usize {{ t = text::concat(t, t); n = n * 2_usize; }};
            take t
        }}
        fn weigh(got: Option<text>) -> u64 !{{panic}} {{
            match got {{
                Option::Some(t) => {{
                    let second = match text::scalar_at(t, 1) {{ Option::Some(c) => u64(u32(c)), Option::None => 1, }};
                    u64(text::byte_len(t)) * 7 + second
                }},
                Option::None => 5,
            }}
        }}
        fn main() -> u64 !{{alloc, panic}} {{
            let t = grow("{piece}");
            var total = 0_u64; var at = 0_usize;
            for i in 0..{words}_usize {{
                // Every seventh one ends before it starts.
                let end = if i % 7 == 0 && at > 0 {{ at - 1 }} else {{ at + i % 9 }};
                total = (total * 31 + weigh(text::slice(t, at, end))) % 1000003;
                at = (at * 1021 + 617) % 2570;
            }};
            total
        }}"#
    ));
    let all = piece.repeat(copies).chars().collect::<Vec<_>>();
    let (mut total, mut at) = (0_u64, 0);
    for i in 0..words {
        let end = if i % 7 == 0 && at > 0 {
            at - 1
        } else {
            at + i % 9
        };
        let weight = all.get(at..end).map_or(5, |word| {
            let bytes = word.iter().map(|c| c.len_utf8() as u64).sum::<u64>();
            bytes * 7 + word.get(1).map_or(1, |c| u64::from(u32::from(*c)))
        });
        total = (total * 31 + weight) % 1_000_003;
        at = (at * 1021 + 617) % 2570;
    }
    // Finding a position passes at most 13 blocks of 16 bytes from a mark. From the
    // beginning it would pass 175 on average, over 200,000 in all.
    let bytes = runtime_fixture(
        "native_owned_runtime.h",
        "n-=starts;i+=16;",
        "static unsigned blocks; if (++blocks>20000) infrastructure(36);
         n-=starts;i+=16;",
    );
    let result = compile(&p, &Options::default())
        .unwrap()
        .link_test_runtime(&bytes)
        .unwrap()
        .execute(&input([]))
        .unwrap();
    assert_eq!(
        result.observation.outcome(),
        Some(&Outcome::Return(RuntimeValue::Unsigned {
            width: anvl_runtime::IntegerWidth::W64,
            value: u128::from(total)
        }))
    );
}
#[test]
fn native_text_scalar_forgets_reused_heap_addresses() {
    use anvl_runtime::{Outcome, RuntimeValue};
    let p = lowered(
        r#"module main;
        fn first() -> bool !{alloc} {
            let s = text::clone("🦀a");
            text::scalar_at(s, 0_usize) == Option::Some('🦀')
        }
        fn main() -> bool !{alloc} {
            if !first() { return false; };
            let t = text::clone("a🦀");
            text::scalar_at(t, 1_usize) == Option::Some('🦀')
        }"#,
    );
    // Both clones use the same storage. Byte four starts a scalar only in
    // the first clone. Keep the runtime's allocation and live-object checks.
    let bytes = runtime_fixture(
        "native_aggregate_runtime.h",
        r#"#include "native_owned_runtime.h""#,
        r#"static unsigned char slot[5];
        #define malloc(n) ((n)==sizeof slot ? slot : NULL)
        #define free(p) ((void)(p))
        #include "native_owned_runtime.h"
        #undef free
        #undef malloc"#,
    );
    let result = compile(&p, &Options::default())
        .unwrap()
        .link_test_runtime(&bytes)
        .unwrap()
        .execute(&input([]))
        .unwrap();
    assert_eq!(result.observation.allocation_events().len(), 2);
    assert_eq!(
        result.observation.outcome(),
        Some(&Outcome::Return(RuntimeValue::Bool(true)))
    );
}
#[test]
fn runtime_mutations_detect_missing_duplicate_drops_rounding_and_panic_effects() {
    let p = lowered("module main;fn main()->u64 !{alloc,panic}{let b=box(7_u64);7_u64}");
    let artifact = compile(
        &p,
        &Options {
            verifier: true,
            ..Options::default()
        },
    )
    .unwrap();
    let machine = input([]);
    assert!(
        artifact
            .link(NonZeroUsize::MIN)
            .unwrap()
            .execute(&machine)
            .is_ok()
    );
    for replacement in [
        "if (op==OWN_DROP) {return 0;}",
        "if (op==OWN_DROP) {owned_drop(a,(unsigned char *)(uintptr_t)b);owned_drop(a,(unsigned char *)(uintptr_t)b);return 0;}",
    ] {
        let bytes = runtime_fixture(
            "native_owned_runtime.h",
            "if (op==OWN_DROP) {owned_drop(a,(unsigned char *)(uintptr_t)b);return 0;}",
            replacement,
        );
        assert!(
            matches!(
                artifact
                    .link_test_runtime(&bytes)
                    .unwrap()
                    .execute(&machine),
                Err(NativeError::Protocol(_))
            ),
            "native live-object oracle must catch drop mutation"
        );
    }
    let p = lowered("module main;fn main(x:f64)->i64 !{panic}{i64::round_from(x)}");
    let artifact = compile(
        &p,
        &Options {
            verifier: true,
            ..Options::default()
        },
    )
    .unwrap();
    let machine = input([anvl_runtime::RuntimeValue::Float64(2.5_f64.to_bits())]);
    let right = artifact
        .link(NonZeroUsize::MIN)
        .unwrap()
        .execute(&machine)
        .unwrap();
    let bytes = runtime_fixture("native_numeric.h", "x=round(x);", "x=nearbyint(x);");
    let wrong = artifact
        .link_test_runtime(&bytes)
        .unwrap()
        .execute(&machine)
        .unwrap();
    assert_ne!(right.observation, wrong.observation);
    let p = lowered("module main;fn main() !{panic}{panic(\"stop\");}");
    let artifact = compile(
        &p,
        &Options {
            verifier: true,
            ..Options::default()
        },
    )
    .unwrap();
    let machine = input([]);
    let right = artifact
        .link(NonZeroUsize::MIN)
        .unwrap()
        .execute(&machine)
        .unwrap();
    let bytes = runtime_fixture(
        "native_runtime.c",
        "    if (tag > UINT32_MAX",
        "    (void)owned_request(0,1);\n    if (tag > UINT32_MAX",
    );
    let wrong = artifact
        .link_test_runtime(&bytes)
        .unwrap()
        .execute(&machine)
        .unwrap();
    assert_ne!(
        right.observation, wrong.observation,
        "an allocation at panic exit must change the recorded observation"
    );
}
#[test]
fn adapter_mutations_detect_missing_nan_canonicalization_and_narrow_extension() {
    use super::codegen::{TestFault, with_fault};
    let p = lowered("module main;fn main(x:f64)->f64 {x/x}");
    let machine = input([anvl_runtime::RuntimeValue::Float64(0)]);
    let right = compile(
        &p,
        &Options {
            verifier: true,
            ..Options::default()
        },
    )
    .unwrap()
    .link(NonZeroUsize::MIN)
    .unwrap()
    .execute(&machine)
    .unwrap();
    let wrong = with_fault(TestFault::OmitNaN, || {
        compile(
            &p,
            &Options {
                verifier: true,
                ..Options::default()
            },
        )
        .unwrap()
        .link(NonZeroUsize::MIN)
        .unwrap()
        .execute(&machine)
        .unwrap()
    });
    assert_ne!(right.observation, wrong.observation);
    let p = lowered(
        "module main;fn target(x:i8)->u64 {0_u64}fn invoke(f:fn(i8)->u64)->u64 {f(~127_i8)}fn main()->u64 {invoke(target)}",
    );
    let id = p
        .program
        .functions
        .iter()
        .position(|f| {
            f.signature.parameters.len() == 1
                && f.signature.parameters[0].0.aggregate_id().is_some()
        })
        .unwrap();
    let support = format!(
        "{}\nuint64_t CC callback(uint64_t x){{return x;}}int main(void){{typedef uint64_t(CC*Fn)(uint64_t);uint64_t x=((Fn)(uintptr_t)anvl_native_functions[{id}])((uint64_t)(uintptr_t)callback);return x==UINT64_MAX-127?0:7;}}",
        prelude()
    );
    let right = compile(
        &p,
        &Options {
            verifier: true,
            ..Options::default()
        },
    )
    .unwrap();
    Driver::new(&[right.object_bytes()], &support).success(&[]);
    let wrong = with_fault(TestFault::ZeroExtend, || {
        compile(
            &p,
            &Options {
                verifier: true,
                ..Options::default()
            },
        )
        .unwrap()
    });
    assert_eq!(
        Driver::new(&[wrong.object_bytes()], &support)
            .run(&[])
            .status
            .code(),
        Some(7)
    );
}
#[test]
fn float_specials_signed_zero_subnormals_payloads_and_comparisons() {
    for (ty, c_ty, bits, canonical, words) in [
        (
            "f32",
            "float",
            32,
            0x7fc00000_u64,
            vec![
                0_u64, 0x80000000, 1, 0x80000001, 0x007fffff, 0x00800000, 0x7f7fffff, 0xff7fffff,
                0x7f800000, 0xff800000, 0x7fc12345, 0xffc01234, 0x7f800001, 0x3fc00000, 0xc0200000,
            ],
        ),
        (
            "f64",
            "double",
            64,
            0x7ff8000000000000_u64,
            vec![
                0_u64,
                0x8000000000000000,
                1,
                0x8000000000000001,
                0x000fffffffffffff,
                0x0010000000000000,
                0x7fefffffffffffff,
                0xffefffffffffffff,
                0x7ff0000000000000,
                0xfff0000000000000,
                0x7ff8123456789abc,
                0xfff8000000001234,
                0x7ff0000000000001,
                0x3ff8000000000000,
                0xc004000000000000,
            ],
        ),
    ] {
        for (op, unary, comparison) in [
            ("+", false, false),
            ("-", false, false),
            ("*", false, false),
            ("/", false, false),
            ("-", true, false),
            ("==", false, true),
            ("!=", false, true),
            ("<", false, true),
            ("<=", false, true),
            (">", false, true),
            (">=", false, true),
        ] {
            let params = if unary {
                format!("x:{ty}")
            } else {
                format!("x:{ty},y:{ty}")
            };
            let expr = if unary {
                "-x".to_string()
            } else {
                format!("x{op}y")
            };
            let result = if comparison { "bool" } else { ty };
            let p = lowered(&format!(
                "module main;fn main({params})->{result} {{{expr}}}"
            ));
            let word_ty = format!("uint{bits}_t");
            let array = words
                .iter()
                .map(|x| format!("0x{x:x}ULL"))
                .collect::<Vec<_>>()
                .join(",");
            let params = if unary {
                c_ty.to_string()
            } else {
                format!("{c_ty},{c_ty}")
            };
            let expr = if unary {
                "-a".to_string()
            } else {
                format!("a{op}b")
            };
            let call = if unary { "fn(a)" } else { "fn(a,b)" };
            let comparison_code = if comparison {
                format!("uint64_t want={expr};uint64_t got={call};if(got!=want)return 4;")
            } else {
                format!(
                    "{c_ty} want={expr};{c_ty} got={call};{word_ty} w,g;memcpy(&w,&want,sizeof(w));memcpy(&g,&got,sizeof(g));if(isnan(want))w=0x{canonical:x}ULL;if(w!=g){{fprintf(stderr,\"float mismatch w=%llx g=%llx\\n\",(unsigned long long)w,(unsigned long long)g);return 5;}}"
                )
            };
            let result = if comparison { "uint64_t" } else { c_ty };
            let support = format!(
                "{}\n#include <fenv.h>\n#include <xmmintrin.h>\nint main(void){{fesetround(FE_TONEAREST);_mm_setcsr((_mm_getcsr()&~0xe040u)|0x1f80u);typedef {result}(CC*Fn)({params});Fn fn=(Fn)(uintptr_t)anvl_native_functions[{}];{word_ty} words[]={{{array}}};for(unsigned i=0;i<{};++i)for(unsigned j=0;j<{};++j){{{c_ty} a,b;memcpy(&a,&words[i],sizeof(a));memcpy(&b,&words[j],sizeof(b));{} {comparison_code}}}return 0;}}",
                prelude(),
                p.program.entry,
                words.len(),
                if unary { 1 } else { words.len() },
                if unary { "(void)b;" } else { "" }
            );
            for optimization in [Optimization::None, Optimization::Speed] {
                let artifact = compile(
                    &p,
                    &Options {
                        optimization,
                        verifier: true,
                        ..Options::default()
                    },
                )
                .unwrap();
                Driver::new(&[artifact.object_bytes()], &support).success(&[]);
            }
        }
    }
}
#[test]
#[ignore = "unapproved ordinary-recording experiment; test runtime only, production remains full"]
fn ordinary_recording_spike() {
    let original = r#"static uint64_t owned_request(uint64_t operation,uint64_t extent) {
    if (operation>8 || operation==7 || allocation_ordinal>UINT64_MAX/2) infrastructure(35);
    put64(report,allocation_ordinal);put32(report+8,(uint32_t)operation);
    put32(report+12,(uint32_t)(operation&1));put64(report+16,extent);
    send_report(24,ALLOC_REQUEST);
    uint32_t length=response(ALLOC_RESPONSE);
    if (length!=16 || get64(report)!=allocation_ordinal || get32(report+8)>1 || get32(report+12)) infrastructure(35);
    uint64_t receipt=(allocation_ordinal<<1)|get32(report+8);
    ++allocation_ordinal;return receipt;
}"#;
    // Sufficient-resource, no-host benchmark only. Other authority/admission and
    // physical allocation bounds are the same; replay/failure remains full-only.
    let replacement = "static uint64_t owned_request(uint64_t operation,uint64_t extent) {if(operation>8||allocation_ordinal>UINT64_MAX/2)infrastructure(35);(void)extent;return (allocation_ordinal++<<1)|1;}";
    let runtime = runtime_fixture("native_owned_runtime.h", original, replacement);
    let p = lowered(
        "module main;fn main(n:u64)->u64 !{alloc,panic}{var i=0_u64;var total=0_u64;while i<n {let value=box(i);total=total+unbox(take value);i=i+1_u64;};total}",
    );
    let artifact = compile(
        &p,
        &Options {
            verifier: true,
            ..Options::default()
        },
    )
    .unwrap();
    let full = artifact.link(NonZeroUsize::MIN).unwrap();
    let ordinary = artifact.link_test_runtime(&runtime).unwrap();
    for n in [1000_u64, 10000] {
        let machine = input([anvl_runtime::RuntimeValue::Unsigned {
            width: anvl_runtime::IntegerWidth::W64,
            value: n as u128,
        }]);
        let mut times: [Vec<f64>; 4] = std::array::from_fn(|_| Vec::new());
        for sample in 0..8 {
            let mut records = Vec::new();
            for i in 0..2 {
                let level = (i + sample) % 2;
                let execution = if level == 0 {
                    full.execute(&machine)
                } else {
                    ordinary.execute(&machine)
                }
                .unwrap();
                assert_eq!(
                    execution.observation.outcome(),
                    Some(&anvl_runtime::Outcome::Return(
                        anvl_runtime::RuntimeValue::Unsigned {
                            width: anvl_runtime::IntegerWidth::W64,
                            value: (n * (n - 1) / 2) as u128
                        }
                    ))
                );
                if sample > 0 {
                    times[level * 2].push(execution.kernel_time.as_secs_f64());
                    times[level * 2 + 1].push(execution.wall_time.as_secs_f64());
                }
                records.push(execution.observation);
            }
            assert_eq!(records[0].outcome(), records[1].outcome());
        }
        for row in &mut times {
            row.sort_by(f64::total_cmp);
        }
        println!(
            "recording allocations={n} full_kernel_ms={:.3} full_child_ms={:.3} local_kernel_ms={:.3} local_child_ms={:.3}",
            times[0][3] * 1e3,
            times[1][3] * 1e3,
            times[2][3] * 1e3,
            times[3][3] * 1e3
        );
    }
}
#[test]
fn e7_aot_control_checksums() {
    for name in ["fib", "loop2", "optret", "pairarg", "inout"] {
        let p = lowered(e7_source(name));
        let actual = compile(
            &p,
            &Options {
                verifier: true,
                ..Options::default()
            },
        )
        .unwrap();
        let baseline = e7_v0::object(name);
        let n = if name == "fib" { 20 } else { 1000 };
        let expected = e7_answer(name, n);
        let support = format!(
            "{}\nextern uint64_t CC v0_entry(uint64_t,uint64_t);void CC v0_panic(uint64_t s){{(void)s;exit(101);}}int main(void){{typedef uint64_t(CC*Fn)(uint64_t,uint64_t);Fn f=(Fn)(uintptr_t)anvl_native_functions[{}];if(v0_entry({n},0)!={expected}ULL||f({n},0)!={expected}ULL)return 7;return 0;}}",
            prelude(),
            p.program.entry
        );
        Driver::new(&[&baseline, actual.object_bytes()], &support).success(&[]);
    }
}
#[test]
fn exhaustive_unary_and_integer_conversion_inputs() {
    for bits in [8_u8, 16] {
        for signed in [false, true] {
            let ty = format!("{}{bits}", if signed { "i" } else { "u" });
            for (code, op) in [(32, "-"), (33, "~")] {
                if code == 32 && !signed {
                    continue;
                }
                let p = lowered(&format!(
                    "module main;fn main(x:{ty})->{ty} !{{panic}}{{{op}x}}"
                ));
                let object = super::codegen::primitive_probe(&p, Optimization::Speed);
                let support = format!(
                    "{}\n#define BITS {bits}\n#define SIGNED {}\n#define OP {code}\n{INTEGER_MODEL}",
                    prelude(),
                    u8::from(signed)
                );
                Driver::new(&[&object], &support)
                    .success(&["0".into(), (1_u32 << bits).to_string()]);
            }
            for target_bits in [8_u8, 16] {
                for target_signed in [false, true] {
                    for policy in 0..3 {
                        let target =
                            format!("{}{target_bits}", if target_signed { "i" } else { "u" });
                        let expression = match policy {
                            0 => format!("{target}::wrapping_from(x)"),
                            1 => format!("{target}::saturating_from(x)"),
                            _ => format!("{target}(x)"),
                        };
                        let p = lowered(&format!(
                            "module main;fn main(x:{ty})->{target} !{{panic}}{{{expression}}}"
                        ));
                        let object = super::codegen::primitive_probe(&p, Optimization::Speed);
                        let support = format!(
                            "{}\nextern void CC primitive_probe(uint64_t,uint64_t,uint64_t,uint64_t,uint64_t*);int main(void){{for(uint64_t a=0;a<(1ULL<<{bits});++a){{int64_t x={}&&a>=(1ULL<<({bits}-1))?(int64_t)a-(1LL<<{bits}):(int64_t)a;int64_t low={} ? -(1LL<<({target_bits}-1)):0,high={} ? (1LL<<({target_bits}-1))-1:(1LL<<{target_bits})-1;int valid={policy}!=2||(x>=low&&x<=high);int64_t r=x;if({policy}==1){{if(r<low)r=low;if(r>high)r=high;}}uint64_t expected=valid?((uint64_t)r&((1ULL<<{target_bits})-1)):0,got[3];primitive_probe(a,0,0,0,got);if(got[0]!=expected||got[1]||got[2]!=(uint64_t)valid)return 7;}}return 0;}}",
                            prelude(),
                            u8::from(signed),
                            u8::from(target_signed),
                            u8::from(target_signed)
                        );
                        Driver::new(&[&object], &support).success(&[]);
                    }
                }
            }
        }
    }
}
#[test]
fn scalar_pair_returns_use_two_float_registers_or_two_integer_limbs() {
    for (ty, expression, instruction, stride, c_ty, first, last) in [
        (
            "(f32,f32)",
            "(1.5_f32,-0.0_f32)",
            "movss",
            4,
            "uint32_t",
            "0x3fc00000ULL",
            "0x80000000ULL",
        ),
        (
            "(f64,f64)",
            "(1.5_f64,-0.0_f64)",
            "movsd",
            8,
            "uint64_t",
            "0x3ff8000000000000ULL",
            "0x8000000000000000ULL",
        ),
    ] {
        let p = lowered(&format!("module main;fn main()->{ty}{{{expression}}}"));
        let support = format!(
            "{}\nextern void CC unpack_pair(uint64_t,void*);\n__asm__(\".text\\n.globl unpack_pair\\nunpack_pair:\\npushq %rbx\\nmovq %rsi,%rbx\\ncallq *%rdi\\n{instruction} %xmm0,(%rbx)\\n{instruction} %xmm1,{stride}(%rbx)\\npopq %rbx\\nretq\\n\");int main(void){{{c_ty} words[2]={{0,0}};unpack_pair(anvl_native_functions[{}],words);return (uint64_t)words[0]!={first}||(uint64_t)words[1]!={last};}}",
            prelude(),
            p.program.entry
        );
        for optimization in [Optimization::None, Optimization::Speed] {
            let artifact = compile(
                &p,
                &Options {
                    optimization,
                    verifier: true,
                    ..Options::default()
                },
            )
            .unwrap();
            Driver::new(&[artifact.object_bytes()], &support).success(&[]);
        }
    }
    let p = lowered("module main;fn main()->u128{170141183460469231750134047789593657343_u128}");
    let support = format!(
        "{}\nstruct Wide {{uint64_t lo,hi;}};int main(void){{typedef struct Wide(CC*Fn)(void);struct Wide r=((Fn)(uintptr_t)anvl_native_functions[{}])();return r.lo!=UINT64_MAX||r.hi!=0x8000000000000000ULL;}}",
        prelude(),
        p.program.entry
    );
    for optimization in [Optimization::None, Optimization::Speed] {
        let artifact = compile(
            &p,
            &Options {
                optimization,
                verifier: true,
                ..Options::default()
            },
        )
        .unwrap();
        Driver::new(&[artifact.object_bytes()], &support).success(&[]);
    }
}
fn integer_reference(bits: u8, signed: bool, operation: usize, a: u128, b: u128) -> Option<u128> {
    let mask = if bits == 128 {
        u128::MAX
    } else {
        (1_u128 << bits) - 1
    };
    let signed_value = |n: u128| {
        if bits == 128 {
            n as i128
        } else {
            ((n << (128 - bits)) as i128) >> (128 - bits)
        }
    };
    let (x, y) = (signed_value(a), signed_value(b));
    let minimum = if bits == 128 {
        i128::MIN
    } else {
        -(1_i128 << (bits - 1))
    };
    let maximum = if bits == 128 {
        i128::MAX
    } else {
        (1_i128 << (bits - 1)) - 1
    };
    let arithmetic = |op: usize| {
        if signed {
            let r = match op {
                0 => x.checked_add(y),
                1 => x.checked_sub(y),
                2 => x.checked_mul(y),
                3 | 4 if y == 0 || (x == minimum && y == -1) => None,
                3 => x.checked_div(y),
                4 => x.checked_rem(y),
                _ => unreachable!(),
            }?;
            (r >= minimum && r <= maximum).then_some(r as u128 & mask)
        } else {
            let r = match op {
                0 => a.checked_add(b),
                1 => a.checked_sub(b),
                2 => a.checked_mul(b),
                3 => a.checked_div(b),
                4 => a.checked_rem(b),
                _ => unreachable!(),
            }?;
            (r <= mask).then_some(r)
        }
    };
    Some(match operation {
        0..=4 => return arithmetic(operation),
        5 => a & b,
        6 => a | b,
        7 => a ^ b,
        8 | 9 if b >= u128::from(bits) => return None,
        8 => a.wrapping_shl(b as u32) & mask,
        9 if signed => (x >> (b as u32)) as u128 & mask,
        9 => a >> (b as u32),
        10 => u128::from(a == b),
        11 => u128::from(a != b),
        12 => u128::from(if signed { x < y } else { a < b }),
        13 => u128::from(if signed { x <= y } else { a <= b }),
        14 => u128::from(if signed { x > y } else { a > b }),
        15 => u128::from(if signed { x >= y } else { a >= b }),
        _ => unreachable!(),
    })
}
#[test]
fn wider_boundaries_match_the_safe_interpreter_and_independent_checked_arithmetic() {
    use anvl_runtime::{IntegerWidth as W, Outcome, PanicPayload, RuntimeValue as V};
    use std::fmt::Write as _;

    let operations: [&str; 16] = [
        "+", "-", "*", "/", "%", "&", "|", "^", "<<", ">>", "==", "!=", "<", "<=", ">", ">=",
    ];
    for bits in [32_u8, 64, 128] {
        for signed in [false, true] {
            let ty = format!("{}{bits}", if signed { "i" } else { "u" });
            let mask = if bits == 128 {
                u128::MAX
            } else {
                (1_u128 << bits) - 1
            };
            let half = 1_u128 << (bits - 1);
            let mut values = vec![
                0,
                1,
                2,
                u128::from(bits) - 1,
                u128::from(bits),
                half - 1,
                half,
                half + 1,
                mask - 1,
                mask,
            ];
            for shift in [8, 16, 32, 63, 64, 127] {
                if shift < bits {
                    values.push(1_u128 << shift);
                }
            }
            values.sort_unstable();
            values.dedup();
            // The boundary sets have 12, 13 and 15 distinct values, respectively.
            let (width, pairs) = match bits {
                32 => (W::W32, 144),
                64 => (W::W64, 169),
                128 => (W::W128, 225),
                _ => unreachable!(),
            };
            let value = |n: u128| {
                if signed {
                    V::Signed {
                        width,
                        value: if bits == 128 {
                            n as i128
                        } else {
                            ((n << (128 - bits)) as i128) >> (128 - bits)
                        },
                    }
                } else {
                    V::Unsigned { width, value: n }
                }
            };
            // Link once per type, but keep each operator in its own bounded child.
            let mut objects = Vec::new();
            let mut source = prelude();
            source.push_str(
                r#"struct Case { uint64_t a, ahi, b, bhi, lo, hi, valid; };
int main(int argc, char **argv) {
    if (argc != 2) return 8;
"#,
            );
            for (operation, op) in operations.into_iter().enumerate() {
                let p = lowered(&format!(
                    "module main;fn main(x:{ty},y:{ty})->{} !{{panic}}{{x{op}y}}",
                    if operation >= 10 { "bool" } else { &ty }
                ));
                let mut rows = Vec::new();
                for &a in &values {
                    for &b in &values {
                        let expected = integer_reference(bits, signed, operation, a, b);
                        let observation = crate::shared::interpret_with_input(
                            &p,
                            &input([value(a), value(b)]),
                            ExecutionLimits::default(),
                        )
                        .unwrap();
                        if let Some(expected) = expected {
                            let expected = if operation >= 10 {
                                V::Bool(expected != 0)
                            } else {
                                value(expected)
                            };
                            assert_eq!(
                                observation.outcome(),
                                Some(&Outcome::Return(expected)),
                                "{ty} {op} {a} {b}"
                            );
                        } else {
                            let expected = if operation == 3 || operation == 4 {
                                if b == 0 {
                                    PanicPayload::DivideByZero
                                } else {
                                    PanicPayload::Overflow
                                }
                            } else if operation == 8 || operation == 9 {
                                PanicPayload::InvalidShift
                            } else {
                                PanicPayload::Overflow
                            };
                            assert!(
                                matches!(observation.outcome(),Some(Outcome::Panic(info)) if info.payload()==&expected),
                                "{ty} {op} {a} {b}: {observation:?}"
                            );
                        }
                        let result = expected.unwrap_or(0);
                        rows.push(format!(
                            "{{{}ULL,{}ULL,{}ULL,{}ULL,{}ULL,{}ULL,{}}}",
                            a as u64,
                            (a >> 64) as u64,
                            b as u64,
                            (b >> 64) as u64,
                            result as u64,
                            (result >> 64) as u64,
                            u8::from(expected.is_some())
                        ));
                    }
                }
                assert_eq!(rows.len(), pairs, "{ty} {op}");
                let name = format!("primitive_probe_{operation}");
                objects.push(super::codegen::named_primitive_probe(
                    &p,
                    Optimization::Speed,
                    &name,
                ));
                writeln!(
                    source,
                    r#"    if (strcmp(argv[1], "{op}") == 0) {{
        extern void CC {name}(uint64_t,uint64_t,uint64_t,uint64_t,uint64_t*);
        static const struct Case cases[] = {{
{}
        }};
        unsigned i;
        for (i = 0; i < sizeof cases / sizeof cases[0]; ++i) {{
            const struct Case *c = cases + i;
            uint64_t got[3] = {{~c->lo, ~c->hi, ~c->valid}};
            {name}(c->a, c->ahi, c->b, c->bhi, got);
            if (got[0] != c->lo || got[1] != c->hi || got[2] != c->valid) {{
                fprintf(stderr, "wide {ty} %s case %u failed\n", argv[1], i);
                return 7;
            }}
        }}
        printf("{operation}:%u", i);
        return 0;
    }}"#,
                    rows.join(",\n")
                )
                .unwrap();
            }
            source.push_str("    return 8;\n}\n");
            let objects = objects.iter().map(Vec::as_slice).collect::<Vec<_>>();
            let driver = Driver::new(&objects, &source);
            for (operation, op) in operations.into_iter().enumerate() {
                assert_eq!(
                    driver.success(&[op.to_owned()]),
                    format!("{operation}:{pairs}"),
                    "{ty} {op}"
                );
            }
        }
    }
}
#[test]
#[cfg(target_os = "linux")]
fn worker_output_on_either_stream_invalidates_a_successful_result() {
    let p = lowered("module main;fn main()->u32{7_u32}");
    let artifact = compile(&p, &Options::default()).unwrap();
    for fd in [1, 2] {
        let runtime = runtime_fixture(
            "native_runtime.c",
            "    owned_normal_exit();",
            &format!(
                "    if (write({fd}, report, FRAME_MAX) <= 0) _Exit(94);\n    owned_normal_exit();"
            ),
        );
        let result = artifact
            .link_test_runtime(&runtime)
            .unwrap()
            .execute(&input([]));
        assert!(
            matches!(result, Err(NativeError::Process(message)) if message.contains("inconsistent child exit/output") && message.contains("exit status: 0"))
        );
    }
}

#[test]
fn checked_u32_char_boundaries_do_not_call_the_numeric_helper() {
    use anvl_runtime::{IntegerWidth, Outcome, RuntimeValue};
    let p = lowered("module main;fn main(x:u32)->Option<char>{char::checked_from(x)}");
    // Neither the guard nor the successful cast should need a scratch result.
    let runtime = runtime_fixture(
        "native_numeric.h",
        "if (operation==64) valid=n_convert",
        "if (operation==64) _Exit(94);\n    if (operation==64) valid=n_convert",
    );
    let linked = compile(&p, &Options::default())
        .unwrap()
        .link_test_runtime(&runtime)
        .unwrap();
    for x in [
        0,
        0xd7ff,
        0xd800,
        0xdfff,
        0xe000,
        0x10ffff,
        0x110000,
        u32::MAX,
    ] {
        let result = linked
            .execute(&input([RuntimeValue::Unsigned {
                width: IntegerWidth::W32,
                value: u128::from(x),
            }]))
            .unwrap();
        let Some(Outcome::Return(RuntimeValue::Variant {
            variant_ordinal,
            payload,
            ..
        })) = result.observation.outcome()
        else {
            panic!("expected Option<char> for {x:#x}");
        };
        let expected = char::from_u32(x).map(RuntimeValue::Character);
        assert_eq!(*variant_ordinal, u32::from(expected.is_none()), "{x:#x}");
        assert_eq!(payload.as_deref(), expected.as_ref(), "{x:#x}");
    }
}
#[test]
fn exhaustive_small_inputs_cover_checked_char_float_constructors_and_boolean_not() {
    for bits in [8_u8, 16] {
        for signed in [false, true] {
            let ty = format!("{}{bits}", if signed { "i" } else { "u" });
            let p = lowered(&format!(
                "module main;fn main(x:{ty})->Option<char>{{char::checked_from(x)}}"
            ));
            let artifact = compile(
                &p,
                &Options {
                    verifier: true,
                    ..Options::default()
                },
            )
            .unwrap();
            let support = format!(
                "{}\nstruct Option {{uint64_t tag,payload;}};int main(void){{typedef struct Option(CC*Fn)(uint64_t);Fn fn=(Fn)(uintptr_t)anvl_native_functions[{}];for(uint64_t a=0;a<(1ULL<<{bits});++a){{int64_t x={}&&a>=(1ULL<<({bits}-1))?(int64_t)a-(1LL<<{bits}):(int64_t)a;int valid=x>=0&&!(x>=0xd800&&x<=0xdfff);struct Option r=fn((uint64_t)x);if(r.tag!=(uint64_t)!valid||(valid&&r.payload!=(uint64_t)x))return 7;}}return 0;}}",
                prelude(),
                p.program.entry,
                u8::from(signed)
            );
            Driver::new(&[artifact.object_bytes()], &support).success(&[]);
            for target in ["f32", "f64"] {
                let p = lowered(&format!(
                    "module main;fn main(x:{ty})->{target}{{{target}(x)}}"
                ));
                let object = super::codegen::primitive_probe(&p, Optimization::Speed);
                let (c_ty, word_ty) = if target == "f32" {
                    ("float", "uint32_t")
                } else {
                    ("double", "uint64_t")
                };
                let support = format!(
                    "{}\nextern void CC primitive_probe(uint64_t,uint64_t,uint64_t,uint64_t,uint64_t*);int main(void){{for(uint64_t a=0;a<(1ULL<<{bits});++a){{int64_t x={}&&a>=(1ULL<<({bits}-1))?(int64_t)a-(1LL<<{bits}):(int64_t)a;{c_ty} expected=({c_ty})x;{word_ty} bits;memcpy(&bits,&expected,sizeof(bits));uint64_t got[3];primitive_probe(a,0,0,0,got);if(got[0]!=(uint64_t)bits||got[1]||got[2]!=1)return 7;}}return 0;}}",
                    prelude(),
                    u8::from(signed)
                );
                Driver::new(&[&object], &support).success(&[]);
            }
        }
    }
    let p = lowered("module main;fn main(x:bool)->bool{!x}");
    let artifact = compile(
        &p,
        &Options {
            verifier: true,
            ..Options::default()
        },
    )
    .unwrap();
    let support = format!(
        "{}\nint main(void){{typedef uint64_t(CC*Fn)(uint64_t);Fn fn=(Fn)(uintptr_t)anvl_native_functions[{}];return fn(0)!=1||fn(1)!=0;}}",
        prelude(),
        p.program.entry
    );
    Driver::new(&[artifact.object_bytes()], &support).success(&[]);
}
