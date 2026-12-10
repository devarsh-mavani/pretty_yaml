//! Scanners for Go template actions (`{{ ... }}`), used when parsing with `go_template` enabled.
//!
//! Template actions are kept verbatim: they are recognized as opaque tokens so the YAML around
//! them can still be parsed and formatted, but the action text itself is never changed.

/// Keywords of actions that only control the template flow and output nothing by themselves.
const CONTROL_KEYWORDS: [&str; 9] = [
    "if", "else", "end", "range", "with", "define", "block", "break", "continue",
];

/// Returns the byte length of the template action at the start of `s`, including `{{` and `}}`.
///
/// String literals (`"..."`, `` `...` ``, `'.'`) and comments (`/* ... */`) inside the action are
/// skipped, so a `}}` inside them doesn't end the action.
pub(crate) fn action_len(s: &str) -> Option<usize> {
    let body = s.strip_prefix("{{")?;
    let bytes = body.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'}' if bytes.get(i + 1) == Some(&b'}') => return Some(2 + i + 2),
            b'"' => i += quoted_len(&body[i..], b'"', true)?,
            b'\'' => i += quoted_len(&body[i..], b'\'', true)?,
            b'`' => i += quoted_len(&body[i..], b'`', false)?,
            b'/' if bytes.get(i + 1) == Some(&b'*') => i += body[i..].find("*/")? + 2,
            b'\n' | b'\r' if !is_comment(body) => return None,
            _ => i += 1,
        }
    }
    None
}

/// Returns the byte length of a line made only of control actions (`{{- if ... }}`, `{{ end }}`,
/// `{{/* ... */}}`, `{{ $x := ... }}`), excluding the line ending.
///
/// Such lines are treated like comments, so they can appear anywhere between YAML nodes.
pub(crate) fn control_line_len(s: &str) -> Option<usize> {
    let mut len = 0;
    loop {
        let action = action_len(&s[len..])?;
        if !is_control_action(&s[len..len + action]) {
            return None;
        }
        len += action;
        let rest = &s[len..];
        let spaces = rest.len() - rest.trim_start_matches([' ', '\t']).len();
        let after_spaces = &rest[spaces..];
        if after_spaces.is_empty() || after_spaces.starts_with(['\n', '\r']) {
            return Some(len);
        }
        if !after_spaces.starts_with("{{") {
            return None;
        }
        len += spaces;
    }
}

fn is_control_action(action: &str) -> bool {
    let inner = action_inner(action);
    if inner.starts_with("/*") {
        return true;
    }
    if let Some(variable) = inner.strip_prefix('$') {
        let name_len = variable
            .find(|c: char| !(c.is_alphanumeric() || c == '_'))
            .unwrap_or(variable.len());
        let after_name = variable[name_len..].trim_start();
        return after_name.starts_with(":=") || after_name.starts_with('=');
    }
    CONTROL_KEYWORDS.iter().any(|keyword| {
        inner.strip_prefix(keyword).is_some_and(|after| {
            after.is_empty()
                || after.starts_with(|c: char| c.is_whitespace() || c == '(' || c == '-')
        })
    })
}

/// Returns the action text without the delimiters and trim markers.
fn action_inner(action: &str) -> &str {
    let inner = action
        .strip_prefix("{{")
        .and_then(|inner| inner.strip_suffix("}}"))
        .unwrap_or(action);
    let inner = inner.strip_prefix('-').unwrap_or(inner);
    let inner = inner.strip_suffix('-').unwrap_or(inner);
    inner.trim()
}

fn is_comment(body: &str) -> bool {
    body.trim_start_matches(['-', ' ']).starts_with("/*")
}

/// Returns the byte length of the quoted literal at the start of `s`, including both quotes.
fn quoted_len(s: &str, quote: u8, escapes: bool) -> Option<usize> {
    let bytes = s.as_bytes();
    let mut i = 1;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' if escapes => i += 2,
            b'\n' | b'\r' if quote != b'`' => return None,
            c if c == quote => return Some(i + 1),
            _ => i += 1,
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn action() {
        assert_eq!(action_len("{{ .Values.x }} rest"), Some(15));
        assert_eq!(action_len(r#"{{ printf "%s}}" .a }}"#), Some(22));
        assert_eq!(action_len("{{ printf `}}` .a }}"), Some(20));
        assert_eq!(action_len("{{/* a }} b */}}"), Some(16));
        assert_eq!(action_len("{{ .Values.x"), None);
        assert_eq!(action_len("{ .Values.x }"), None);
    }

    #[test]
    fn control_line() {
        assert_eq!(control_line_len("{{- if .Values.x }}\nkey: 1"), Some(19));
        assert_eq!(control_line_len("{{- end }}{{ end }}  \n"), Some(19));
        assert_eq!(control_line_len("{{ else if .a }}"), Some(16));
        assert_eq!(control_line_len("{{ $name := .a }}"), Some(17));
        assert_eq!(control_line_len("{{/* note */}}"), Some(14));
        assert_eq!(control_line_len("{{ .Values.x | quote }}"), None);
        assert_eq!(control_line_len("{{ include \"a\" . | nindent 2 }}"), None);
        assert_eq!(control_line_len("{{ if .a }}value"), None);
        assert_eq!(control_line_len("{{ ifx }}"), None);
    }
}
