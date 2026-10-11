#![forbid(unsafe_code)]

use std::{env, fmt::Write, process};

use anvl_resolve::{ModuleInput, ResolveLimits, resolve_graph};
use anvl_syntax::{LexLimits, ParseLimits, Parsed, SourceText, TreeLimits, lex, parse};

const MAX_SOURCE_BYTES: usize = 16 * 1024 * 1024;

struct OwnedModule {
    package_id: String,
    module_path: String,
    parsed: Parsed,
}

fn main() {
    match inspect(env::args().skip(1)) {
        Ok(output) => println!("{output}"),
        Err(error) => {
            eprintln!("{error}");
            process::exit(2);
        }
    }
}

fn inspect(arguments: impl Iterator<Item = String>) -> Result<String, String> {
    let mut arguments = arguments;
    let mut modules = Vec::new();
    let mut limit_values = [None; 6];
    while let Some(argument) = arguments.next() {
        let value = arguments
            .next()
            .ok_or_else(|| format!("{argument} requires a value"))?;
        match argument.as_str() {
            "--module" => modules.push(parse_module(&value)?),
            "--max-modules" => set_limit(&mut limit_values[0], &argument, &value)?,
            "--max-declarations" => set_limit(&mut limit_values[1], &argument, &value)?,
            "--max-imports" => set_limit(&mut limit_values[2], &argument, &value)?,
            "--max-operations" => set_limit(&mut limit_values[3], &argument, &value)?,
            "--max-diagnostics" => set_limit(&mut limit_values[4], &argument, &value)?,
            "--max-input-bytes" => set_limit(&mut limit_values[5], &argument, &value)?,
            _ => return Err(format!("unexpected argument: {argument}")),
        }
    }
    let limits = ResolveLimits::new(
        required(limit_values[0], "--max-modules")?,
        required(limit_values[1], "--max-declarations")?,
        required(limit_values[2], "--max-imports")?,
        required(limit_values[3], "--max-operations")?,
        required(limit_values[4], "--max-diagnostics")?,
        required(limit_values[5], "--max-input-bytes")?,
    );
    let inputs = modules
        .iter()
        .map(|module| ModuleInput::new(&module.package_id, &module.module_path, &module.parsed))
        .collect::<Vec<_>>();
    match resolve_graph(&inputs, limits) {
        Ok(graph) => Ok(graph_json(&graph)),
        Err(error) => Ok(format!(
            "{{\"outcome\":{},\"build_accepted\":null,\"modules\":null,\"diagnostics\":null}}",
            json_string(&error.to_string())
        )),
    }
}

fn parse_module(value: &str) -> Result<OwnedModule, String> {
    let fields = value.split(',').collect::<Vec<_>>();
    if fields.len() != 3 {
        return Err("--module requires package_hex,module_path,source_hex".into());
    }
    let package_id = String::from_utf8(decode_hex(fields[0])?)
        .map_err(|_| "module package id must be UTF-8".to_owned())?;
    let source_bytes = decode_hex(fields[2])?;
    if source_bytes.len() > MAX_SOURCE_BYTES {
        return Err("module source exceeds inspector limit".into());
    }
    let source = SourceText::new(source_bytes);
    let lexed =
        lex(&source, LexLimits::new(MAX_SOURCE_BYTES)).map_err(|error| error.to_string())?;
    let parsed = parse(
        &source,
        &lexed,
        ParseLimits::new(
            2_000_000,
            500_000,
            2_048,
            TreeLimits::new(MAX_SOURCE_BYTES, 4_000_000, 4_096),
        ),
    )
    .map_err(|error| error.to_string())?;
    Ok(OwnedModule {
        package_id,
        module_path: fields[1].to_owned(),
        parsed,
    })
}

fn graph_json(graph: &anvl_resolve::ResolvedGraph) -> String {
    let mut output = format!(
        "{{\"outcome\":\"resolved\",\"build_accepted\":{},\"modules\":[",
        graph.is_build_accepted()
    );
    for (module_index, module) in graph.modules().iter().enumerate() {
        comma(&mut output, module_index);
        write!(
            output,
            "{{\"package_id\":{},\"module_path\":{},\"symbols\":[",
            json_string(module.package_id()),
            json_string(module.module_path())
        )
        .expect("String writes do not fail");
        for (index, symbol) in module.symbols().iter().enumerate() {
            comma(&mut output, index);
            write!(
                output,
                "{{\"name\":{},\"normalized_name\":{},\"kind\":{},\"generic_arity\":{},\"public\":{},\"id\":{}}}",
                json_string(symbol.name()),
                json_string(symbol.normalized_name()),
                json_string(symbol.kind().as_str()),
                symbol.generic_arity(),
                symbol.is_public(),
                json_string(symbol.id())
            )
            .expect("String writes do not fail");
        }
        output.push_str("],\"bindings\":[");
        append_bindings(&mut output, module.bindings());
        output.push_str("],\"exports\":[");
        append_bindings(&mut output, module.exports());
        output.push_str("]}");
    }
    output.push_str("],\"diagnostics\":[");
    for (index, diagnostic) in graph.diagnostics().iter().enumerate() {
        comma(&mut output, index);
        write!(
            output,
            "{{\"module_path\":{},\"code\":{},\"severity\":{},\"start\":{},\"end\":{}}}",
            json_string(diagnostic.module_path()),
            json_string(diagnostic.code()),
            json_string(diagnostic.severity().as_str()),
            diagnostic.span().start,
            diagnostic.span().end
        )
        .expect("String writes do not fail");
    }
    output.push_str("]}");
    output
}

fn append_bindings(output: &mut String, bindings: &[anvl_resolve::Binding]) {
    for (index, binding) in bindings.iter().enumerate() {
        comma(output, index);
        write!(
            output,
            "{{\"name\":{},\"normalized_name\":{},\"target_id\":{},\"public\":{}}}",
            json_string(binding.name()),
            json_string(binding.normalized_name()),
            json_string(binding.target_id()),
            binding.is_public()
        )
        .expect("String writes do not fail");
    }
}

fn comma(output: &mut String, index: usize) {
    if index != 0 {
        output.push(',');
    }
}

fn json_string(value: &str) -> String {
    let mut output = String::with_capacity(value.len() + 2);
    output.push('"');
    for character in value.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\u{08}' => output.push_str("\\b"),
            '\u{0c}' => output.push_str("\\f"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            character if character.is_control() => {
                write!(output, "\\u{:04x}", u32::from(character))
                    .expect("String writes do not fail");
            }
            character => output.push(character),
        }
    }
    output.push('"');
    output
}

fn set_limit(slot: &mut Option<usize>, argument: &str, value: &str) -> Result<(), String> {
    if slot.is_some() {
        return Err(format!("duplicate argument: {argument}"));
    }
    *slot = Some(
        value
            .parse()
            .map_err(|_| format!("{argument} requires a non-negative integer"))?,
    );
    Ok(())
}

fn required(value: Option<usize>, argument: &str) -> Result<usize, String> {
    value.ok_or_else(|| format!("missing {argument}"))
}

fn decode_hex(value: &str) -> Result<Vec<u8>, String> {
    if !value.len().is_multiple_of(2) {
        return Err("hex input must contain complete bytes".into());
    }
    value
        .as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| {
            let digit = |byte: u8| match byte {
                b'0'..=b'9' => Ok(byte - b'0'),
                b'a'..=b'f' => Ok(byte - b'a' + 10),
                _ => Err("hex input must use lowercase hexadecimal".to_owned()),
            };
            Ok((digit(pair[0])? << 4) | digit(pair[1])?)
        })
        .collect()
}
