use std::io::{self, BufRead};

fn main() {
    let mut parsed = read_lines();

    for p in &parsed {
        println!("id={} status={}", charger_id(p), status(p));
    }

    println!("AVAILABLE: {}", count_status(&parsed, "AVAILABLE"));

    for p in &mut parsed {
        append_source(p, "nap-nl");
    }

    // let id = charger_id(&parsed[0]); append_source(&mut parsed[0], "x"); println!("{id}");
    // ^ E0502: `id` borrows parsed[0] immutably, so it can't be borrowed mutably while `id` is still used

    println!("{}", into_report(parsed));

    // println!("{}", parsed.len());
    // ^ E0382: `parsed` was moved into `into_report`, so main no longer owns it
}

fn charger_id(line: &str) -> &str {
    line.split_whitespace().next().unwrap_or("")
}
fn status(line: &str) -> &str {
    line.split_whitespace().nth(1).unwrap_or("")
}
fn count_status(lines: &[String], wanted: &str) -> usize {
    lines.iter().filter(|line| status(line) == wanted).count()
}
fn append_source(line: &mut String, source: &str) {
    line.push_str(" src=");
    line.push_str(source);
}
fn into_report(lines: Vec<String>) -> String {
    lines.join("\n")
}

fn read_lines() -> Vec<String> {
    let mut res: Vec<String> = Vec::new();

    for line in io::stdin().lock().lines() {
        match line {
            Ok(n) => {
                res.push(n);
            }
            Err(e) => eprintln!("failed to read line: {}", e),
        }
    }
    res
}

#[cfg(test)]
fn charger_id_by_walking_bytes(line: &str) -> &str {
    let line_as_bytes = line.as_bytes();
    let trimmed = skip_ws(line_as_bytes, 0);

    for (idx, item) in line_as_bytes[trimmed..].iter().enumerate() {
        if item.is_ascii_whitespace() {
            return &line[trimmed..trimmed + idx];
        }
    }

    &line[trimmed..]
}

#[cfg(test)]
fn status_by_walking_bytes(line: &str) -> &str {
    let line_as_bytes = line.as_bytes();
    let mut first_index: usize = line.len();

    let trimmed = skip_ws(line_as_bytes, 0);

    // find first word
    for (idx, &item) in line_as_bytes[trimmed..].iter().enumerate() {
        if item.is_ascii_whitespace() {
            first_index = idx + trimmed;
            break;
        }
    }

    // checks if it has more data
    if first_index >= line_as_bytes.len() {
        return "";
    }
    first_index += skip_ws(&line_as_bytes[first_index..], 0);

    for (idx, &item) in line_as_bytes[first_index..].iter().enumerate() {
        if item.is_ascii_whitespace() {
            return &line[first_index..idx + first_index];
        }
    }

    &line[first_index..]
}

#[cfg(test)]
fn skip_ws(bytes: &[u8], mut i: usize) -> usize {
    while i < bytes.len() && bytes[i].is_ascii_whitespace() {
        i += 1;
    }
    i
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_lines() -> Vec<String> {
        vec![
            String::from("CP-1042 AVAILABLE 2026-12-15T10:00:00Z"),
            String::from("CP-7 CHARGING 2026-12-15T10:00:03Z"),
            String::from("CP-99"),
            String::from("CP-1042 AVAILABLE 2026-12-15T10:05:00Z"),
        ]
    }

    // Spec test 1
    #[test]
    fn charger_id_returns_first_field_as_slice_of_input() {
        let line = "CP-1042 AVAILABLE 2026-12-15T10:00:00Z";
        let id = charger_id(line);
        assert_eq!(id, "CP-1042");
        // same address: the result borrows from `line`, nothing was copied
        assert!(std::ptr::eq(id.as_ptr(), line.as_ptr()));
    }

    // Spec test 2
    #[test]
    fn status_returns_second_field_or_empty() {
        assert_eq!(status("CP-7 CHARGING"), "CHARGING");
        assert_eq!(status("CP-99"), "");
    }

    // Spec test 3
    #[test]
    fn count_status_counts_available() {
        assert_eq!(count_status(&sample_lines(), "AVAILABLE"), 2);
    }

    // Spec test 4
    #[test]
    fn append_source_appends_in_place() {
        let mut line = String::from("CP-1 FAULTED");
        append_source(&mut line, "nap-nl");
        assert_eq!(line, "CP-1 FAULTED src=nap-nl");
    }

    #[test]
    fn into_report_joins_with_newlines() {
        let report = into_report(vec![String::from("a"), String::from("b")]);
        assert_eq!(report, "a\nb");
    }

    // Stretch: the byte-walking versions must agree with the split_whitespace ones
    const EDGE_CASES: [&str; 13] = [
        "CP-1042 AVAILABLE 2026-12-15T10:00:00Z",
        "CP-7 CHARGING",
        "CP-99",
        "CP-99 ",
        "",
        "   ",
        "  CP-7 CHARGING",
        "   CP-1042 AVAILABLE",
        "CP-7  CHARGING",
        "CP-7\tCHARGING",
        "CP-7 CHARGING\r",
        "  CP-99",
        "\tCP-99",
    ];

    #[test]
    fn charger_id_by_walking_bytes_matches_reference() {
        for line in EDGE_CASES {
            assert_eq!(
                charger_id_by_walking_bytes(line),
                charger_id(line),
                "input: {line:?}"
            );
        }
    }

    #[test]
    fn status_by_walking_bytes_matches_reference() {
        for line in EDGE_CASES {
            assert_eq!(
                status_by_walking_bytes(line),
                status(line),
                "input: {line:?}"
            );
        }
    }

    // Stretch: &String, a string literal and a slice of a String all work as &str
    #[test]
    fn accepts_string_ref_literal_and_slice() {
        let owned = String::from("xx CP-5 FAULTED");
        let literal = "CP-5 FAULTED";
        let slice = &owned[3..]; // "CP-5 FAULTED"

        assert_eq!(charger_id_by_walking_bytes(&owned), "xx");
        assert_eq!(charger_id_by_walking_bytes(literal), "CP-5");
        assert_eq!(charger_id_by_walking_bytes(slice), "CP-5");

        assert_eq!(status_by_walking_bytes(&owned), "CP-5");
        assert_eq!(status_by_walking_bytes(literal), "FAULTED");
        assert_eq!(status_by_walking_bytes(slice), "FAULTED");
    }
}
