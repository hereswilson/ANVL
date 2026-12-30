macro_rules! sources {
    ($folder:literal: $($name:literal)+) => {
        &[$((
            $name,
            include_str!(concat!("../../../../../", $folder, "/", $name, ".anvl")),
        )),+]
    };
}

// The CLI needs only the modules reachable from the frontend entry.
const FRONTEND: &str = include_str!("self_hosted.anvl");
const OWN: &[(&str, &str)] = sources!("examples/bootstrap":
    "arms" "calls" "check" "circles" "compute" "constants" "contents"
    "copies" "coverage" "decimal" "declare" "digits" "effects" "files" "flow"
    "fractions" "growth" "interface" "join" "lexer" "lines" "lower"
    "members" "names" "nfc" "numbers" "outline" "owners" "ownership"
    "parser" "patterns" "program" "resolve" "shapes" "steps"
    "tables" "types" "unready" "wholes" "written"
);
const LIBRARY: &[(&str, &str)] = sources!("library": "map" "string_builder");
