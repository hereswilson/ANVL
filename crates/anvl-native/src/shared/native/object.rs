use super::*;
use ::object::write::{Object, Relocation, StandardSection, Symbol, SymbolSection};
use ::object::{
    Architecture, BinaryFormat, Endianness, RelocationEncoding, RelocationFlags, RelocationKind,
    SectionKind, SymbolFlags, SymbolKind, SymbolScope,
};
use gimli::write::{Address, Writer};
use rustc_hash::FxHashMap;

fn error(e: impl std::fmt::Display) -> NativeError {
    NativeError::Object(e.to_string())
}
fn symbol(
    obj: &mut Object<'_>,
    name: Vec<u8>,
    kind: SymbolKind,
    scope: SymbolScope,
) -> ::object::write::SymbolId {
    obj.add_symbol(Symbol {
        name,
        value: 0,
        size: 0,
        kind,
        scope,
        weak: false,
        section: SymbolSection::Undefined,
        flags: SymbolFlags::None,
    })
}
fn generic(kind: RelocationKind, encoding: RelocationEncoding, size: u8) -> RelocationFlags {
    RelocationFlags::Generic {
        kind,
        encoding,
        size,
    }
}
fn reloc(
    obj: &mut Object<'_>,
    section: ::object::write::SectionId,
    offset: u64,
    symbol: ::object::write::SymbolId,
    addend: i64,
    flags: RelocationFlags,
) -> Result<(), NativeError> {
    obj.add_relocation(
        section,
        Relocation {
            offset,
            symbol,
            addend,
            flags,
        },
    )
    .map_err(error)
}
pub(super) fn emit(
    p: &LoweredProgram,
    compiled: &[Compiled],
    literal_starts: &[u32],
    contract: &[u8; 32],
    debug: &DebugLines,
    cie: Option<gimli::write::CommonInformationEntry>,
    minimal: bool,
) -> Result<Vec<u8>, NativeError> {
    let (format, architecture) = match p.target {
        Target::WindowsX64V2 => (BinaryFormat::Coff, Architecture::X86_64),
        Target::LinuxX64V2 => (BinaryFormat::Elf, Architecture::X86_64),
        #[cfg(feature = "native-arm64")]
        Target::LinuxArm64 => (BinaryFormat::Elf, Architecture::Aarch64),
        Target::Freestanding(_) | Target::DarwinX64V2 | Target::DarwinArm64 => {
            return Err(NativeError::Unsupported("LLVM-only target"));
        }
    };
    let coff = format == BinaryFormat::Coff;
    let mut object = Object::new(format, architecture, Endianness::Little);
    let text = object.section_id(StandardSection::Text);
    let data = object.section_id(StandardSection::ReadOnlyData);
    let mut functions = Vec::with_capacity(compiled.len());
    let mut offsets = Vec::with_capacity(compiled.len());
    for (index, c) in compiled.iter().enumerate() {
        let entry = index == p.functions.len();
        let name = if entry {
            b"anvl_entry".to_vec()
        } else if index > p.functions.len() {
            b"anvl_panic_bridge".to_vec()
        } else {
            format!("anvl_f{index:08x}").into_bytes()
        };
        let id = symbol(
            &mut object,
            name,
            SymbolKind::Text,
            if entry {
                SymbolScope::Linkage
            } else {
                SymbolScope::Compilation
            },
        );
        offsets.push(object.add_symbol_data(id, text, &c.code, 16));
        functions.push(id);
    }
    let contract_symbol = symbol(
        &mut object,
        b"anvl_program_contract".to_vec(),
        SymbolKind::Data,
        SymbolScope::Linkage,
    );
    object.add_symbol_data(contract_symbol, data, contract, 8);
    let count = symbol(
        &mut object,
        b"anvl_native_function_count".to_vec(),
        SymbolKind::Data,
        SymbolScope::Linkage,
    );
    // The worker only looks up function addresses when serializing callable
    // values. Without a callable layout there can be no such output. Keep
    // the full development table for independent ABI and callback probes.
    let entries = if minimal && !p.layouts.iter().any(|layout| layout.callable.is_some()) {
        0
    } else {
        p.functions.len()
    };
    object.add_symbol_data(count, data, &(entries as u64).to_le_bytes(), 8);
    let table = symbol(
        &mut object,
        b"anvl_native_functions".to_vec(),
        SymbolKind::Data,
        SymbolScope::Linkage,
    );
    let start = object.add_symbol_data(table, data, &vec![0; entries * 8], 8);
    for (i, function) in functions.iter().take(entries).enumerate() {
        reloc(
            &mut object,
            data,
            start + (i * 8) as u64,
            *function,
            0,
            generic(RelocationKind::Absolute, RelocationEncoding::Generic, 64),
        )?;
    }
    let (type_data, field_data) = layout::descriptors(p);
    for (name, bytes) in [
        (
            "anvl_native_type_count",
            (p.layouts.len() as u64).to_le_bytes().to_vec(),
        ),
        (
            "anvl_native_field_count",
            (field_data.len() as u64 / 16).to_le_bytes().to_vec(),
        ),
        ("anvl_native_types", type_data),
        ("anvl_native_fields", field_data),
    ] {
        let id = symbol(
            &mut object,
            name.as_bytes().to_vec(),
            SymbolKind::Data,
            SymbolScope::Linkage,
        );
        object.add_symbol_data(id, data, if bytes.is_empty() { &[0] } else { &bytes }, 8);
    }
    let mut literals = Vec::new();
    for (index, f) in p.functions.iter().enumerate() {
        if literals.len() != literal_starts[index] as usize {
            return Err(NativeError::Invalid("literal ordering"));
        }
        for literal in &f.literals {
            let id = symbol(
                &mut object,
                format!("anvl_l{:08x}", literals.len()).into_bytes(),
                SymbolKind::Data,
                SymbolScope::Compilation,
            );
            object.add_symbol_data(
                id,
                data,
                if literal.is_empty() {
                    b"\0"
                } else {
                    literal.as_bytes()
                },
                1,
            );
            literals.push(id);
        }
    }
    // The relocation carries the proven root register, never a byte count.
    let entry_array = if !minimal
        && compiled[p.entry as usize]
            .relocations
            .iter()
            .any(|r| r.2 == codegen::arrays::ENTRY_ARRAY_NS)
    {
        let (root, size) =
            codegen::arrays::entry_array(p).ok_or(NativeError::Invalid("entry array layout"))?;
        let section = object.section_id(StandardSection::UninitializedData);
        let id = symbol(
            &mut object,
            b"anvl_entry_array".to_vec(),
            SymbolKind::Data,
            SymbolScope::Compilation,
        );
        object.add_symbol_bss(id, section, size as u64, 16);
        Some((root, id))
    } else {
        None
    };
    let helpers = Helper::ALL
        .iter()
        .map(|h| {
            symbol(
                &mut object,
                h.name().as_bytes().to_vec(),
                SymbolKind::Text,
                SymbolScope::Unknown,
            )
        })
        .collect::<Vec<_>>();
    for (i, c) in compiled.iter().enumerate() {
        for &(offset, kind, ns, index, addend) in &c.relocations {
            let target = match ns {
                0 => functions.get(index as usize),
                1 => helpers.get(index as usize),
                2 => literals.get(index as usize),
                3 => functions.get(p.functions.len() + 1 + index as usize),
                codegen::arrays::ENTRY_ARRAY_NS
                    if i == p.entry as usize
                        && matches!((kind, addend), (Reloc::X86CallPCRel4, -4)) =>
                {
                    entry_array
                        .as_ref()
                        .filter(|(root, _)| *root == index)
                        .map(|(_, id)| id)
                }
                _ => None,
            }
            .copied()
            .ok_or(NativeError::Invalid("object symbol"))?;
            let flags = match (architecture, kind) {
                // Cranelift also uses X86CallPCRel4 for a near RIP-relative LEA.
                // The private array is local data, so never request a PLT entry.
                (Architecture::X86_64, Reloc::X86CallPCRel4)
                    if ns == codegen::arrays::ENTRY_ARRAY_NS =>
                {
                    generic(RelocationKind::Relative, RelocationEncoding::Generic, 32)
                }
                (Architecture::X86_64, Reloc::X86CallPCRel4) => generic(
                    if coff {
                        RelocationKind::Relative
                    } else {
                        RelocationKind::PltRelative
                    },
                    RelocationEncoding::X86Branch,
                    32,
                ),
                (Architecture::X86_64, Reloc::X86PCRel4) => {
                    generic(RelocationKind::Relative, RelocationEncoding::Generic, 32)
                }
                (Architecture::Aarch64, Reloc::Arm64Call) => generic(
                    RelocationKind::Relative,
                    RelocationEncoding::AArch64Call,
                    26,
                ),
                // Non-PIC AArch64 loads local addresses with an ADRP / ADD pair.
                (Architecture::Aarch64, Reloc::Aarch64AdrPrelPgHi21) => RelocationFlags::Elf {
                    r_type: ::object::elf::R_AARCH64_ADR_PREL_PG_HI21,
                },
                (Architecture::Aarch64, Reloc::Aarch64AddAbsLo12Nc) => RelocationFlags::Elf {
                    r_type: ::object::elf::R_AARCH64_ADD_ABS_LO12_NC,
                },
                (_, Reloc::Abs8) => {
                    generic(RelocationKind::Absolute, RelocationEncoding::Generic, 64)
                }
                _ => {
                    return Err(NativeError::Object(format!(
                        "unsupported {architecture:?} relocation: {kind:?}"
                    )));
                }
            };
            reloc(
                &mut object,
                text,
                offsets[i] + u64::from(offset),
                target,
                addend,
                flags,
            )?;
        }
    }
    if coff {
        let xdata = object.add_section(Vec::new(), b".xdata".to_vec(), SectionKind::ReadOnlyData);
        let pdata = object.add_section(Vec::new(), b".pdata".to_vec(), SectionKind::ReadOnlyData);
        let xs = object.section_symbol(xdata);
        for (index, c) in compiled.iter().enumerate() {
            let isa::unwind::UnwindInfo::WindowsX64(info) = &c.unwind else {
                return Err(NativeError::Invalid("COFF unwind format"));
            };
            let mut bytes = vec![0; info.emit_size()];
            info.emit(&mut bytes);
            let unwind = object.append_section_data(xdata, &bytes, 4);
            let record = object.append_section_data(pdata, &[0; 12], 4);
            for (field, target, addend) in [
                (0, functions[index], 0),
                (4, functions[index], c.code.len() as i64),
                (8, xs, unwind as i64),
            ] {
                reloc(
                    &mut object,
                    pdata,
                    record + field,
                    target,
                    addend,
                    generic(RelocationKind::ImageOffset, RelocationEncoding::Generic, 32),
                )?;
            }
        }
    } else {
        let mut table = gimli::write::FrameTable::default();
        let cie = table.add_cie(cie.ok_or(NativeError::Invalid("ELF unwind CIE"))?);
        for (index, c) in compiled.iter().enumerate() {
            let isa::unwind::UnwindInfo::SystemV(info) = &c.unwind else {
                return Err(NativeError::Invalid("ELF unwind format"));
            };
            table.add_fde(
                cie,
                info.to_fde(Address::Symbol {
                    symbol: index,
                    addend: 0,
                }),
            );
        }
        let mut frame = gimli::write::EhFrame(DwarfWriter::default());
        table.write_eh_frame(&mut frame).map_err(error)?;
        let section =
            object.add_section(Vec::new(), b".eh_frame".to_vec(), SectionKind::ReadOnlyData);
        object.append_section_data(section, &frame.0.bytes, 8);
        add_dwarf_relocations(
            &mut object,
            section,
            &frame.0.relocations,
            &functions,
            &FxHashMap::default(),
            false,
        )?;
    }
    let name = if debug.file.is_empty() {
        "<semantic>"
    } else {
        &debug.file
    };
    if name.as_bytes().contains(&0) {
        return Err(NativeError::Invalid("debug file name"));
    }
    let encoding = gimli::Encoding {
        format: gimli::Format::Dwarf32,
        version: 4,
        address_size: 8,
    };
    let mut dwarf = gimli::write::DwarfUnit::new(encoding);
    let mut line = gimli::write::LineProgram::new(
        encoding,
        gimli::LineEncoding::default(),
        gimli::write::LineString::String(b".".to_vec()),
        None,
        gimli::write::LineString::String(name.as_bytes().to_vec()),
        None,
    );
    for (index, c) in compiled.iter().enumerate() {
        if c.locations.is_empty() {
            continue;
        }
        line.begin_sequence(Some(Address::Symbol {
            symbol: index,
            addend: 0,
        }));
        for (start, _, source_line) in &c.locations {
            line.row().address_offset = u64::from(*start);
            line.row().line = u64::from(*source_line);
            line.row().column = 0;
            line.generate_row();
        }
        line.end_sequence(c.code.len() as u64);
    }
    dwarf.unit.line_program = line;
    let source_name = dwarf.strings.add(name.as_bytes());
    let version = cranelift_codegen::VERSION;
    let producer = dwarf
        .strings
        .add(format!("ANVL shared-native/1; Cranelift {version}").into_bytes());
    let root = dwarf.unit.root();
    let root = dwarf.unit.get_mut(root);
    root.set(
        gimli::DW_AT_name,
        gimli::write::AttributeValue::StringRef(source_name),
    );
    root.set(
        gimli::DW_AT_producer,
        gimli::write::AttributeValue::StringRef(producer),
    );
    root.set(
        gimli::DW_AT_low_pc,
        gimli::write::AttributeValue::Address(Address::Symbol {
            symbol: 0,
            addend: 0,
        }),
    );
    let text_size = object.section(text).data().len() as u64;
    root.set(
        gimli::DW_AT_high_pc,
        gimli::write::AttributeValue::Udata(text_size),
    );
    let mut sections = gimli::write::Sections::new(DwarfWriter::default());
    dwarf.write(&mut sections).map_err(error)?;
    let mut section_ids = FxHashMap::default();
    sections.for_each(|id, w| {
        if !w.bytes.is_empty() {
            let section = object.add_section(
                Vec::new(),
                id.name().as_bytes().to_vec(),
                SectionKind::Debug,
            );
            object.append_section_data(section, &w.bytes, 1);
            section_ids.insert(id, section);
        }
        Ok::<_, NativeError>(())
    })?;
    sections.for_each(|id, w| {
        if let Some(section) = section_ids.get(&id) {
            add_dwarf_relocations(
                &mut object,
                *section,
                &w.relocations,
                &functions,
                &section_ids,
                coff,
            )?;
        }
        Ok::<_, NativeError>(())
    })?;
    let bytes = object.write().map_err(error)?;
    if bytes.len() > 64 * 1024 * 1024 {
        return Err(NativeError::Invalid("native object size limit"));
    }
    Ok(bytes)
}

