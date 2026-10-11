#![forbid(unsafe_code)]

use std::{collections::BTreeMap, env, process::ExitCode};

use anvl_resolve::{ModuleInput, ResolveLimits, resolve_graph, resolve_graph_analysis};
use anvl_syntax::{LexLimits, ParseLimits, SourceText, TreeLimits, lex, parse};
use anvl_type::{CheckMode, TypeLimits, check_modules};

fn main() -> ExitCode {
    match run() {
        Ok(output) => {
            println!("{output}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<String, String> {
    let arguments = arguments()?;
    let package_id = decode_text(required(&arguments, "package-id-hex")?)?;
    let module_path = required(&arguments, "module-path")?;
    let source = SourceText::new(decode_hex(required(&arguments, "source-hex")?)?);
    let target_pointer_width = required(&arguments, "target-pointer-width")?
        .parse::<u16>()
        .map_err(|_| "invalid --target-pointer-width".to_owned())?;
    let mode = match required(&arguments, "mode")? {
        "build" => CheckMode::Build,
        "analysis" => CheckMode::Analysis,
        _ => return Err("mode must be build or analysis".into()),
    };
    let tree_limits = TreeLimits::new(1 << 20, 1 << 20, 512);
    let lexed = lex(&source, LexLimits::new(1 << 20)).map_err(|error| error.to_string())?;
    let parsed = parse(
        &source,
        &lexed,
        ParseLimits::new(1 << 20, 1 << 20, 512, tree_limits),
    )
    .map_err(|error| error.to_string())?;
    let inputs = [ModuleInput::new(&package_id, module_path, &parsed)];
    let resolve_limits = ResolveLimits::new(16, 1_024, 1_024, 100_000, 256, 1 << 20);
    let resolved = match mode {
        CheckMode::Build => resolve_graph(&inputs, resolve_limits),
        CheckMode::Analysis => resolve_graph_analysis(&inputs, resolve_limits),
    }
    .map_err(|error| error.to_string())?;
    let limits = TypeLimits::new(
        number(&arguments, "max-type-depth")?,
        number(&arguments, "max-operations")?,
        number(&arguments, "max-inference-variables")?,
        number(&arguments, "max-evidence")?,
        number(&arguments, "max-diagnostics")?,
        number(&arguments, "max-explanation-operations")?,
        number(&arguments, "max-response-bytes")?,
    )
    .map_err(|error| error.to_string())?;
    let pattern_config = if arguments.contains_key("max-pattern-depth") {
        anvl_type::PatternConfig::new(
            number(&arguments, "max-pattern-depth")?,
            number(&arguments, "max-specialization-steps")?,
            number(&arguments, "max-live-matrix-cells")?,
            number(&arguments, "max-witness-nodes")?,
            number(&arguments, "max-witnesses-per-match")?,
        )
        .map_err(|error| error.to_string())?
    } else {
        anvl_type::PatternConfig::core0()
    };
    let checked = check_modules(
        &inputs,
        &resolved,
        limits,
        mode,
        anvl_type::ConstConfig::core0(target_pointer_width).map_err(|error| error.to_string())?,
        pattern_config,
    )
    .map_err(|error| error.to_string())?;

    let mut output = String::from("{\"outcome\":\"ok\",\"build_accepted\":");
    output.push_str(if checked.is_build_accepted() {
        "true"
    } else {
        "false"
    });
    output.push_str(",\"declarations\":[");
    for (index, declaration) in checked.declarations().iter().enumerate() {
        if index != 0 {
            output.push(',');
        }
        output.push_str("{\"symbol\":");
        json_string(&mut output, declaration.symbol());
        output.push_str(",\"type\":");
        if let Some(ty) = declaration.ty() {
            let bytes = ty
                .canonical_bytes(limits.max_type_depth())
                .map_err(|error| error.to_string())?;
            output.push_str(std::str::from_utf8(&bytes).map_err(|error| error.to_string())?);
        } else {
            output.push_str("null");
        }
        output.push('}');
    }
    output.push(']');
    if arguments
        .get("include-constants")
        .is_some_and(|value| value == "true")
    {
        output.push_str(",\"constants\":[");
        for (index, constant) in checked.constants().iter().enumerate() {
            if index != 0 {
                output.push(',');
            }
            output.push_str("{\"symbol\":");
            json_string(&mut output, constant.symbol());
            output.push_str(",\"type\":");
            let bytes = constant
                .ty()
                .expect("checked constants have a type")
                .canonical_bytes(limits.max_type_depth())
                .map_err(|error| error.to_string())?;
            output.push_str(std::str::from_utf8(&bytes).map_err(|error| error.to_string())?);
            output.push_str(",\"kind\":");
            json_string(&mut output, constant.kind());
            output.push_str(",\"value\":");
            if let Some(value) = provisional_scalar(constant) {
                json_string(&mut output, &value);
            } else {
                output.push_str("null");
            }
            output.push('}');
        }
        output.push(']');
    }
    output.push_str(",\"diagnostics\":[");
    for (index, diagnostic) in checked.diagnostics().iter().enumerate() {
        if index != 0 {
            output.push(',');
        }
        output.push_str("{\"code\":");
        json_string(&mut output, diagnostic.code());
        output.push_str(",\"complete\":");
        output.push_str(if diagnostic.complete() {
            "true"
        } else {
            "false"
        });
        output.push_str(",\"expression\":");
        json_string(&mut output, diagnostic.expression());
        if let Some(suggested_name) = diagnostic.suggested_name() {
            output.push_str(",\"suggested_name\":");
            json_string(&mut output, suggested_name);
        }
        if matches!(diagnostic.code().as_bytes().first(), Some(b'C' | b'E'))
            && let Some(declaration) = diagnostic.declaration()
        {
            output.push_str(",\"declaration\":");
            json_string(&mut output, declaration);
        }
        if let Some(reason) = diagnostic.reason() {
            output.push_str(",\"reason\":");
            json_string(&mut output, reason);
        }
        if let Some(excess) = diagnostic.effect_excess() {
            output.push_str(",\"effect_excess\":[");
            for (index, effect) in excess.iter().enumerate() {
                if index != 0 {
                    output.push(',');
                }
                json_string(&mut output, effect.as_str());
            }
            output.push(']');
        }
        if let Some(path) = diagnostic.effect_causal_path() {
            output.push_str(",\"effect_causal_path\":[");
            for (index, entry) in path.iter().enumerate() {
                if index != 0 {
                    output.push(',');
                }
                json_string(&mut output, entry);
            }
            output.push(']');
        }
        if let Some(witness) = diagnostic.pattern_witness() {
            output.push_str(",\"pattern_witness\":");
            json_string(&mut output, witness);
        }
        if let Some(arm) = diagnostic.pattern_arm() {
            output.push_str(",\"pattern_arm\":");
            json_string(&mut output, arm);
        }
        if let Some(fact) = diagnostic.pattern_limit() {
            output.push_str(",\"pattern_limit\":{\"resource\":");
            json_string(&mut output, fact.resource().as_str());
            output.push_str(",\"limit\":");
            output.push_str(&fact.limit().to_string());
            output.push_str(",\"attempted\":");
            output.push_str(&fact.attempted().to_string());
            output.push('}');
        }
        if let Some(fact) = diagnostic.access_conflict() {
            output.push_str(",\"access_conflict\":{\"prior_mode\":");
            json_string(&mut output, fact.prior_mode());
            output.push_str(",\"prior_expression\":");
            json_string(&mut output, fact.prior_expression());
            output.push_str(",\"prior_place\":");
            json_string(&mut output, fact.prior_place());
            output.push_str(",\"later_mode\":");
            json_string(&mut output, fact.later_mode());
            output.push_str(",\"later_place\":");
            json_string(&mut output, fact.later_place());
            output.push('}');
        }
        output.push('}');
    }
    output.push_str("],\"holes\":[");
    for (index, hole) in checked.holes().iter().enumerate() {
        if index != 0 {
            output.push(',');
        }
        output.push_str("{\"name\":");
        json_string(&mut output, hole.name());
        output.push_str(",\"expected\":");
        if let Some(expected) = hole.expected() {
            let bytes = expected
                .canonical_bytes(limits.max_type_depth())
                .map_err(|error| error.to_string())?;
            output.push_str(std::str::from_utf8(&bytes).map_err(|error| error.to_string())?);
        } else {
            output.push_str("null");
        }
        output.push('}');
    }
    output.push_str("]}");
    Ok(output)
}

fn arguments() -> Result<BTreeMap<String, String>, String> {
    let mut values = BTreeMap::new();
    let mut input = env::args().skip(1);
    while let Some(argument) = input.next() {
        let name = argument
            .strip_prefix("--")
            .ok_or_else(|| format!("invalid argument: {argument}"))?;
        let value = input
            .next()
            .ok_or_else(|| format!("missing value for {argument}"))?;
        if values.insert(name.to_owned(), value).is_some() {
            return Err(format!("duplicate argument: {argument}"));
        }
    }
    Ok(values)
}

fn required<'a>(arguments: &'a BTreeMap<String, String>, name: &str) -> Result<&'a str, String> {
    arguments
        .get(name)
        .map(String::as_str)
        .ok_or_else(|| format!("missing --{name}"))
}

fn number(arguments: &BTreeMap<String, String>, name: &str) -> Result<usize, String> {
    required(arguments, name)?
        .parse()
        .map_err(|_| format!("invalid --{name}"))
}

fn decode_text(hex: &str) -> Result<String, String> {
    String::from_utf8(decode_hex(hex)?).map_err(|_| "hex text is not UTF-8".into())
}

fn decode_hex(hex: &str) -> Result<Vec<u8>, String> {
    if !hex.len().is_multiple_of(2) {
        return Err("hex input has odd length".into());
    }
    hex.as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| {
            let text = std::str::from_utf8(pair).map_err(|_| "invalid hex")?;
            u8::from_str_radix(text, 16).map_err(|_| "invalid hex")
        })
        .collect::<Result<Vec<_>, _>>()
        .map_err(Into::into)
}

fn json_string(output: &mut String, value: &str) {
    output.push('"');
    for character in value.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            character if character <= '\u{1f}' => {
                output.push_str(&format!("\\u{:04x}", character as u32));
            }
            character => output.push(character),
        }
    }
    output.push('"');
}

fn provisional_scalar(constant: &anvl_type::CheckedConstant) -> Option<String> {
    if let Some(value) = constant.as_bool() {
        Some(value.to_string())
    } else if let Some(value) = constant.as_signed() {
        Some(value.to_string())
    } else if let Some(value) = constant.as_unsigned() {
        Some(value.to_string())
    } else if let Some(value) = constant.as_f32_bits() {
        Some(format!("0x{value:08x}"))
    } else if let Some(value) = constant.as_f64_bits() {
        Some(format!("0x{value:016x}"))
    } else {
        constant
            .as_char()
            .map(|value| format!("U+{:04X}", value as u32))
    }
}
