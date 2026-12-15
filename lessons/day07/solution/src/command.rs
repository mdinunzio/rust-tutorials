use crate::error::KvError;

/// Every command kv understands.
#[derive(Debug, PartialEq)]
pub enum Command {
    Set { key: String, value: String },
    Get { key: String },
    Delete { key: String },
    Incr { key: String, amount: i64 },
    Count,
    Keys,
    Find { prefix: String },
    Last,
}

pub fn parse_number(text: &str) -> Result<i64, KvError> {
    match text.parse::<i64>() {
        Ok(number) => Ok(number),
        Err(_) => Err(KvError::NotANumber(text.to_string())),
    }
}

/// Turns a line of text into a Command.
pub fn parse(line: &str) -> Result<Command, KvError> {
    let parts: Vec<&str> = line.split_whitespace().collect();

    match parts.as_slice() {
        ["set", key, value] => Ok(Command::Set {
            key: key.to_string(),
            value: value.to_string(),
        }),
        ["set", ..] => Err(KvError::Usage("set <key> <value>")),

        ["get", key] => Ok(Command::Get {
            key: key.to_string(),
        }),
        ["get", ..] => Err(KvError::Usage("get <key>")),

        ["del", key] => Ok(Command::Delete {
            key: key.to_string(),
        }),
        ["del", ..] => Err(KvError::Usage("del <key>")),

        ["incr", key, amount] => Ok(Command::Incr {
            key: key.to_string(),
            amount: parse_number(amount)?,
        }),
        ["incr", ..] => Err(KvError::Usage("incr <key> <amount>")),

        ["count"] => Ok(Command::Count),
        ["count", ..] => Err(KvError::Usage("count")),

        ["keys"] => Ok(Command::Keys),
        ["keys", ..] => Err(KvError::Usage("keys")),

        ["find", prefix] => Ok(Command::Find {
            prefix: prefix.to_string(),
        }),
        ["find", ..] => Err(KvError::Usage("find <prefix>")),

        ["last"] => Ok(Command::Last),
        ["last", ..] => Err(KvError::Usage("last")),

        [name, ..] => Err(KvError::UnknownCommand(name.to_string())),
        [] => Err(KvError::Usage("<command> [args...]")),
    }
}

// Unit tests live in the same file as the code they test.
// `#[cfg(test)]` means this module only exists when running `cargo test`.
#[cfg(test)]
mod tests {
    // `super` is the parent module, so this pulls in everything above,
    // including private items.
    use super::*;

    #[test]
    fn parses_set() {
        let expected = Command::Set {
            key: "name".to_string(),
            value: "matt".to_string(),
        };
        assert_eq!(parse("set name matt"), Ok(expected));
    }

    #[test]
    fn extra_whitespace_is_ignored() {
        assert_eq!(parse("   count   "), Ok(Command::Count));
    }

    #[test]
    fn wrong_argument_count_is_a_usage_error() {
        assert_eq!(parse("get"), Err(KvError::Usage("get <key>")));
    }

    #[test]
    fn unknown_command_is_named() {
        assert_eq!(
            parse("bogus 1 2"),
            Err(KvError::UnknownCommand("bogus".to_string()))
        );
    }
}
