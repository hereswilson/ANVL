//! SRC-003: two spellings of a name with one normal form are the same name.
use anvl_elaborate::{ModuleSource, compile_modules_for_process_exit_with_workers};
use anvl_runtime::{
    Interpreter, MachineInput, MachineLimits, Outcome, RuntimeValue, TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::SsaInterpreter;
use std::num::NonZeroUsize;

const LIBRARY: &str = "module lib;
pub struct L_a { pub f_a: u32, }
pub enum M_a { A_a(u32), B, }
pub fn g_a(x_a: u32) -> u32 !{panic} { x_b + 1 }
pub const K_a: u32 = 3;
";

/// `_a` stands for é as one character, and `_b` for an e with an accent after it. Every
/// kind of name is declared with one and used with the other.
const PROGRAM: &str = "module main;
use lib::{L_b, M_b, g_b, K_b};
struct P_a { a_a: u32, n_a: [u32; 2], }
struct S_a { t_a: text, u_a: u32, }
enum E_a { One_a, Two_a(u32), Three_a { z_a: u32, }, }
type T_a = u32;
const C_a: u32 = 7;
const D_a: u32 = C_b + K_a;
const R_a: E_b = E_a::Three_b { z_b: C_b };
const V_a: P_b = P_a { n_b: [C_b, 1], a_b: 2 };
const W_a: E_b = E_a::Two_b(C_a);
fn id_a<X_a>(take v_a: X_b) -> X_a { take v_b }
fn add_a(inout s_a: P_b, by_a: T_b) !{panic} { s_b.a_b = s_a.a_a + by_b; s_a.n_b[1] = s_b.n_a[0]; }
fn value_a(e_a: E_b) -> u32 !{panic} {
    match e_b {
        E_a::One_b => 1, E_b::Two_a(w_a) if w_b > 5 => w_b, E_a::Two_b(w_b) => w_a + 1,
        E_b::Three_a { z_b } => z_a,
    }
}
fn main() -> u32 !{alloc, panic}
    ensures result > 0;
{
    let count_a = 5_u32;
    var p_a = P_b { a_b: 1, n_b: [5, 6] };
    add_b(inout p_b, C_b);
    let q_a = S_a { t_a: text::concat(\"a\", \"b\"), u_b: p_b.n_a[1] };
    var total_a = 0_u32;
    for i_a in 0..count_b { total_b = total_a + i_b; };
    let f_a = value_b;
    let o_a = p_b.a_a;
    let r_a = match take q_a { S_b { t_b, u_a: s_b } => s_a + u32(text::byte_len(t_a)), };
    let l_a = L_a { f_b: g_a(1) };
    let m_a = match M_b::A_b(4) { M_a::A_a(y_b) => y_a, M_a::B => 0, };
    r_b + total_b + f_b(E_b::Two_b(9)) + f_a(R_b) + id_b(o_b) + D_b + l_b.f_a + m_b + p_a.n_b[1] + V_b.a_a + f_a(W_b)
}
";

fn spelled(source: &str, one: &str, other: &str) -> String {
    source.replace("_a", one).replace("_b", other)
}

fn run(one: &str, other: &str) -> Option<Outcome> {
    let (main, library) = (spelled(PROGRAM, one, other), spelled(LIBRARY, one, other));
    let target = TargetPointerWidth::W64;
    let mut budget = AdmissionBudget::new(AdmissionLimits::new(1_000_000, 100_000, 256).unwrap());
    let modules = [ModuleSource {
        path: "lib",
        bytes: library.as_bytes(),
    }];
    let mut issue = None;
    let compiled = compile_modules_for_process_exit_with_workers(
        main.as_bytes(),
        &modules,
        target,
        &mut budget,
        &mut issue,
        NonZeroUsize::MIN,
    )
    .unwrap_or_else(|error| panic!("{main}: {error:?} {issue:?}"));
    let context = compiled.program.nominal_context().unwrap();
    let (entry, limits) = (compiled.program.entry(), MachineLimits::generous());
    let input =
        MachineInput::from_typed(vec![], [], [], limits, context, entry, target, &mut budget)
            .unwrap()
            .with_sufficient_resources();
    let direct = Interpreter::new_with_admitted_input(&compiled.graph, input.clone())
        .unwrap()
        .run()
        .into_semantic_observation();
    let ssa = SsaInterpreter::new_with_admitted_input(&compiled.program, input)
        .unwrap()
        .run();
    assert_eq!(direct, ssa);
    direct.outcome().cloned()
}

#[test]
fn a_name_can_be_spelled_in_two_ways() {
    // 7 + 10 + 9 + 7 + 8 + 10 + 2 + 4 + 5 + 2 + 7
    let expected = RuntimeValue::Unsigned {
        width: anvl_runtime::IntegerWidth::W32,
        value: 71,
    };
    for (one, other) in [("_x", "_x"), ("\u{e9}", "e\u{301}"), ("e\u{301}", "\u{e9}")] {
        assert_eq!(
            run(one, other),
            Some(Outcome::Return(expected.clone())),
            "{one} {other}"
        );
    }
}
