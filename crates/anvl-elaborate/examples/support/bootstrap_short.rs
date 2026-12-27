//! The short form of steps, in which larger functions fit into one input of the compiler written
//! in ANVL. read_steps.anvl says what it looks like, and reads it.
use std::collections::{HashMap, HashSet, hash_map::Entry};

/// The kinds of lines that an input has so far, each with its number.
#[derive(Default)]
pub struct Kinds(HashMap<String, u64>);

enum Word<'a> {
    /// The number of a new value or block, of one that is there, and of a value that is lent.
    New(i64),
    There(i64),
    Lent(i64),
    /// This one can be different in each line of a kind.
    Free(&'a str),
    Same(&'a str),
}

/// If only one way leads to a block, what it gets are only other names for values.
#[derive(Default)]
struct Names<'a> {
    blocks: HashSet<&'a str>,
    values: HashMap<&'a str, &'a str>,
}

impl Kinds {
    /// The steps of a function. The program ends where a step fails, so what cleans up after that
    /// is left out. So are other names for values.
    pub fn shorten(&mut self, function: &str) -> String {
        let start = function
            .find("\nblock ")
            .map_or(function.len(), |at| at + 1);
        let (head, body) = function.split_at(start);
        let (body, failures) = body.split_once("\nfailures ").unwrap_or((body, "0"));
        let failures = failures.lines().next().unwrap_or("0");
        let lines: Vec<Vec<_>> = body.lines().map(words_of).collect();
        let names = Names::of(&lines);
        let mut short = format!("{head}failures {failures}\n");
        let mut last = 0;
        let mut alone = false;
        for line in &lines {
            match line[0] {
                "block" => alone = names.blocks.contains(line[1]),
                "in" if alone && names.values.contains_key(line[1]) => continue,
                _ => {}
            }
            self.line(&mut short, &names.read(line), &mut last);
        }
        short + "\n"
    }

    fn line(&mut self, short: &mut String, words: &[Word], last: &mut i64) {
        let mut kind = String::new();
        let mut rest = String::new();
        let mut at = 0;
        while let Some(word) = words.get(at) {
            let there = words[at..].iter().map_while(|word| match word {
                Word::There(number) => Some(*number),
                _ => None,
            });
            let there: Vec<_> = there.collect();
            let free = words[at..].iter().map_while(|word| match word {
                Word::Free(word) => Some(*word),
                _ => None,
            });
            let free: Vec<_> = free.collect();
            at += 1;
            kind += if kind.is_empty() { "" } else { " " };
            match word {
                Word::Same(word) => kind += word,
                Word::New(number) => {
                    kind.push('#');
                    push_place(&mut rest, *number - *last);
                    *last = *number;
                }
                Word::Lent(number) => {
                    kind += "#@";
                    push_place(&mut rest, *number - *last);
                }
                Word::There(number) if there.len() < 4 => {
                    kind.push('#');
                    push_place(&mut rest, *number - *last);
                }
                Word::There(_) => {
                    kind.push('&');
                    push_number(&mut rest, there.len() as u64);
                    for number in &there {
                        push_place(&mut rest, number - *last);
                    }
                    at += there.len() - 1;
                }
                Word::Free(_) => {
                    kind.push('*');
                    rest += &free.join(" ");
                    rest.push(';');
                    at += free.len() - 1;
                }
            }
        }
        let new = self.0.len() as u64 + 1;
        match self.0.entry(kind) {
            Entry::Occupied(known) => push_number(short, *known.get()),
            Entry::Vacant(entry) => {
                push_number(short, 0);
                *short += entry.key();
                short.push('\n');
                entry.insert(new);
            }
        }
        *short += &rest;
    }
}

