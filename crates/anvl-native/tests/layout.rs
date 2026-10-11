use anvl_elaborate::compile_source_with_admission;
use anvl_native::{
    NativeInput, admit,
    layout::{LayoutError, layout_for},
    scalar::ScalarKind,
};
use anvl_runtime::{IntegerWidth, TargetPointerWidth};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_type::{CanonicalType, PrimitiveType};

const KERNEL: &str = include_str!("../../../examples/log-analysis/kernel.anvl");
fn budget() -> AdmissionBudget {
    AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap())
}
fn input(source: &str) -> NativeInput {
    let mut fuel = budget();
    let program =
        compile_source_with_admission(source.as_bytes(), TargetPointerWidth::W64, &mut fuel)
            .unwrap()
            .program;
    admit(program, &mut fuel).unwrap()
}
fn parameter(native: &NativeInput) -> &CanonicalType {
    let signature = native
        .program()
        .functions()
        .iter()
        .find(|function| function.function().subject() == native.program().entry())
        .unwrap()
        .function()
        .signature();
    let anvl_ssa::SsaType::Language(ty) = &signature.parameters()[0] else {
        panic!("language type");
    };
    ty
}
fn record_source(ty: &str) -> String {
    let declarations = KERNEL.split("fn frame_chunk(").next().unwrap();
    format!("{declarations}\nfn main(value: {ty}) {{ }}")
}

#[test]
fn actual_kernel_record_shapes_have_independent_literal_offsets() {
    for (name, size, offsets) in [
        ("Group", 288, &[0, 8, 264, 272, 280][..]),
        ("ServiceKey", 272, &[0, 8, 16][..]),
        ("SelectedRecord", 288, &[0, 1, 8, 16, 272, 280][..]),
        ("FoldResult", 16, &[0, 8][..]),
        ("Decimal", 16, &[0, 8][..]),
    ] {
        let native = input(&record_source(name));
        let layout = layout_for(&native, parameter(&native), &mut budget()).unwrap();
        assert!(std::ptr::eq(layout.input(), &native));
        let CanonicalType::Nominal { symbol, .. } = parameter(&native) else {
            panic!("record");
        };
        assert_eq!(
            layout.root().definition(),
            Some(
                native
                    .program()
                    .nominal_context()
                    .unwrap()
                    .declaration(symbol)
                    .unwrap()
                    .subject()
            )
        );
        assert_eq!(layout.root().size(), size, "{name}");
        assert_eq!(layout.root().alignment(), 8, "{name}");
        assert_eq!(
            layout
                .root()
                .fields()
                .iter()
                .map(|field| field.offset())
                .collect::<Vec<_>>(),
            offsets,
            "{name}"
        );
    }
}

#[test]
fn equal_storage_shapes_keep_distinct_scalar_kinds_and_nominal_subjects() {
    let native = input(
        "module main; struct Left {count:u64,} struct Right {count:u64,} fn main(a:Left,b:Right) {}",
    );
    for (primitive, kind) in [
        (PrimitiveType::Bool, ScalarKind::Bool),
        (PrimitiveType::U8, ScalarKind::Unsigned(IntegerWidth::W8)),
        (PrimitiveType::U64, ScalarKind::Unsigned(IntegerWidth::W64)),
        (
            PrimitiveType::Usize,
            ScalarKind::Unsigned(IntegerWidth::Pointer64),
        ),
    ] {
        let layout =
            layout_for(&native, &CanonicalType::Primitive(primitive), &mut budget()).unwrap();
        assert_eq!(layout.root().scalar(), Some(kind));
    }
    let context = native.program().nominal_context().unwrap();
    let Some(CanonicalType::Function { parameters, .. }) =
        context.function_type(native.program().entry())
    else {
        panic!("entry");
    };
    let left = layout_for(&native, &parameters[0].ty, &mut budget()).unwrap();
    let right = layout_for(&native, &parameters[1].ty, &mut budget()).unwrap();
    assert_eq!(left.root().llvm_type(), right.root().llvm_type());
    assert_ne!(left.root().definition(), right.root().definition());
    for (layout, parameter) in [(&left, &parameters[0]), (&right, &parameters[1])] {
        let CanonicalType::Nominal { symbol, .. } = &parameter.ty else {
            panic!("record");
        };
        assert_eq!(
            layout.root().definition(),
            Some(context.declaration(symbol).unwrap().subject())
        );
    }
}

