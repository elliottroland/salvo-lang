// [platform-value-type] std's string, for `std.core.string`'s
// `platform type Str canbe Mut` (ROADMAP 0.7). A `Str` is a `String`, and so
// is a `Mut Str`, passed as `&mut`; a borrowed `Str` is a `&str`, which a
// slice of one is too [rs-str-borrow]. Indices count characters, not bytes.

pub type Str = String;
pub type MutStr = String;

// [platform-iterable] The host's loop over a string: its characters.
pub fn each(str: &str) -> std::str::Chars<'_> {
    str.chars()
}

pub fn empty_str() -> MutStr {
    String::new()
}

pub fn size(str: &str) -> i32 {
    str.chars().count() as i32
}

// The UTF-8 byte count, which the filesystem's offsets are in [fs-token].
pub fn byte_size(str: &str) -> i64 {
    str.len() as i64
}

pub fn Str_char_at(str: &str, index: i32) -> Option<char> {
    if index < 0 { None } else { str.chars().nth(index as usize) }
}

pub fn split(str: &str, sep: &str) -> Vec<String> {
    str.split(&sep[..]).map(|p| p.to_string()).collect()
}

fn chars_before(s: &str, byte: usize) -> i32 {
    s[..byte].chars().count() as i32
}

pub fn Str_index_of(str: &str, needle: &str) -> Option<i32> {
    str.find(&needle[..]).map(|b| chars_before(str, b))
}

// [str-search] From a character offset; below 0 is the start.
pub fn Str_index_of_from(str: &str, needle: &str, from: i32) -> Option<i32> {
    let from = from.max(0) as usize;
    if from > str.chars().count() {
        return None;
    }
    let start = str.char_indices().nth(from).map(|(b, _)| b).unwrap_or(str.len());
    str[start..].find(&needle[..]).map(|k| chars_before(str, start + k))
}

pub fn last_index_of(str: &str, needle: &str) -> Option<i32> {
    str.rfind(&needle[..]).map(|b| chars_before(str, b))
}

pub fn replace(str: &str, from: &str, to: &str) -> String {
    str.replace(&from[..], &to[..])
}

pub fn trim_start(str: &str) -> String {
    str.trim_start().to_string()
}

pub fn trim_end(str: &str) -> String {
    str.trim_end().to_string()
}

pub fn contains(str: &str, needle: &str) -> bool {
    str.contains(&needle[..])
}

pub fn starts_with(str: &str, prefix: &str) -> bool {
    str.starts_with(&prefix[..])
}

pub fn ends_with(str: &str, suffix: &str) -> bool {
    str.ends_with(&suffix[..])
}

pub fn trim(str: &str) -> String {
    str.trim().to_string()
}

// Unchanged when the affix is absent.
pub fn trim_prefix(str: &str, prefix: &str) -> String {
    str.strip_prefix(&prefix[..]).unwrap_or(str).to_string()
}

pub fn trim_suffix(str: &str, suffix: &str) -> String {
    str.strip_suffix(&suffix[..]).unwrap_or(str).to_string()
}

// [str-slice] A run of `str`'s characters, borrowed: the character indices
// become byte offsets, which always fall on a character boundary. Out of
// range is `None`, not a panic.
pub fn Str_substr(str: &str, start: i32, end: i32) -> Option<&str> {
    if start < 0 || end < start {
        return None;
    }
    let a = byte_offset(str, start as usize)?;
    let b = a + byte_offset(&str[a..], (end - start) as usize)?;
    Some(&str[a..b])
}

// The byte offset of character `k`, or of the end when `k` is the count.
fn byte_offset(s: &str, k: usize) -> Option<usize> {
    s.char_indices().map(|(b, _)| b).chain(std::iter::once(s.len())).nth(k)
}

pub fn to_upper(str: &str) -> String {
    str.to_uppercase()
}

pub fn to_lower(str: &str) -> String {
    str.to_lowercase()
}

pub fn join(parts: &Vec<String>, sep: &str) -> String {
    parts.join(&sep[..])
}

pub fn parse_int(str: &str) -> Option<i32> {
    str.parse::<i32>().ok()
}

// [str-parse] An optional sign and decimal digits, as `parse_int`.
pub fn parse_long(str: &str) -> Option<i64> {
    str.parse::<i64>().ok()
}

// [str-parse] The decimal grammar every backend checks before converting:
// sign? (digits (`.` digits?)? | `.` digits) ([eE] sign? digits)?. Rust's own
// parser also takes `inf`, `nan` and `infinity`; this refuses them, as the
// Kotlin host does.
pub fn parse_double(str: &str) -> Option<f64> {
    if !is_decimal(str.as_bytes()) {
        return None;
    }
    str.parse::<f64>().ok()
}

fn is_decimal(b: &[u8]) -> bool {
    let mut i = 0;
    if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
        i += 1;
    }
    let int_start = i;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    let mut digits = i > int_start;
    if i < b.len() && b[i] == b'.' {
        i += 1;
        let frac_start = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        digits = digits || i > frac_start;
    }
    if !digits {
        return false;
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        i += 1;
        if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
            i += 1;
        }
        let exp_start = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        if i == exp_start {
            return false;
        }
    }
    i == b.len()
}

pub fn Str_append(str: &mut String, text: &str) {
    str.push_str(text);
}

// [str-char] One character, without making a string of it first.
pub fn Str_append_char(str: &mut String, char: char) {
    str.push(char);
}

// [col-bounds] Out of range writes nothing and answers `false`.
pub fn set(str: &mut String, index: i32, chr: char) -> bool {
    if index < 0 || index as usize >= str.chars().count() {
        return false;
    }
    let i = index as usize;
    *str = str.chars().enumerate().map(|(k, c)| if k == i { chr } else { c }).collect();
    true
}

pub fn clear(str: &mut String) {
    str.clear();
}