#[derive(Clone, Copy)]
enum DwarfTarget {
    Function(usize),
    Section(gimli::SectionId),
}
#[derive(Clone)]
struct DwarfRelocation {
    offset: usize,
    target: DwarfTarget,
    addend: i64,
    size: u8,
    relative: bool,
}
#[derive(Clone, Default)]
struct DwarfWriter {
    bytes: Vec<u8>,
    relocations: Vec<DwarfRelocation>,
}
impl DwarfWriter {
    fn record(
        &mut self,
        target: DwarfTarget,
        addend: i64,
        size: u8,
        relative: bool,
    ) -> gimli::write::Result<()> {
        self.relocations.push(DwarfRelocation {
            offset: self.bytes.len(),
            target,
            addend,
            size,
            relative,
        });
        self.write(
            [0; 8]
                .get(..size as usize)
                .ok_or(gimli::write::Error::ValueTooLarge)?,
        )
    }
}
impl Writer for DwarfWriter {
    type Endian = gimli::LittleEndian;
    fn endian(&self) -> Self::Endian {
        gimli::LittleEndian
    }
    fn len(&self) -> usize {
        self.bytes.len()
    }
    fn write(&mut self, bytes: &[u8]) -> gimli::write::Result<()> {
        self.bytes.extend_from_slice(bytes);
        Ok(())
    }
    fn write_at(&mut self, offset: usize, bytes: &[u8]) -> gimli::write::Result<()> {
        let end = offset
            .checked_add(bytes.len())
            .ok_or(gimli::write::Error::ValueTooLarge)?;
        self.bytes
            .get_mut(offset..end)
            .ok_or(gimli::write::Error::OffsetOutOfBounds)?
            .copy_from_slice(bytes);
        Ok(())
    }
    fn write_address(&mut self, address: Address, size: u8) -> gimli::write::Result<()> {
        match address {
            Address::Constant(v) => self.write_udata(v, size),
            Address::Symbol { symbol, addend } => {
                self.record(DwarfTarget::Function(symbol), addend, size, false)
            }
        }
    }
    fn write_eh_pointer(
        &mut self,
        address: Address,
        encoding: gimli::DwEhPe,
        size: u8,
    ) -> gimli::write::Result<()> {
        let width = match encoding.format() {
            gimli::DW_EH_PE_absptr => size,
            gimli::DW_EH_PE_sdata4 | gimli::DW_EH_PE_udata4 => 4,
            gimli::DW_EH_PE_sdata8 | gimli::DW_EH_PE_udata8 => 8,
            _ => return Err(gimli::write::Error::UnsupportedPointerEncoding(encoding)),
        };
        let relative = match encoding.application() {
            gimli::DW_EH_PE_absptr => false,
            gimli::DW_EH_PE_pcrel => true,
            _ => return Err(gimli::write::Error::UnsupportedPointerEncoding(encoding)),
        };
        match address {
            Address::Constant(v) => self.write_eh_pointer_data(
                if relative {
                    v.wrapping_sub(self.bytes.len() as u64)
                } else {
                    v
                },
                encoding.format(),
                size,
            ),
            Address::Symbol { symbol, addend } => {
                self.record(DwarfTarget::Function(symbol), addend, width, relative)
            }
        }
    }
    fn write_offset(
        &mut self,
        value: usize,
        section: gimli::SectionId,
        size: u8,
    ) -> gimli::write::Result<()> {
        self.record(DwarfTarget::Section(section), value as i64, size, false)
    }
    fn write_offset_at(
        &mut self,
        offset: usize,
        value: usize,
        section: gimli::SectionId,
        size: u8,
    ) -> gimli::write::Result<()> {
        let end = offset
            .checked_add(size as usize)
            .ok_or(gimli::write::Error::ValueTooLarge)?;
        self.bytes
            .get_mut(offset..end)
            .ok_or(gimli::write::Error::OffsetOutOfBounds)?
            .fill(0);
        self.relocations.push(DwarfRelocation {
            offset,
            target: DwarfTarget::Section(section),
            addend: value as i64,
            size,
            relative: false,
        });
        Ok(())
    }
}
fn add_dwarf_relocations(
    object: &mut Object<'_>,
    section: ::object::write::SectionId,
    relocations: &[DwarfRelocation],
    functions: &[::object::write::SymbolId],
    sections: &FxHashMap<gimli::SectionId, ::object::write::SectionId>,
    coff: bool,
) -> Result<(), NativeError> {
    for r in relocations {
        let (symbol, is_section) = match r.target {
            DwarfTarget::Function(index) => (
                *functions
                    .get(index)
                    .ok_or(NativeError::Invalid("DWARF function"))?,
                false,
            ),
            DwarfTarget::Section(id) => (
                object.section_symbol(
                    *sections
                        .get(&id)
                        .ok_or(NativeError::Invalid("DWARF section"))?,
                ),
                true,
            ),
        };
        reloc(
            object,
            section,
            r.offset as u64,
            symbol,
            r.addend,
            generic(
                if r.relative {
                    RelocationKind::Relative
                } else if coff && is_section {
                    RelocationKind::SectionOffset
                } else {
                    RelocationKind::Absolute
                },
                RelocationEncoding::Generic,
                r.size * 8,
            ),
        )?;
    }
    Ok(())
}