#[test]
fn full_capacity_arrays_keep_one_element_shape_not_expanded_leaves() {
    for (ty, size, alignment, nodes) in [
        ("[Group;4096]", 1179648, 8, 8),
        ("[usize;4096]", 32768, 8, 2),
        ("[u8;65536]", 65536, 1, 2),
        ("[u8;4096]", 4096, 1, 2),
        ("[u8;256]", 256, 1, 2),
    ] {
        let native = input(&record_source(ty));
        let layout = layout_for(&native, parameter(&native), &mut budget()).unwrap();
        assert_eq!(layout.root().size(), size, "{ty}");
        assert_eq!(layout.root().alignment(), alignment, "{ty}");
        assert_eq!(layout.root().node_count(), nodes, "{ty}");
        assert!(layout.root().llvm_type().len() < 128);
        assert!(layout.root().element().is_some());
    }
}

#[test]
fn scalar_zero_size_nested_padding_and_closed_subset_are_explicit() {
    let native = input("module main; fn main() {} ");
    for (primitive, size, alignment, llvm) in [
        (PrimitiveType::Bool, 1, 1, "i8"),
        (PrimitiveType::U32, 4, 4, "i32"),
        (PrimitiveType::U64, 8, 8, "i64"),
        (PrimitiveType::Usize, 8, 8, "i64"),
        (PrimitiveType::Unit, 0, 1, "[0 x i8]"),
    ] {
        let layout =
            layout_for(&native, &CanonicalType::Primitive(primitive), &mut budget()).unwrap();
        assert_eq!(
            (
                layout.root().size(),
                layout.root().alignment(),
                layout.root().llvm_type()
            ),
            (size, alignment, llvm)
        );
    }
    for ty in [
        CanonicalType::Primitive(PrimitiveType::Text),
        CanonicalType::Primitive(PrimitiveType::I64),
        CanonicalType::Tuple(Box::new([])),
    ] {
        assert!(matches!(
            layout_for(&native, &ty, &mut budget()),
            Err(LayoutError::UnsupportedType)
        ));
    }
    let zero = CanonicalType::Array {
        element: Box::new(CanonicalType::Primitive(PrimitiveType::U64)),
        length: 0,
    };
    let layout = layout_for(&native, &zero, &mut budget()).unwrap();
    assert_eq!((layout.root().size(), layout.root().alignment()), (0, 8));
    let nested = input(
        "module main; struct Inner { tiny:u8, wide:u64, } struct Outer { head:u8, nested:Inner, tail:u32, } fn main(value:Outer) {} ",
    );
    let layout = layout_for(&nested, parameter(&nested), &mut budget()).unwrap();
    assert_eq!((layout.root().size(), layout.root().alignment()), (32, 8));
    assert_eq!(
        layout
            .root()
            .fields()
            .iter()
            .map(|field| field.offset())
            .collect::<Vec<_>>(),
        [0, 8, 24]
    );
}

#[test]
fn layout_preserves_caller_fuel_and_rejects_unknown_or_oversized_types() {
    let native = input(&record_source("Group"));
    let mut exhausted = AdmissionBudget::new(AdmissionLimits::new(1, 1, 1).unwrap());
    exhausted.charge(1, false).unwrap();
    assert!(matches!(
        layout_for(&native, parameter(&native), &mut exhausted),
        Err(LayoutError::Admission(_))
    ));
    let unknown = CanonicalType::Nominal {
        symbol: "missing".into(),
        arguments: Box::new([]),
    };
    assert!(matches!(
        layout_for(&native, &unknown, &mut budget()),
        Err(LayoutError::Admission(_))
    ));
    let huge = CanonicalType::Array {
        element: Box::new(CanonicalType::Primitive(PrimitiveType::U64)),
        length: u64::MAX,
    };
    assert!(matches!(
        layout_for(&native, &huge, &mut budget()),
        Err(LayoutError::Limit | LayoutError::SizeOverflow)
    ));
    let mut depth = AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 1).unwrap());
    assert!(matches!(
        layout_for(&native, parameter(&native), &mut depth),
        Err(LayoutError::Admission(_))
    ));
}
