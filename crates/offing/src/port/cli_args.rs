//! Port of `src/cli-args.ts`.

/// Offing's options end at the manager token. Values can contain words that look like commands.
pub fn guard_option_count(args: &[String]) -> usize {
    let mut index = 0;
    while index < args.len() {
        let argument = &args[index];
        if !argument.starts_with('-') {
            break;
        }
        let takes_value =
            argument == "--allow" || argument == "--fail-on" || argument == "--data-version";
        index += if takes_value && index + 1 < args.len() {
            2
        } else {
            1
        };
    }
    index
}

pub fn cli_option_args(args: &[String]) -> Vec<String> {
    let command_index = args.iter().position(|argument| argument != "--debug");
    let start = command_index.map_or(0, |index| index + 1);
    let is_guard = command_index.is_some_and(|index| args[index] == "guard");
    if !is_guard {
        return args.to_vec();
    }
    let count = guard_option_count(&args[start.min(args.len())..]);
    args[..(start + count).min(args.len())].to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    #[test]
    fn counts_guard_options_and_their_values() {
        assert_eq!(
            guard_option_count(&strings(&[
                "--fail-on",
                "high",
                "--force",
                "npm",
                "install"
            ])),
            3
        );
        assert_eq!(guard_option_count(&strings(&["--allow"])), 1);
        assert_eq!(guard_option_count(&strings(&["--verbose", "pip"])), 1);
    }

    #[test]
    fn cli_option_args_keeps_options_before_the_manager() {
        assert_eq!(
            cli_option_args(&strings(&[
                "--debug",
                "guard",
                "--data-version",
                "bundled",
                "--verbose",
                "npm",
                "install"
            ])),
            strings(&["--debug", "guard", "--data-version", "bundled", "--verbose"])
        );
        assert_eq!(
            cli_option_args(&strings(&["scan", "--json"])),
            strings(&["scan", "--json"])
        );
        assert_eq!(
            cli_option_args(&strings(&["--debug"])),
            strings(&["--debug"])
        );
    }
}