impl<'a> Names<'a> {
    fn of(lines: &[Vec<&'a str>]) -> Self {
        // The ways to each block: from which one, the value that is tried there and what it gives.
        let mut ways = HashMap::<_, Vec<_>>::new();
        let mut block = 0;
        for line in lines {
            block += usize::from(line[0] == "block");
            for way in ways_of(line) {
                let way_in = (block, line[1], &way[1..]);
                ways.entry(way[0]).or_default().push(way_in);
            }
        }
        let mut names = Self::default();
        let mut block = 0;
        let mut only = None;
        let mut input = 0;
        for line in lines {
            if line[0] == "block" {
                (block, input) = (block + 1, 0);
                only = match ways.get(line[1]).map(Vec::as_slice) {
                    // One that leads back could go around in a circle.
                    Some([way]) if way.0 < block => Some(*way),
                    _ => None,
                };
                names.blocks.extend(only.map(|_| line[1]));
            }
            let Some((_, tried, given)) = only.filter(|_| line[0] == "in") else {
                continue;
            };
            // If a call changes something, the next block gets that behind its result.
            let several = given.iter().filter(|given| **given == "ok").count() > 1;
            let value = match given.get(input) {
                Some(&"ok") if !several => Some(tried),
                Some(given) if is_number(given) => Some(*given),
                _ => None,
            };
            input += 1;
            if let Some(value) = value {
                let value = names.values.get(value).copied().unwrap_or(value);
                names.values.insert(line[1], value);
            }
        }
        names
    }

    /// What a line says, without other names for values.
    fn read(&self, line: &[&'a str]) -> Vec<Word<'a>> {
        let number = |word: &str| word.parse().expect("a number");
        let value = |word: &'a str| match word.split_once('@') {
            Some((value, _)) => Word::Lent(number(self.values.get(value).unwrap_or(&value))),
            None if is_number(word) => Word::There(number(self.values.get(word).unwrap_or(&word))),
            None => Word::Same(word),
        };
        let mut words = vec![Word::Same(line[0])];
        let mut from = 1;
        match line[0] {
            "jump" | "branch" | "try" => {
                words.extend(
                    line[1..]
                        .iter()
                        .take(usize::from(line[0] != "jump"))
                        .map(|word| value(word)),
                );
                for (i, way) in ways_of(line).enumerate() {
                    words.extend((i > 0).then_some(Word::Same("/")));
                    words.push(Word::There(number(way[0])));
                    let ok = way.iter().filter(|word| **word == "ok").count() > 1;
                    let stays =
                        |word: &&&str| !self.blocks.contains(way[0]) || (ok && **word == "ok");
                    words.extend(way[1..].iter().filter(stays).map(|word| value(word)));
                }
                return words;
            }
            "block" | "in" | "let" | "more" => {
                words.push(Word::New(number(line[1])));
                from = 2;
            }
            _ => {}
        }
        // The name of the step, behind `copy` or `owned` or behind `do`.
        let step = match line[0] {
            "let" => 3,
            "do" => 1,
            _ => 0,
        };
        let end = line
            .iter()
            .position(|word| *word == ":")
            .unwrap_or(line.len());
        for (at, word) in line.iter().enumerate().skip(from) {
            let place = at.wrapping_sub(step + 1);
            words.push(match line[step] {
                _ if at <= step || at >= end => Word::Same(word),
                "number" | "fraction" | "text" => Word::Free(word),
                _ if word.starts_with('"') => Word::Free(word),
                // A pattern can end with a number.
                "test" if at + 1 == end && place > 0 && is_number(word) => Word::Free(word),
                "field" | "repeat" | "test" | "try_clause" if place > 0 => Word::Same(word),
                "case" | "commit" if place == 0 => Word::Same(word),
                "truth" => Word::Same(word),
                _ => value(word),
            });
        }
        words
    }
}

fn is_number(word: &str) -> bool {
    !word.is_empty() && word.bytes().all(|byte| byte.is_ascii_digit())
}

/// The words of a line, without the way on which a step fails. A text can have spaces in it.
fn words_of(line: &str) -> Vec<&str> {
    let way = line.split_once(" / ").filter(|_| line.starts_with("try "));
    let (mut quoted, mut escaped) = (false, false);
    let ends = |c| {
        let was = std::mem::take(&mut escaped);
        match c {
            '\\' if quoted => escaped = !was,
            '"' if !was => quoted = !quoted,
            _ => {}
        }
        c == ' ' && !quoted
    };
    way.map_or(line, |(way, _)| way).split(ends).collect()
}

/// The ways out of a block that ends with this line, each with its words from the block on.
fn ways_of<'l, 'a>(line: &'l [&'a str]) -> impl Iterator<Item = &'l [&'a str]> {
    let from = match line[0] {
        "jump" => 1,
        "branch" | "try" => 2,
        _ => line.len(),
    };
    let ways = line[from..].split(|word| *word == "/");
    ways.filter(|way| !way.is_empty())
}

/// How far it is from the last new one to this one.
fn push_place(short: &mut String, way: i64) {
    let twice = way.unsigned_abs() * 2;
    push_number(short, if way < 0 { twice - 1 } else { twice });
}

fn push_number(short: &mut String, number: u64) {
    let more = number / 47;
    if more > 0 {
        push_digits(short, more);
    }
    short.push(char::from(b'!' + (number % 47) as u8));
}

/// Digits behind which another one follows.
fn push_digits(short: &mut String, number: u64) {
    if number >= 47 {
        push_digits(short, number / 47);
    }
    short.push(char::from(b'P' + (number % 47) as u8));
}
