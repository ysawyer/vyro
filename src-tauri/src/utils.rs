/// Lowercase alphanumeric form used to compare titles.
pub fn normalize_title(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(|c| c.to_lowercase())
        .collect()
}

/// Splits a user-supplied argument string into separate arguments.
/// Supports double quotes. Never goes through a shell.
pub fn split_args(input: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut has_token = false;
    for c in input.chars() {
        match c {
            '"' => {
                in_quotes = !in_quotes;
                has_token = true;
            }
            c if c.is_whitespace() && !in_quotes => {
                if has_token {
                    args.push(std::mem::take(&mut cur));
                    has_token = false;
                }
            }
            c => {
                cur.push(c);
                has_token = true;
            }
        }
    }
    if has_token {
        args.push(cur);
    }
    args
}

pub fn now_rfc3339() -> String {
    chrono::Utc::now().to_rfc3339()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_plain_and_quoted_args() {
        assert_eq!(split_args("-windowed -w 1920"), vec!["-windowed", "-w", "1920"]);
        assert_eq!(
            split_args(r#"--profile "My Profile" -x"#),
            vec!["--profile", "My Profile", "-x"]
        );
        assert!(split_args("   ").is_empty());
        assert_eq!(split_args(r#""""#), vec![""]);
    }

    #[test]
    fn normalizes_titles() {
        assert_eq!(normalize_title("The Witcher® 3: Wild Hunt"), "thewitcher3wildhunt");
        assert_eq!(normalize_title("DOOM"), normalize_title("doom"));
    }
}
